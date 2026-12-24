use std::path::Path;
use std::time::Duration;

use reqwest::header::{AUTHORIZATION, CONTENT_LENGTH};
use reqwest::{Body, Method, Response};
use serde_json::Value;

use super::super::transfer::{LocalFile, Meter};
use super::{Fault, Http, RemoteFile, SPOILED};

pub const API: &str = "https://cloud-api.yandex.net";
const PAGE: usize = 500;

pub struct Yandex {
    http: Http,
    api: String,
}

fn good(resp: Response) -> Result<Response, Fault> {
    if resp.status().is_success() { Ok(resp) } else { Err(Fault::status(resp.status().as_u16())) }
}

impl Yandex {
    pub fn open(http: Http, api: &str) -> Self {
        Self { http, api: api.to_string() }
    }

    async fn ask(&self, method: Method, what: &str, params: &[(&str, &str)]) -> Result<Response, Fault> {
        let req = self
            .http
            .quick
            .request(method, format!("{}/v1/disk/resources{what}", self.api))
            .query(params)
            .header(AUTHORIZATION, format!("OAuth {}", self.http.token));
        good(req.send().await.map_err(Fault::http)?)
    }

    async fn json(&self, what: &str, params: &[(&str, &str)]) -> Result<Value, Fault> {
        self.ask(Method::GET, what, params).await?.json().await.map_err(Fault::http)
    }

    async fn link(&self, what: &str, params: &[(&str, &str)]) -> Result<String, Fault> {
        let v = self.json(what, params).await?;
        v["href"].as_str().map(str::to_string).ok_or_else(|| "Хранилище прислало непонятный ответ".into())
    }

    pub async fn list(&mut self) -> Result<Vec<RemoteFile>, Fault> {
        let mut out = Vec::new();
        let mut offset = 0usize;
        loop {
            let (limit, skip) = (PAGE.to_string(), offset.to_string());
            let v = self.json("", &[("path", "app:/"), ("limit", &limit), ("offset", &skip), ("sort", "name")]).await?;
            let items = v["_embedded"]["items"].as_array().cloned().unwrap_or_default();
            out.extend(items.iter().filter(|i| i["type"] == "file").filter_map(|i| {
                let name = i["name"].as_str()?.to_string();
                Some(RemoteFile { id: name.clone(), name, size: i["size"].as_u64().unwrap_or(0) })
            }));
            if items.len() < PAGE {
                return Ok(out);
            }
            offset += PAGE;
        }
    }

    pub async fn put(&mut self, name: &str, file: &LocalFile, meter: &Meter) -> Result<(), Fault> {
        let path = format!("app:/{name}");
        let href = self.link("/upload", &[("path", &path), ("overwrite", "true")]).await?;
        let body = Body::wrap_stream(meter.stream(&file.path).await?);
        good(self.http.upload.put(href).header(CONTENT_LENGTH, file.size).body(body).send().await.map_err(Fault::http)?)?;
        for wait in [0, 1, 2, 4, 8, 15] {
            tokio::time::sleep(Duration::from_secs(wait)).await;
            let Ok(v) = self.json("", &[("path", &path), ("fields", "size,md5")]).await else { continue };
            let Some(md5) = v["md5"].as_str() else { continue };
            if md5.eq_ignore_ascii_case(&file.md5) && v["size"].as_u64() == Some(file.size) {
                return Ok(());
            }
            break;
        }
        let _ = self.delete(name).await;
        Err(SPOILED.into())
    }

    pub async fn get(&mut self, id: &str, dest: &Path, meter: &Meter) -> Result<(), Fault> {
        let href = self.link("/download", &[("path", &format!("app:/{id}"))]).await?;
        let resp = good(self.http.quick.get(href).send().await.map_err(Fault::http)?)?;
        meter.save(resp, dest).await
    }

    pub async fn delete(&mut self, id: &str) -> Result<(), Fault> {
        let path = format!("app:/{id}");
        self.ask(Method::DELETE, "", &[("path", &path), ("permanently", "true")]).await.map(|_| ())
    }
}
