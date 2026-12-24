use std::time::Duration;

use serde::Serialize;
use serde_json::Value;

use crate::launcher::content;
use crate::launcher::haul;
use crate::launcher::net;

use super::key::api_key;

pub const API_BASE: &str = "https://api.curseforge.com/v1";
pub const MINECRAFT_GAME_ID: u32 = 432;

pub(super) fn strings(v: &Value) -> Vec<String> {
    v.as_array().into_iter().flatten().filter_map(|s| s.as_str().map(str::to_string)).collect()
}

pub(super) fn text(v: &Value) -> String {
    v.as_str().unwrap_or_default().to_string()
}

pub(super) fn opt_url(v: &Value) -> Option<String> {
    v.as_str().filter(|s| s.starts_with("https://") || s.starts_with("http://")).map(str::to_string)
}

pub(super) fn json_param<T: Serialize>(values: &T) -> String {
    content::urlencode(&serde_json::to_string(values).unwrap_or_else(|_| "[]".into()))
}

pub(super) fn http() -> Result<reqwest::Client, String> {
    let key = api_key().ok_or("Нет ключа CurseForge — укажи его в настройках «Сеть → CurseForge»")?;
    let mut headers = reqwest::header::HeaderMap::new();
    headers.insert("x-api-key", reqwest::header::HeaderValue::from_str(&key).map_err(|_| "Странный ключ CurseForge")?);
    headers.insert(reqwest::header::ACCEPT, reqwest::header::HeaderValue::from_static("application/json"));
    net::client_builder_as(net::Service::CurseForge, concat!("bm-launcher/", env!("CARGO_PKG_VERSION")))?
        .default_headers(headers)
        .connect_timeout(Duration::from_secs(30))
        .read_timeout(Duration::from_secs(60))
        .build()
        .map_err(|e| e.to_string())
}

fn status_error(code: u16) -> String {
    match code {
        401 | 403 => "CurseForge не принял ключ — проверь его в настройках «Сеть → CurseForge»".into(),
        404 => "Не найдено на CurseForge".into(),
        code => format!("CurseForge ответил {code}"),
    }
}

pub(super) async fn get(client: &reqwest::Client, path: &str) -> Result<Value, String> {
    let resp = haul::send(client.get(format!("{API_BASE}{path}")))
        .await?
        .map_err(|e| format!("CurseForge недоступен: {}", content::describe_error(&e)))?;
    if !resp.status().is_success() {
        return Err(status_error(resp.status().as_u16()));
    }
    resp.json().await.map_err(|e| format!("CurseForge ответил, но ответ не читается ({path}): {}", content::describe_error(&e)))
}

pub(super) async fn post(client: &reqwest::Client, path: &str, body: &Value) -> Result<Value, String> {
    let resp = haul::send(client.post(format!("{API_BASE}{path}")).json(body))
        .await?
        .map_err(|e| format!("CurseForge недоступен: {}", content::describe_error(&e)))?;
    if !resp.status().is_success() {
        return Err(status_error(resp.status().as_u16()));
    }
    resp.json().await.map_err(|e| format!("CurseForge ответил, но ответ не читается ({path}): {}", content::describe_error(&e)))
}
