use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::launcher::content::{http, urlencode};

const API_V3: &str = "https://api.modrinth.com/v3";
const PAGE_SIZE: u32 = 20;
const OFFLINE_CATEGORY: &str = "offline-mode";

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ServerQuery {
    #[serde(default)]
    pub query: String,
    #[serde(default)]
    pub page: u32,
    #[serde(default)]
    pub sort: Option<String>,
    #[serde(default)]
    pub categories: Vec<String>,
    #[serde(default)]
    pub exclude_categories: Vec<String>,
    #[serde(default)]
    pub regions: Vec<String>,
    #[serde(default)]
    pub languages: Vec<String>,
    #[serde(default)]
    pub game_versions: Vec<String>,
    #[serde(default)]
    pub offline_only: bool,
    #[serde(default)]
    pub exclude_disclosures: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ServerHit {
    pub project_id: String,
    pub slug: String,
    pub name: String,
    pub summary: String,
    pub icon_url: Option<String>,
    pub banner: Option<String>,
    pub color: Option<u32>,
    pub categories: Vec<String>,
    pub address: String,
    pub players_online: Option<u64>,
    pub players_max: Option<u64>,
    pub latency_ms: Option<u64>,
    pub region: Option<String>,
    pub languages: Vec<String>,
    pub content_kind: String,
    pub recommended_version: Option<String>,
    pub game_versions: Vec<String>,
    pub offline_mode: bool,
    pub plays_2w: u64,
    pub follows: u64,
    pub pack_project_id: Option<String>,
    pub pack_version_id: Option<String>,
    pub pack_name: Option<String>,
    pub pack_icon: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ServerLink {
    pub kind: String,
    pub url: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ServerDetails {
    pub server: ServerHit,
    pub body_html: String,
    pub gallery: Vec<String>,
    pub links: Vec<ServerLink>,
    pub published: String,
    pub updated: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ServerPage {
    pub hits: Vec<ServerHit>,
    pub total: u64,
    pub page: u32,
    pub pages: u32,
}

fn token(s: &str) -> Option<&str> {
    let s = s.trim();
    (!s.is_empty()
        && s.len() <= 64
        && s.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'+')))
    .then_some(s)
}

fn list(values: &[String]) -> Option<String> {
    let items: Vec<String> = values.iter().filter_map(|v| token(v)).map(|v| format!("\"{v}\"")).collect();
    (!items.is_empty()).then(|| items.join(", "))
}

fn strings(v: &Value) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for s in v.as_array().into_iter().flatten().filter_map(|s| s.as_str()) {
        if !s.is_empty() && !out.iter().any(|x| x == s) {
            out.push(s.to_string());
        }
    }
    out
}

fn sort_index(sort: Option<&str>) -> Option<&'static str> {
    match sort.unwrap_or("players") {
        "players" => Some("minecraft_java_server.ping.data.players_online"),
        "plays" => Some("minecraft_java_server.verified_plays_2w"),
        "follows" => Some("follows"),
        "newest" => Some("date_created"),
        "updated" => Some("date_modified"),
        _ => None,
    }
}

fn build_filters(q: &ServerQuery) -> String {
    let mut parts = vec![
        "project_types = minecraft_java_server".to_string(),
        "minecraft_java_server.ping.data EXISTS".to_string(),
    ];
    if q.offline_only {
        parts.push(format!("categories IN [\"{OFFLINE_CATEGORY}\"]"));
    }
    if let Some(v) = list(&q.game_versions) {
        parts.push(format!("minecraft_java_server.content.supported_game_versions IN [{v}]"));
    }
    if let Some(v) = list(&q.regions) {
        parts.push(format!("minecraft_server.region IN [{v}]"));
    }
    if let Some(v) = list(&q.languages) {
        parts.push(format!("minecraft_server.languages IN [{v}]"));
    }
    let mut kinds = Vec::new();
    let mut not_kinds = Vec::new();
    for c in &q.categories {
        match c.as_str() {
            "type-vanilla" => kinds.push("vanilla".to_string()),
            "type-modded" => kinds.push("modpack".to_string()),
            other if other != OFFLINE_CATEGORY => {
                if let Some(t) = token(other) {
                    parts.push(format!("categories IN [\"{t}\"]"));
                }
            }
            _ => {}
        }
    }
    for c in &q.exclude_categories {
        match c.as_str() {
            "type-vanilla" => not_kinds.push("vanilla".to_string()),
            "type-modded" => not_kinds.push("modpack".to_string()),
            other if other != OFFLINE_CATEGORY => {
                if let Some(t) = token(other) {
                    parts.push(format!("categories NOT IN [\"{t}\"]"));
                }
            }
            _ => {}
        }
    }
    if let Some(v) = list(&kinds) {
        parts.push(format!("minecraft_java_server.content.kind IN [{v}]"));
    }
    if let Some(v) = list(&not_kinds) {
        parts.push(format!("minecraft_java_server.content.kind NOT IN [{v}]"));
    }
    for d in q.exclude_disclosures.iter().filter_map(|d| token(d)) {
        parts.push(format!("NOT disclosure_types = \"{d}\""));
    }
    parts.join(" AND ")
}

