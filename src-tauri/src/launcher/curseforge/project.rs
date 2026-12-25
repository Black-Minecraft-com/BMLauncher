use serde_json::Value;

use crate::launcher::modpack::PackVersion;
use crate::launcher::project_page::{self, GalleryImage, ProjectDetails, ProjectLink, ProjectMember, ProjectVersion};

use super::api::{get, http, opt_url, text};
use super::catalog::slugs;
use super::files::all_files;
use super::ids::{
    class_slug, class_type, file_game_versions, file_loaders, is_game_version, project_key, project_num, version_key,
};

pub(super) async fn mod_info(client: &reqwest::Client, mod_id: u64) -> Result<Value, String> {
    Ok(get(client, &format!("/mods/{mod_id}")).await?["data"].take())
}

fn page_url(m: &Value) -> Option<String> {
    opt_url(&m["links"]["websiteUrl"]).or_else(|| {
        let slug = m["slug"].as_str()?;
        Some(format!("https://www.curseforge.com/minecraft/{}/{slug}", class_slug(m["classId"].as_u64().unwrap_or(6))))
    })
}

fn index_loader(n: u64) -> Option<&'static str> {
    match n {
        1 => Some("forge"),
        4 => Some("fabric"),
        5 => Some("quilt"),
        6 => Some("neoforge"),
        _ => None,
    }
}

pub async fn details(project_id: &str) -> Result<ProjectDetails, String> {
    let id = project_num(project_id)?;
    let client = http()?;
    let m = mod_info(&client, id).await?;
    let body = get(&client, &format!("/mods/{id}/description"))
        .await
        .ok()
        .and_then(|d| d["data"].as_str().map(str::to_string))
        .unwrap_or_default();
    let mut links = Vec::new();
    for (kind, key) in [("source", "sourceUrl"), ("issues", "issuesUrl"), ("wiki", "wikiUrl")] {
        if let Some(url) = opt_url(&m["links"][key]) {
            links.push(ProjectLink { kind: kind.into(), url });
        }
    }
    let mut loaders: Vec<String> = Vec::new();
    let mut game_versions: Vec<String> = Vec::new();
    for idx in m["latestFilesIndexes"].as_array().into_iter().flatten() {
        if let Some(l) = idx["modLoader"].as_u64().and_then(index_loader) {
            if !loaders.iter().any(|x| x == l) {
                loaders.push(l.to_string());
            }
        }
        if let Some(v) = idx["gameVersion"].as_str().filter(|v| is_game_version(v)) {
            if !game_versions.iter().any(|x| x == v) {
                game_versions.push(v.to_string());
            }
        }
    }
    Ok(ProjectDetails {
        project_id: project_key(id),
        slug: text(&m["slug"]),
        project_type: class_type(m["classId"].as_u64().unwrap_or(6)).to_string(),
        title: text(&m["name"]),
        description: text(&m["summary"]),
        body_html: project_page::clean_html(&body),
        icon_url: opt_url(&m["logo"]["url"]).or_else(|| opt_url(&m["logo"]["thumbnailUrl"])),
        color: None,
        downloads: m["downloadCount"].as_f64().map(|d| d as u64).unwrap_or(0),
        follows: m["thumbsUpCount"].as_u64().unwrap_or(0),
        categories: slugs(&m["categories"]),
        loaders,
        game_versions,
        client_side: String::new(),
        server_side: String::new(),
        license_id: String::new(),
        license_name: String::new(),
        license_url: None,
        published: text(&m["dateReleased"]),
        updated: text(&m["dateModified"]),
        gallery: m["screenshots"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|s| {
                Some(GalleryImage {
                    url: opt_url(&s["url"])?,
                    title: s["title"].as_str().filter(|t| !t.trim().is_empty()).map(str::to_string),
                    description: s["description"].as_str().filter(|t| !t.trim().is_empty()).map(str::to_string),
                })
            })
            .collect(),
        links,
        members: m["authors"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|a| ProjectMember { name: text(&a["name"]), role: "Author".into(), avatar_url: opt_url(&a["avatarUrl"]) })
            .filter(|a| !a.name.is_empty())
            .collect(),
        page_url: page_url(&m),
    })
}

pub(super) fn release_type(file: &Value) -> &'static str {
    match file["releaseType"].as_u64() {
        Some(2) => "beta",
        Some(3) => "alpha",
        _ => "release",
    }
}

pub async fn versions(project_id: &str) -> Result<Vec<ProjectVersion>, String> {
    let id = project_num(project_id)?;
    let client = http()?;
    Ok(all_files(&client, id)
        .await?
        .iter()
        .filter(|f| f["isServerPack"].as_bool() != Some(true))
        .filter_map(|f| {
            let file_id = f["id"].as_u64()?;
            Some(ProjectVersion {
                id: version_key(id, file_id),
                name: text(&f["displayName"]),
                version_number: text(&f["displayName"]),
                version_type: release_type(f).into(),
                game_versions: file_game_versions(f),
                loaders: file_loaders(f),
                published: text(&f["fileDate"]),
                downloads: f["downloadCount"].as_u64().unwrap_or(0),
                file_name: f["fileName"].as_str().map(str::to_string),
                size: f["fileLength"].as_u64().unwrap_or(0),
                changelog_html: String::new(),
            })
        })
        .collect())
}

pub async fn pack_versions(project_id: &str) -> Result<Vec<PackVersion>, String> {
    Ok(versions(project_id)
        .await?
        .into_iter()
        .map(|v| PackVersion {
            id: v.id,
            name: v.name,
            version_number: v.version_number,
            version_type: v.version_type,
            game_versions: v.game_versions,
            loaders: v.loaders,
            published: v.published,
        })
        .collect())
}
