use std::path::Path;

use reqwest::header::{CONTENT_LENGTH, CONTENT_RANGE, LOCATION, RANGE};
use reqwest::{RequestBuilder, Response};
use serde_json::{json, Value};
use tokio::io::{AsyncReadExt, AsyncSeekExt};

use super::super::transfer::{LocalFile, Meter};
use super::{Fault, Http, RemoteFile, APP_FOLDER, FULL, SPOILED};

pub const API: &str = "https://www.googleapis.com";
const PIECE: u64 = 8 * 1024 * 1024;
const FOLDER_TYPE: &str = "application/vnd.google-apps.folder";

pub struct Google {
    http: Http,
    api: String,
    folder: String,
}

async fn good(resp: Response) -> Result<Response, Fault> {
    let code = resp.status().as_u16();
    if resp.status().is_success() {
        return Ok(resp);
    }
    let body = resp.text().await.unwrap_or_default();
    if body.contains("storageQuotaExceeded") {
        return Err(FULL.into());
    }
    Err(Fault::status(code))
}

impl Google {
    pub async fn open(http: Http, api: &str) -> Result<Self, Fault> {
        let mut me = Self { http, api: api.to_string(), folder: String::new() };
        let query = format!("name = '{APP_FOLDER}' and mimeType = '{FOLDER_TYPE}' and trashed = false");
        let found = me.find(&query).await?;
        me.folder = match found.first() {
            Some(f) => f.id.clone(),
            None => me.make_folder().await?,
        };
        Ok(me)
    }

    async fn send(&self, req: RequestBuilder) -> Result<Response, Fault> {
        good(req.bearer_auth(&self.http.token).send().await.map_err(Fault::http)?).await
    }

    async fn make_folder(&self) -> Result<String, Fault> {
        let req = self.http.quick.post(format!("{}/drive/v3/files", self.api)).json(&json!({ "name": APP_FOLDER, "mimeType": FOLDER_TYPE }));
        let v: Value = self.send(req).await?.json().await.map_err(Fault::http)?;
        v["id"].as_str().map(str::to_string).ok_or_else(|| "Хранилище прислало непонятный ответ".into())
    }

    async fn find(&self, query: &str) -> Result<Vec<RemoteFile>, Fault> {
        let mut out = Vec::new();
        let mut page = String::new();
        loop {
            let mut params = vec![("q", query), ("pageSize", "1000"), ("spaces", "drive"), ("fields", "nextPageToken,files(id,name,size)")];
            if !page.is_empty() {
                params.push(("pageToken", &page));
            }
            let v: Value = self.send(self.http.quick.get(format!("{}/drive/v3/files", self.api)).query(&params)).await?.json().await.map_err(Fault::http)?;
            out.extend(v["files"].as_array().into_iter().flatten().filter_map(|f| {
                Some(RemoteFile {
                    id: f["id"].as_str()?.to_string(),
                    name: f["name"].as_str()?.to_string(),
                    size: f["size"].as_str().and_then(|s| s.parse().ok()).unwrap_or(0),
                })
            }));
            match v["nextPageToken"].as_str() {
                Some(next) if !next.is_empty() => page = next.to_string(),
                _ => return Ok(out),
            }
        }
    }

    pub async fn list(&mut self) -> Result<Vec<RemoteFile>, Fault> {
        self.find(&format!("'{}' in parents and trashed = false", self.folder)).await
    }

    pub async fn put(&mut self, name: &str, file: &LocalFile, meter: &Meter) -> Result<(), Fault> {
        let begin = self
            .http
            .quick
            .post(format!("{}/upload/drive/v3/files", self.api))
            .query(&[("uploadType", "resumable"), ("fields", "id,size,md5Checksum")])
            .header("X-Upload-Content-Type", "application/zip")
            .header("X-Upload-Content-Length", file.size)
            .json(&json!({ "name": name, "parents": [self.folder] }));
        let begun = self.send(begin).await?;
        let target = begun.headers().get(LOCATION).and_then(|v| v.to_str().ok()).map(str::to_string);
        let target = target.ok_or_else(|| Fault::from("Хранилище прислало непонятный ответ"))?;
        let done = self.pieces(&target, file, meter).await?;
        if done["md5Checksum"].as_str() == Some(file.md5.as_str()) {
            return Ok(());
        }
        if let Some(id) = done["id"].as_str() {
            let _ = self.delete(id).await;
        }
        Err(SPOILED.into())
    }

    async fn pieces(&self, target: &str, file: &LocalFile, meter: &Meter) -> Result<Value, Fault> {
        let mut src = tokio::fs::File::open(&file.path).await.map_err(|e| e.to_string())?;
        let mut at = 0u64;
        loop {
            src.seek(std::io::SeekFrom::Start(at)).await.map_err(|e| e.to_string())?;
            let mut piece = Vec::new();
            (&mut src).take(PIECE).read_to_end(&mut piece).await.map_err(|e| e.to_string())?;
            let sent = piece.len() as u64;
            if sent == 0 {
                return Err(SPOILED.into());
            }
            let range = format!("bytes {at}-{}/{}", at + sent - 1, file.size);
            let req = self.http.upload.put(target).header(CONTENT_LENGTH, sent).header(CONTENT_RANGE, range).body(piece);
            let resp = req.send().await.map_err(Fault::http)?;
            if resp.status().as_u16() != 308 {
                let v = good(resp).await?.json().await.map_err(Fault::http)?;
                let _ = meter.tick(sent as usize).await;
                return Ok(v);
            }
            let kept = resp.headers().get(RANGE).and_then(|v| v.to_str().ok()).and_then(|v| v.rsplit('-').next()?.parse::<u64>().ok());
            let next = kept.map_or(0, |last| last + 1);
            if next <= at {
                return Err("Хранилище перестало отвечать во время передачи".into());
            }
            meter.tick((next - at) as usize).await?;
            at = next;
        }
    }

    pub async fn get(&mut self, id: &str, dest: &Path, meter: &Meter) -> Result<(), Fault> {
        let resp = self.send(self.http.quick.get(format!("{}/drive/v3/files/{id}", self.api)).query(&[("alt", "media")])).await?;
        meter.save(resp, dest).await
    }

    pub async fn delete(&mut self, id: &str) -> Result<(), Fault> {
        self.send(self.http.quick.delete(format!("{}/drive/v3/files/{id}", self.api))).await.map(|_| ())
    }
}