fn opt(v: &Value) -> Option<String> {
    v.as_str().map(str::trim).filter(|s| !s.is_empty()).map(str::to_string)
}

fn hit(h: &Value) -> Option<ServerHit> {
    let project_id = h["project_id"].as_str()?.to_string();
    let java = &h["minecraft_java_server"];
    let server = &h["minecraft_server"];
    let ping = &java["ping"]["data"];
    let categories = strings(&h["categories"]);
    let latency = ping["latency"]["secs"]
        .as_u64()
        .zip(ping["latency"]["nanos"].as_u64())
        .map(|(s, n)| s * 1000 + n / 1_000_000);
    Some(ServerHit {
        slug: h["slug"].as_str().unwrap_or_default().to_string(),
        name: h["name"].as_str().unwrap_or_default().to_string(),
        summary: h["summary"].as_str().unwrap_or_default().to_string(),
        icon_url: h["icon_url"].as_str().filter(|s| !s.is_empty()).map(str::to_string),
        banner: h["featured_gallery"]
            .as_str()
            .filter(|s| !s.is_empty())
            .map(str::to_string)
            .or_else(|| strings(&h["gallery"]).into_iter().next()),
        color: h["color"].as_u64().map(|c| c as u32),
        offline_mode: categories.iter().any(|c| c == OFFLINE_CATEGORY),
        categories: strings(&h["display_categories"]),
        address: java["address"].as_str().unwrap_or_default().trim().to_string(),
        players_online: ping["players_online"].as_u64(),
        players_max: ping["players_max"].as_u64(),
        latency_ms: latency,
        region: server["region"].as_str().filter(|s| !s.is_empty()).map(str::to_string),
        languages: strings(&server["languages"]),
        content_kind: java["content"]["kind"].as_str().unwrap_or("vanilla").to_string(),
        recommended_version: java["content"]["recommended_game_version"]
            .as_str()
            .filter(|s| !s.is_empty())
            .map(str::to_string),
        game_versions: strings(&java["content"]["supported_game_versions"]),
        plays_2w: java["verified_plays_2w"].as_u64().unwrap_or(0),
        follows: h["follows"].as_u64().or_else(|| h["followers"].as_u64()).unwrap_or(0),
        pack_project_id: opt(&java["content"]["project_id"]),
        pack_version_id: opt(&java["content"]["version_id"]),
        pack_name: opt(&java["content"]["project_name"]),
        pack_icon: opt(&java["content"]["project_icon"]),
        project_id,
    })
}

const ADDRESS_PREFIXES: [&str; 9] = ["", "play.", "mc.", "go.", "join.", "hub.", "pvp.", "srv.", "www."];

fn address_candidates(query: &str) -> Vec<String> {
    let q = query.trim().to_ascii_lowercase();
    let q = q.trim_start_matches("https://").trim_start_matches("http://").trim_end_matches('/');
    let (host, port) = match q.rsplit_once(':') {
        Some((h, p)) if !p.is_empty() && p.len() <= 5 && p.bytes().all(|b| b.is_ascii_digit()) => (h, Some(p)),
        _ => (q, None),
    };
    let host = host.trim_end_matches('.');
    let valid = host.len() <= 100
        && host.contains('.')
        && !host.starts_with('.')
        && host.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-'));
    if !valid {
        return Vec::new();
    }
    let base = ADDRESS_PREFIXES[1..]
        .iter()
        .find_map(|p| host.strip_prefix(p).filter(|rest| rest.contains('.')))
        .unwrap_or(host);
    let mut out: Vec<String> = Vec::new();
    let mut push = |s: String| {
        if !out.contains(&s) {
            out.push(s);
        }
    };
    for h in std::iter::once(host.to_string()).chain(ADDRESS_PREFIXES.iter().map(|p| format!("{p}{base}"))) {
        match port {
            Some(p) => {
                push(format!("{h}:{p}"));
                if p == "25565" {
                    push(h.clone());
                }
            }
            None => {
                push(h.clone());
                push(format!("{h}:25565"));
            }
        }
    }
    out
}

async fn search_by_address(client: &reqwest::Client, query: &str) -> Vec<ServerHit> {
    let candidates = address_candidates(query);
    if candidates.is_empty() {
        return Vec::new();
    }
    let list = candidates.iter().map(|c| format!("\"{c}\"")).collect::<Vec<_>>().join(", ");
    let filters = format!("project_types = minecraft_java_server AND minecraft_java_server.address IN [{list}]");
    let url = format!("{API_V3}/search?limit=5&new_filters={}", urlencode(&filters));
    let Ok(resp) = client.get(&url).send().await else { return Vec::new() };
    if !resp.status().is_success() {
        return Vec::new();
    }
    let Ok(body) = resp.json::<Value>().await else { return Vec::new() };
    body["hits"].as_array().into_iter().flatten().filter_map(hit).collect()
}

