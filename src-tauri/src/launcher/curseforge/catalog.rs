use std::collections::HashMap;
use std::sync::Mutex;

use serde_json::Value;

use crate::launcher::content::{self, CategoryTag, SearchHit, SearchPage, SearchQuery};

use super::api::{MINECRAFT_GAME_ID, get, http, json_param, opt_url, text};
use super::ids::{class_id, is_game_version, loader_type, project_key};

const MAX_RESULTS: u32 = 10_000;

fn category_ids() -> &'static Mutex<HashMap<String, u64>> {
    static IDS: std::sync::OnceLock<Mutex<HashMap<String, u64>>> = std::sync::OnceLock::new();
    IDS.get_or_init(|| Mutex::new(HashMap::new()))
}

fn icon_html(url: Option<String>) -> String {
    url.filter(|u| u.starts_with("https://") && !u.contains(['"', '<', '>', '\'', ' ']))
        .map(|u| format!("<img src=\"{u}\" alt=\"\" loading=\"lazy\" />"))
        .unwrap_or_default()
}

pub async fn categories(project_type: &str) -> Result<Vec<CategoryTag>, String> {
    static CACHE: std::sync::OnceLock<Mutex<HashMap<u64, Vec<CategoryTag>>>> = std::sync::OnceLock::new();
    let class = class_id(project_type)?;
    let cache = CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    if let Some(list) = cache.lock().ok().and_then(|c| c.get(&class).cloned()) {
        return Ok(list);
    }
    let client = http()?;
    let body = get(&client, &format!("/categories?gameId={MINECRAFT_GAME_ID}&classId={class}")).await?;
    let mut list: Vec<(CategoryTag, u64)> = body["data"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|c| c["isClass"].as_bool() != Some(true))
        .filter_map(|c| {
            let slug = c["slug"].as_str()?.to_string();
            let id = c["id"].as_u64()?;
            Some((
                CategoryTag {
                    name: slug,
                    header: "categories".into(),
                    icon: icon_html(opt_url(&c["iconUrl"])),
                    label: Some(text(&c["name"])),
                },
                id,
            ))
        })
        .collect();
    list.sort_by(|a, b| a.0.label.cmp(&b.0.label));
    if let Ok(mut ids) = category_ids().lock() {
        for (tag, id) in &list {
            ids.insert(tag.name.clone(), *id);
        }
    }
    let tags: Vec<CategoryTag> = list.into_iter().map(|(t, _)| t).collect();
    if let Ok(mut c) = cache.lock() {
        c.insert(class, tags.clone());
    }
    Ok(tags)
}

pub(super) fn slugs(v: &Value) -> Vec<String> {
    v.as_array().into_iter().flatten().filter_map(|c| c["slug"].as_str().map(str::to_string)).collect()
}

fn hit_from(m: &Value) -> Option<SearchHit> {
    let id = m["id"].as_u64()?;
    Some(SearchHit {
        project_id: project_key(id),
        slug: text(&m["slug"]),
        title: text(&m["name"]),
        description: text(&m["summary"]),
        author: m["authors"].as_array().and_then(|a| a.first()).map(|a| text(&a["name"])).unwrap_or_default(),
        icon_url: opt_url(&m["logo"]["thumbnailUrl"]).or_else(|| opt_url(&m["logo"]["url"])),
        downloads: m["downloadCount"].as_f64().map(|d| d as u64).unwrap_or(0),
        follows: m["thumbsUpCount"].as_u64().unwrap_or(0),
        categories: slugs(&m["categories"]),
        updated: text(&m["dateModified"]),
        gallery: m["screenshots"].as_array().and_then(|s| s.first()).and_then(|s| opt_url(&s["thumbnailUrl"]).or_else(|| opt_url(&s["url"]))),
        color: None,
    })
}

fn sort_field(sort: Option<&str>, has_query: bool) -> u32 {
    match sort {
        Some("downloads") => 6,
        Some("follows") => 12,
        Some("newest") => 11,
        Some("updated") => 3,
        Some("relevance") => 2,
        _ if has_query => 2,
        _ => 6,
    }
}

pub async fn search(q: &SearchQuery) -> Result<SearchPage, String> {
    let class = class_id(&q.project_type)?;
    let page_size = content::PAGE_SIZE;
    let page = q.page.max(1);
    let index = (page - 1) * page_size;
    if index + page_size > MAX_RESULTS {
        return Ok(SearchPage { hits: Vec::new(), total: 0, page, pages: 1 });
    }
    let query = q.query.trim();
    let mut path = format!(
        "/mods/search?gameId={MINECRAFT_GAME_ID}&classId={class}&sortField={}&sortOrder=desc&index={index}&pageSize={page_size}",
        sort_field(q.sort.as_deref(), !query.is_empty())
    );
    if !query.is_empty() {
        path.push_str(&format!("&searchFilter={}", content::urlencode(query)));
    }
    let versions: Vec<String> = q.game_versions.iter().map(|v| v.trim().to_string()).filter(|v| is_game_version(v)).take(4).collect();
    if !versions.is_empty() {
        path.push_str(&format!("&gameVersions={}", json_param(&versions)));
    }
    if q.project_type == "mod" || q.project_type == "modpack" {
        let loaders: Vec<u32> = q.loaders.iter().filter_map(|l| loader_type(l.trim())).collect();
        if !loaders.is_empty() {
            path.push_str(&format!("&modLoaderTypes={}", json_param(&loaders)));
        }
    }
    if !q.categories.is_empty() {
        let _ = categories(&q.project_type).await;
        let ids: Vec<u64> = {
            let map = category_ids().lock().map_err(|_| "Категории CurseForge недоступны")?;
            q.categories.iter().filter_map(|c| map.get(c.trim()).copied()).take(10).collect()
        };
        if !ids.is_empty() {
            path.push_str(&format!("&categoryIds={}", json_param(&ids)));
        }
    }
    let client = http()?;
    let body = get(&client, &path).await?;
    let hits: Vec<SearchHit> = body["data"].as_array().into_iter().flatten().filter_map(hit_from).collect();
    let total = body["pagination"]["totalCount"].as_u64().unwrap_or(0).min(MAX_RESULTS as u64);
    Ok(SearchPage { hits, total, page, pages: total.div_ceil(page_size as u64).max(1) as u32 })
}
