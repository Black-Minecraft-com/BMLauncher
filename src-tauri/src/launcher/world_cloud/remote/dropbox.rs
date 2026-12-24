use std::path::Path;

use reqwest::header::CONTENT_TYPE;
use reqwest::{Client, Response};
use serde_json::{json, Value};
use tokio::io::AsyncReadExt;

use super::super::transfer::{LocalFile, Meter};
use super::{Fault, Http, RemoteFile, EXPIRED, FULL, GONE, SPOILED};

pub const API: &str = "https://api.dropboxapi.com";
pub const CONTENT: &str = "https://content.dropboxapi.com";
const PIECE: u64 = 8 * 1024 * 1024;

pub struct Dropbox {
    http: Http,
    api: String,
    content: String,
}

async fn good(resp: Response) -> Result<Response, Fault> {
    let code = resp.status().as_u16();
    if resp.status().is_success() {
        return Ok(resp);
    }
    let body = resp.text().await.unwrap_or_default();
    Err(match body.as_str() {
        b if b.contains("insufficient_space") => FULL.into(),
        b if b.contains("not_found") => GONE.into(),
        b if b.contains("missing_scope") => EXPIRED.into(),
        _ => Fault::status(code),
    })
}

impl Dropbox {
    pub fn open(http: Http, api: &str, content: &str) -> Self {
        Self { http, api: api.to_string(), content: content.to_string() }
    }

    async fn ask(&self, what: &str, args: Value) -> Result<Value, Fault> {
        let req = self.http.quick.post(format!("{}/2/files/{what}", self.api)).bearer_auth(&self.http.token).json(&args);
        good(req.send().await.map_err(Fault::http)?).await?.json().await.map_err(Fault::http)
    }

    async fn bytes(&self, client: &Client, what: &str, args: Value, body: Option<Vec<u8>>) -> Result<Response, Fault> {
        let mut req = client.post(format!("{}/2/files/{what}", self.content)).bearer_auth(&self.http.token).header("Dropbox-API-Arg", args.to_string());
        if let Some(body) = body {
            req = req.header(CONTENT_TYPE, "application/octet-stream").body(body);
        }
        good(req.send().await.map_err(Fault::http)?).await
    }

    pub async fn list(&mut self) -> Result<Vec<RemoteFile>, Fault> {
        let mut out = Vec::new();
        let mut v = self.ask("list_folder", json!({ "path": "", "limit": 2000 })).await?;
        loop {
            out.extend(v["entries"].as_array().into_iter().flatten().filter(|e| e[".tag"] == "file").filter_map(|e| {
                let name = e["name"].as_str()?.to_string();
                Some(RemoteFile { id: name.clone(), name, size: e["size"].as_u64().unwrap_or(0) })
            }));
            if v["has_more"] != true {
                return Ok(out);
            }
            v = self.ask("list_folder/continue", json!({ "cursor": v["cursor"] })).await?;
        }
    }

    pub async fn put(&mut self, name: &str, file: &LocalFile, meter: &Meter) -> Result<(), Fault> {
        let mut src = tokio::fs::File::open(&file.path).await.map_err(|e| e.to_string())?;
        let begun: Value = self
            .bytes(&self.http.upload, "upload_session/start", json!({ "close": false }), Some(Vec::new()))
            .await?
            .json()
            .await
            .map_err(Fault::http)?;
        let session = begun["session_id"].clone();
        let mut at = 0u64;
        loop {
            let mut piece = Vec::new();
            (&mut src).take(PIECE).read_to_end(&mut piece).await.map_err(|e| e.to_string())?;
            if piece.is_empty() {
                break;
            }
            let sent = piece.len();
            let args = json!({ "cursor": { "session_id": session, "offset": at }, "close": false });
            self.bytes(&self.http.upload, "upload_session/append_v2", args, Some(piece)).await?;
            at += sent as u64;
            meter.tick(sent).await?;
        }
        let args = json!({
            "cursor": { "session_id": session, "offset": at },
            "commit": { "path": format!("/{name}"), "mode": "add", "autorename": false, "mute": true }
        });
        let done: Value = self.bytes(&self.http.upload, "upload_session/finish", args, Some(Vec::new())).await?.json().await.map_err(Fault::http)?;
        if done["content_hash"].as_str() == Some(file.dropbox.as_str()) {
            return Ok(());
        }
        let _ = self.delete(name).await;
        Err(SPOILED.into())
    }

    pub async fn get(&mut self, id: &str, dest: &Path, meter: &Meter) -> Result<(), Fault> {
        let resp = self.bytes(&self.http.quick, "download", json!({ "path": format!("/{id}") }), None).await?;
        meter.save(resp, dest).await
    }

    pub async fn delete(&mut self, id: &str) -> Result<(), Fault> {
        self.ask("delete_v2", json!({ "path": format!("/{id}") })).await.map(|_| ())
    }
}