pub async fn search(q: &ServerQuery) -> Result<ServerPage, String> {
    let page = q.page.max(1);
    let offset = (page - 1) * PAGE_SIZE;
    let mut url = format!(
        "{API_V3}/search?limit={PAGE_SIZE}&offset={offset}&new_filters={}",
        urlencode(&build_filters(q))
    );
    let query = q.query.trim();
    if !query.is_empty() {
        url.push_str(&format!("&query={}", urlencode(query)));
    }
    if let Some(index) = sort_index(q.sort.as_deref()) {
        url.push_str(&format!("&index={index}"));
    }
    let client = http()?;
    let by_address = async {
        if page == 1 { search_by_address(&client, query).await } else { Vec::new() }
    };
    let main = async {
        let resp = client.get(&url).send().await.map_err(|_| "Modrinth недоступен".to_string())?;
        if !resp.status().is_success() {
            return Err(format!("Modrinth ответил {}", resp.status().as_u16()));
        }
        resp.json::<Value>().await.map_err(|e| e.to_string())
    };
    let (exact, body) = tokio::join!(by_address, main);
    let body = match body {
        Ok(b) => b,
        Err(_) if !exact.is_empty() => serde_json::json!({ "hits": [], "total_hits": 0 }),
        Err(e) => return Err(e),
    };
    let mut seen = std::collections::HashSet::new();
    let found: Vec<ServerHit> = body["hits"].as_array().into_iter().flatten().filter_map(hit).collect();
    let extra = exact.iter().filter(|h| !found.iter().any(|f| f.project_id == h.project_id)).count() as u64;
    let hits: Vec<ServerHit> = exact
        .into_iter()
        .chain(found)
        .filter(|h| seen.insert(h.project_id.clone()))
        .collect();
    let hits = if q.offline_only { hits.into_iter().filter(|h| h.offline_mode).collect() } else { hits };
    let total = body["total_hits"].as_u64().unwrap_or(0) + extra;
    Ok(ServerPage {
        hits,
        total,
        page,
        pages: total.div_ceil(PAGE_SIZE as u64).max(1) as u32,
    })
}

pub async fn details(id: &str) -> Result<ServerDetails, String> {
    let id = token(id).ok_or("Некорректный сервер")?;
    let client = http()?;
    let resp = client
        .get(format!("{API_V3}/project/{}", urlencode(id)))
        .send()
        .await
        .map_err(|_| "Modrinth недоступен".to_string())?;
    if !resp.status().is_success() {
        return Err(format!("Modrinth ответил {}", resp.status().as_u16()));
    }
    let mut p: Value = resp.json().await.map_err(|e| e.to_string())?;
    let gallery: Vec<String> = p["gallery"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|g| opt(&g["raw_url"]).or_else(|| opt(&g["url"])))
        .collect();
    let mut links = Vec::new();
    if let Some(map) = p["link_urls"].as_object() {
        for (kind, l) in map {
            if let Some(url) = opt(&l["url"]).filter(|u| u.starts_with("https://") || u.starts_with("http://")) {
                links.push(ServerLink { kind: kind.clone(), url });
            }
        }
    }
    let body_html = crate::launcher::project_page::render_markdown(p["description"].as_str().unwrap_or_default());
    let published = p["published"].as_str().unwrap_or_default().to_string();
    let updated = p["updated"].as_str().unwrap_or_default().to_string();
    p["project_id"] = p["id"].clone();
    if p["display_categories"].is_null() {
        p["display_categories"] = p["categories"].clone();
    }
    let gallery_first = gallery.first().cloned();
    let mut server = hit(&p).ok_or("Сервер не найден")?;
    if server.banner.is_none() {
        server.banner = gallery_first;
    }
    Ok(ServerDetails { server, body_html, gallery, links, published, updated })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn address_candidates_cover_common_forms() {
        let c = address_candidates("infplay.ru");
        assert!(c.contains(&"go.infplay.ru".to_string()));
        assert!(c.contains(&"infplay.ru:25565".to_string()));
        let c = address_candidates(" Play.Example.com:25570 ");
        assert!(c.contains(&"play.example.com:25570".to_string()));
        assert!(c.contains(&"mc.example.com:25570".to_string()));
        assert!(!c.contains(&"example.com".to_string()));
        assert!(address_candidates("hypixel").is_empty());
        assert!(address_candidates("best \"pvp\".ru").is_empty());
        assert!(address_candidates("https://mc.example.org/").contains(&"example.org".to_string()));
    }
}
