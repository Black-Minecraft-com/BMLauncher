use std::collections::HashMap;
use std::time::Duration;

use serde_json::Value;

use crate::launcher::haul;

const API_BASES: &[&str] = &["https://api.modrinth.com/v2", "https://mod.mcimirror.top/modrinth/v2"];
pub(super) const CDN_ORIGIN: &str = "https://cdn.modrinth.com";
const CDN_MIRROR: &str = "https://mod.mcimirror.top";
const USER_AGENT: &str = concat!("bm-launcher/", env!("CARGO_PKG_VERSION"), " (modrinth.black)");

pub(crate) fn http() -> Result<reqwest::Client, String> {
    crate::launcher::net::client_builder_as(crate::launcher::net::Service::Modrinth, USER_AGENT)?
        .connect_timeout(Duration::from_secs(30))
        .read_timeout(Duration::from_secs(60))
        .build()
        .map_err(|e| e.to_string())
}

pub(crate) fn describe_error(e: &reqwest::Error) -> String {
    let mut out = e.to_string();
    let mut cause = std::error::Error::source(e);
    while let Some(c) = cause {
        out.push_str(" — ");
        out.push_str(&c.to_string());
        cause = c.source();
    }
    out
}

fn without_changelogs(path_and_query: &str) -> String {
    let (path, query) = path_and_query.split_once('?').unwrap_or((path_and_query, ""));
    let parts: Vec<&str> = path.split('/').collect();
    let list = parts.len() == 4 && parts[1] == "project" && parts[3] == "version";
    if !list || query.contains("include_changelog") {
        return path_and_query.to_string();
    }
    if query.is_empty() {
        format!("{path}?include_changelog=false")
    } else {
        format!("{path}?{query}&include_changelog=false")
    }
}

pub(crate) fn is_modrinth_id(id: &str) -> bool {
    (6..=12).contains(&id.len()) && id.bytes().all(|c| c.is_ascii_alphanumeric())
}

pub(crate) async fn changelogs(client: &reqwest::Client, ids: &[String]) -> Result<HashMap<String, String>, String> {
    let ids: Vec<&str> = ids.iter().map(String::as_str).filter(|id| is_modrinth_id(id)).collect();
    let mut out = HashMap::new();
    for chunk in ids.chunks(50) {
        let list = api_get(client, &format!("/versions?ids={}", json_list(chunk))).await?;
        for v in list.as_array().into_iter().flatten() {
            if let (Some(id), Some(log)) = (v["id"].as_str(), v["changelog"].as_str()) {
                out.insert(id.to_string(), log.to_string());
            }
        }
    }
    Ok(out)
}

pub(crate) async fn api_get(client: &reqwest::Client, path_and_query: &str) -> Result<Value, String> {
    let path_and_query = without_changelogs(path_and_query);
    let path_and_query = path_and_query.as_str();
    let mut last = String::from("Modrinth недоступен");
    for base in API_BASES {
        match haul::send(client.get(format!("{base}{path_and_query}"))).await? {
            Ok(resp) if resp.status().is_success() => return resp.json().await.map_err(|e| e.to_string()),
            Ok(resp) if resp.status().as_u16() == 404 => return Err("Не найдено на Modrinth".into()),
            Ok(resp) => last = format!("Modrinth ответил {}", resp.status().as_u16()),
            Err(e) => last = format!("Modrinth недоступен: {e}"),
        }
    }
    Err(last)
}

pub(crate) async fn api_post(client: &reqwest::Client, path: &str, body: &Value) -> Result<Value, String> {
    let mut last = String::from("Modrinth недоступен");
    for base in API_BASES {
        for attempt in 0..3 {
            match haul::send(client.post(format!("{base}{path}")).json(body)).await? {
                Ok(resp) if resp.status().is_success() => return resp.json().await.map_err(|e| e.to_string()),
                Ok(resp) if resp.status().as_u16() == 429 && attempt < 2 => {
                    let wait = resp
                        .headers()
                        .get("x-ratelimit-reset")
                        .and_then(|v| v.to_str().ok())
                        .and_then(|v| v.trim().parse::<u64>().ok())
                        .unwrap_or(2)
                        .clamp(1, 10);
                    tokio::time::sleep(Duration::from_secs(wait)).await;
                }
                Ok(resp) => {
                    last = format!("Modrinth ответил {}", resp.status().as_u16());
                    break;
                }
                Err(e) => {
                    last = format!("Modrinth недоступен: {e}");
                    break;
                }
            }
        }
    }
    Err(last)
}

pub(crate) fn json_list(values: &[&str]) -> String {
    let inner = values.iter().map(|v| format!("\"{v}\"")).collect::<Vec<_>>().join(",");
    urlencode(&format!("[{inner}]"))
}

pub(crate) fn urlencode(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => out.push(b as char),
            _ => out.push_str(&format!("%{:02X}", b)),
        }
    }
    out
}

pub(super) fn strings(v: &Value) -> Vec<String> {
    v.as_array()
        .into_iter()
        .flatten()
        .filter_map(|s| s.as_str().map(str::to_string))
        .collect()
}

pub(crate) fn with_mirrors(urls: &[String]) -> Vec<String> {
    let mut out: Vec<String> = urls.to_vec();
    for url in urls {
        if let Some(rest) = url.strip_prefix(CDN_ORIGIN) {
            out.push(format!("{CDN_MIRROR}{rest}"));
        }
    }
    out
}

#[cfg(test)]
mod lean_tests {
    use super::*;

    #[test]
    fn version_lists_skip_changelogs() {
        assert_eq!(without_changelogs("/project/abc/version"), "/project/abc/version?include_changelog=false");
        assert_eq!(without_changelogs("/project/abc/version?loaders=[1]"), "/project/abc/version?loaders=[1]&include_changelog=false");
        assert_eq!(without_changelogs("/version/abc"), "/version/abc");
        assert_eq!(without_changelogs("/versions?ids=[1]"), "/versions?ids=[1]");
        assert_eq!(without_changelogs("/project/abc"), "/project/abc");
    }
}
