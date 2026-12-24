use std::path::Path;

use quick_xml::events::Event;
use quick_xml::Reader;
use reqwest::header::CONTENT_LENGTH;
use reqwest::{Body, Client, Method, RequestBuilder, Response, Url};

use super::super::config::Storage;
use super::super::secrets::Secret;
use super::super::tls::Trust;
use super::super::transfer::{LocalFile, Meter};
use super::{http, segments, Fault, RemoteFile, DENIED, PART, SPOILED};

const PROPS: &str = r#"<?xml version="1.0" encoding="utf-8"?><d:propfind xmlns:d="DAV:"><d:prop><d:getcontentlength/><d:resourcetype/></d:prop></d:propfind>"#;

pub struct WebDav {
    quick: Client,
    upload: Client,
    trust: Trust,
    dir: Url,
    user: String,
    password: String,
}

fn verb(name: &'static str) -> Method {
    Method::from_bytes(name.as_bytes()).unwrap_or(Method::GET)
}

fn decode(raw: &str) -> String {
    let bytes = raw.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        let coded = (bytes[i] == b'%').then(|| raw.get(i + 1..i + 3)).flatten().and_then(|h| u8::from_str_radix(h, 16).ok());
        out.push(coded.unwrap_or(bytes[i]));
        i += if coded.is_some() { 3 } else { 1 };
    }
    String::from_utf8_lossy(&out).into_owned()
}

pub fn parse_listing(xml: &str) -> Result<Vec<RemoteFile>, String> {
    let mut reader = Reader::from_str(xml);
    let (mut tag, mut href, mut size, mut dir) = (Vec::new(), String::new(), 0u64, false);
    let mut out = Vec::new();
    loop {
        match reader.read_event().map_err(|_| "Хранилище прислало непонятный ответ".to_string())? {
            Event::Start(e) => {
                tag = e.local_name().as_ref().to_vec();
                match tag.as_slice() {
                    b"response" => (href, size, dir) = (String::new(), 0, false),
                    b"collection" => dir = true,
                    _ => {}
                }
            }
            Event::Empty(e) if e.local_name().as_ref() == b"collection" => dir = true,
            Event::Text(t) => {
                let text = String::from_utf8_lossy(&t).trim().to_string();
                match tag.as_slice() {
                    b"href" => href.push_str(&text),
                    b"getcontentlength" if !text.is_empty() => size = text.parse().unwrap_or(0),
                    _ => {}
                }
            }
            Event::End(e) => {
                tag.clear();
                if e.local_name().as_ref() == b"response" && !dir {
                    let name = decode(href.trim_end_matches('/').rsplit('/').next().unwrap_or(""));
                    if !name.is_empty() {
                        out.push(RemoteFile { id: name.clone(), name, size });
                    }
                }
            }
            Event::Eof => return Ok(out),
            _ => {}
        }
    }
}

impl WebDav {
    pub async fn open(storage: &Storage, secret: &Secret) -> Result<Self, Fault> {
        let raw = storage.host.trim();
        let full = if raw.contains("://") { raw.to_string() } else { format!("https://{raw}") };
        let mut dir = Url::parse(&full).map_err(|_| Fault::from("Адрес WebDAV не похож на правильный"))?;
        if !matches!(dir.scheme(), "http" | "https") || dir.host_str().is_none() || !dir.username().is_empty() || dir.password().is_some() {
            return Err("Адрес WebDAV не похож на правильный".into());
        }
        dir.set_query(None);
        dir.set_fragment(None);
        let trust = Trust::new(storage.pin.as_deref())?;
        let client = |quick: bool| -> Result<Client, String> {
            http(quick)?.use_preconfigured_tls(trust.config.clone()).redirect(reqwest::redirect::Policy::none()).build().map_err(|e| e.to_string())
        };
        let (quick, upload) = (client(true)?, client(false)?);
        let mut me = Self { quick, upload, trust, dir, user: storage.user.trim().to_string(), password: secret.password.clone() };
        for part in segments(&storage.path)? {
            me.enter(&part).await?;
        }
        Ok(me)
    }

    async fn enter(&mut self, part: &str) -> Result<(), Fault> {
        if let Ok(mut s) = self.dir.path_segments_mut() {
            s.pop_if_empty().push(part).push("");
        }
        let seen = self.send(self.quick.request(verb("PROPFIND"), self.dir.clone()).header("Depth", "0").body(PROPS)).await?;
        if seen.status().as_u16() == 404 {
            let made = self.send(self.quick.request(verb("MKCOL"), self.dir.clone())).await?;
            return self.good(made).map(|_| ());
        }
        self.good(seen).map(|_| ())
    }

    async fn send(&self, req: RequestBuilder) -> Result<Response, Fault> {
        req.basic_auth(&self.user, Some(&self.password)).send().await.map_err(|e| self.trust.explain(Fault::http(e)))
    }

    fn good(&self, resp: Response) -> Result<Response, Fault> {
        match resp.status().as_u16() {
            200..=299 => Ok(resp),
            401 | 403 => Err(DENIED.into()),
            code => Err(Fault::status(code)),
        }
    }

    fn at(&self, name: &str) -> Url {
        self.dir.join(name).unwrap_or_else(|_| self.dir.clone())
    }

    async fn props(&self, url: Url, depth: &'static str) -> Result<Vec<RemoteFile>, Fault> {
        let resp = self.send(self.quick.request(verb("PROPFIND"), url).header("Depth", depth).body(PROPS)).await?;
        Ok(parse_listing(&self.good(resp)?.text().await.map_err(Fault::http)?)?)
    }

    pub async fn list(&mut self) -> Result<Vec<RemoteFile>, Fault> {
        self.props(self.dir.clone(), "1").await
    }

    pub async fn put(&mut self, name: &str, file: &LocalFile, meter: &Meter) -> Result<(), Fault> {
        let part = format!("{name}{PART}");
        let sent = self.write(&part, file, meter).await;
        if sent.is_err() {
            let _ = self.delete(&part).await;
            return sent;
        }
        let moved = self.send(self.quick.request(verb("MOVE"), self.at(&part)).header("Destination", self.at(name).as_str()).header("Overwrite", "F")).await?;
        self.good(moved).map(|_| ())
    }

    async fn write(&self, part: &str, file: &LocalFile, meter: &Meter) -> Result<(), Fault> {
        let body = Body::wrap_stream(meter.stream(&file.path).await?);
        let resp = self.send(self.upload.put(self.at(part)).header(CONTENT_LENGTH, file.size).body(body)).await?;
        self.good(resp)?;
        let size = self.props(self.at(part), "0").await?.first().map(|f| f.size);
        if size == Some(file.size) { Ok(()) } else { Err(SPOILED.into()) }
    }

    pub async fn get(&mut self, id: &str, dest: &Path, meter: &Meter) -> Result<(), Fault> {
        let resp = self.send(self.quick.get(self.at(id))).await?;
        meter.save(self.good(resp)?, dest).await
    }

    pub async fn delete(&mut self, id: &str) -> Result<(), Fault> {
        let resp = self.send(self.quick.delete(self.at(id))).await?;
        self.good(resp).map(|_| ())
    }
}
