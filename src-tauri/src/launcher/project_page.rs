use std::collections::HashMap;
use serde::Serialize;
use serde_json::Value;

use crate::launcher::content::{api_get, http, urlencode};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameVersionTag {
    pub version: String,
    pub release: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GalleryImage {
    pub url: String,
    pub title: Option<String>,
    pub description: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectLink {
    pub kind: String,
    pub url: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectMember {
    pub name: String,
    pub role: String,
    pub avatar_url: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectDetails {
    pub project_id: String,
    pub slug: String,
    pub project_type: String,
    pub title: String,
    pub description: String,
    pub body_html: String,
    pub icon_url: Option<String>,
    pub color: Option<u32>,
    pub downloads: u64,
    pub follows: u64,
    pub categories: Vec<String>,
    pub loaders: Vec<String>,
    pub game_versions: Vec<String>,
    pub client_side: String,
    pub server_side: String,
    pub license_id: String,
    pub license_name: String,
    pub license_url: Option<String>,
    pub published: String,
    pub updated: String,
    pub gallery: Vec<GalleryImage>,
    pub links: Vec<ProjectLink>,
    pub members: Vec<ProjectMember>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page_url: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectVersion {
    pub id: String,
    pub name: String,
    pub version_number: String,
    pub version_type: String,
    pub game_versions: Vec<String>,
    pub loaders: Vec<String>,
    pub published: String,
    pub downloads: u64,
    pub file_name: Option<String>,
    pub size: u64,
    pub changelog_html: String,
}

fn strings(v: &Value) -> Vec<String> {
    v.as_array()
        .into_iter()
        .flatten()
        .filter_map(|s| s.as_str().map(str::to_string))
        .collect()
}

fn text(v: &Value) -> String {
    v.as_str().unwrap_or_default().to_string()
}

fn opt_text(v: &Value) -> Option<String> {
    v.as_str().filter(|s| !s.trim().is_empty()).map(str::to_string)
}

fn valid_id(id: &str) -> Result<&str, String> {
    let id = id.trim();
    if id.is_empty() || id.len() > 64 || !id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_') {
        return Err("Не похоже на проект Modrinth".into());
    }
    Ok(id)
}

pub fn render_markdown(src: &str) -> String {
    use pulldown_cmark::{html, Options, Parser};
    let mut opts = Options::empty();
    opts.insert(Options::ENABLE_TABLES);
    opts.insert(Options::ENABLE_STRIKETHROUGH);
    opts.insert(Options::ENABLE_TASKLISTS);
    let parser = Parser::new_ext(src, opts);
    let mut raw = String::with_capacity(src.len() * 2);
    html::push_html(&mut raw, parser);
    clean_html(&raw)
}

pub fn clean_html(raw: &str) -> String {
    ammonia::Builder::default()
        .add_tags(["details", "summary", "center", "font"])
        .add_generic_attributes(["align", "width", "height"])
        .link_rel(Some("noopener noreferrer"))
        .url_schemes(["http", "https", "mailto"].into_iter().collect())
        .clean(raw)
        .to_string()
}

pub async fn game_versions() -> Result<Vec<GameVersionTag>, String> {
    static CACHE: std::sync::OnceLock<Vec<GameVersionTag>> = std::sync::OnceLock::new();
    if let Some(v) = CACHE.get() {
        return Ok(v.clone());
    }
    let client = http()?;
    let list: Vec<GameVersionTag> = api_get(&client, "/tag/game_version")
        .await?
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|v| {
            let version = v["version"].as_str()?.to_string();
            Some(GameVersionTag { release: v["version_type"].as_str() == Some("release"), version })
        })
        .collect();
    let _ = CACHE.set(list.clone());
    Ok(list)
}

pub async fn details(id: &str) -> Result<ProjectDetails, String> {
    let id = valid_id(id)?;
    let client = http()?;
    let p = api_get(&client, &format!("/project/{}", urlencode(id))).await?;
    let members = api_get(&client, &format!("/project/{}/members", urlencode(id)))
        .await
        .ok()
        .and_then(|m| m.as_array().cloned())
        .unwrap_or_default();
    let mut members: Vec<(i64, ProjectMember)> = members
        .iter()
        .filter(|m| m["accepted"].as_bool() != Some(false))
        .map(|m| {
            (
                m["ordering"].as_i64().unwrap_or(0),
                ProjectMember {
                    name: text(&m["user"]["username"]),
                    role: text(&m["role"]),
                    avatar_url: opt_text(&m["user"]["avatar_url"]),
                },
            )
        })
        .filter(|(_, m)| !m.name.is_empty())
        .collect();
    members.sort_by_key(|(o, _)| *o);

    let mut gallery: Vec<(bool, i64, GalleryImage)> = p["gallery"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|g| {
            let url = opt_text(&g["raw_url"]).or_else(|| opt_text(&g["url"]))?;
            Some((
                g["featured"].as_bool().unwrap_or(false),
                g["ordering"].as_i64().unwrap_or(0),
                GalleryImage { url, title: opt_text(&g["title"]), description: opt_text(&g["description"]) },
            ))
        })
        .collect();
    gallery.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));

    let mut links = Vec::new();
    for (kind, key) in [("source", "source_url"), ("issues", "issues_url"), ("wiki", "wiki_url"), ("discord", "discord_url")] {
        if let Some(url) = opt_text(&p[key]).filter(|u| u.starts_with("https://") || u.starts_with("http://")) {
            links.push(ProjectLink { kind: kind.into(), url });
        }
    }
    for d in p["donation_urls"].as_array().into_iter().flatten() {
        if let Some(url) = opt_text(&d["url"]).filter(|u| u.starts_with("https://")) {
            links.push(ProjectLink { kind: "donate".into(), url });
        }
    }

    let mut categories = strings(&p["categories"]);
    for c in strings(&p["additional_categories"]) {
        if !categories.contains(&c) {
            categories.push(c);
        }
    }

    Ok(ProjectDetails {
        project_id: text(&p["id"]),
        slug: text(&p["slug"]),
        project_type: text(&p["project_type"]),
        title: text(&p["title"]),
        description: text(&p["description"]),
        body_html: render_markdown(p["body"].as_str().unwrap_or_default()),
        icon_url: opt_text(&p["icon_url"]),
        color: p["color"].as_u64().map(|c| c as u32),
        downloads: p["downloads"].as_u64().unwrap_or(0),
        follows: p["followers"].as_u64().unwrap_or(0),
        categories,
        loaders: strings(&p["loaders"]),
        game_versions: strings(&p["game_versions"]),
        client_side: text(&p["client_side"]),
        server_side: text(&p["server_side"]),
        license_id: text(&p["license"]["id"]),
        license_name: text(&p["license"]["name"]),
        license_url: opt_text(&p["license"]["url"]),
        published: text(&p["published"]),
        updated: text(&p["updated"]),
        gallery: gallery.into_iter().map(|(_, _, g)| g).collect(),
        links,
        members: members.into_iter().map(|(_, m)| m).collect(),
        page_url: None,
    })
}

pub async fn changelogs(ids: &[String]) -> Result<HashMap<String, String>, String> {
    let client = http()?;
    let raw = crate::launcher::content::changelogs(&client, ids).await?;
    Ok(raw.into_iter().map(|(id, log)| (id, render_markdown(&log))).collect())
}

pub async fn versions(id: &str) -> Result<Vec<ProjectVersion>, String> {
    let id = valid_id(id)?;
    let client = http()?;
    let list = api_get(&client, &format!("/project/{}/version", urlencode(id))).await?;
    Ok(list
        .as_array()
        .into_iter()
        .flatten()
        .map(|v| {
            let files = v["files"].as_array().cloned().unwrap_or_default();
            let file = files.iter().find(|f| f["primary"].as_bool() == Some(true)).or_else(|| files.first());
            ProjectVersion {
                id: text(&v["id"]),
                name: text(&v["name"]),
                version_number: text(&v["version_number"]),
                version_type: text(&v["version_type"]),
                game_versions: strings(&v["game_versions"]),
                loaders: strings(&v["loaders"]),
                published: text(&v["date_published"]),
                downloads: v["downloads"].as_u64().unwrap_or(0),
                file_name: file.and_then(|f| opt_text(&f["filename"])),
                size: file.and_then(|f| f["size"].as_u64()).unwrap_or(0),
                changelog_html: render_markdown(v["changelog"].as_str().unwrap_or_default()),
            }
        })
        .filter(|v| !v.id.is_empty())
        .collect())
}
