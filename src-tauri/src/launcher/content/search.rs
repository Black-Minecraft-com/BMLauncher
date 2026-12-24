use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::api::{api_get, http, strings, urlencode};
use super::target::{compatible_loaders, folder_for, instance_target};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchHit {
    pub project_id: String,
    pub slug: String,
    pub title: String,
    pub description: String,
    pub author: String,
    pub icon_url: Option<String>,
    pub downloads: u64,
    pub follows: u64,
    pub categories: Vec<String>,
    pub updated: String,
    pub gallery: Option<String>,
    pub color: Option<u32>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchPage {
    pub hits: Vec<SearchHit>,
    pub total: u64,
    pub page: u32,
    pub pages: u32,
}

pub(crate) const PAGE_SIZE: u32 = 20;
const SORTS: &[&str] = &["relevance", "downloads", "follows", "newest", "updated"];

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchQuery {
    pub query: String,
    pub project_type: String,
    #[serde(default)]
    pub row_id: Option<String>,
    #[serde(default)]
    pub match_instance: bool,
    #[serde(default)]
    pub page: u32,
    #[serde(default)]
    pub sort: Option<String>,
    #[serde(default)]
    pub categories: Vec<String>,
    #[serde(default)]
    pub exclude_categories: Vec<String>,
    #[serde(default)]
    pub game_versions: Vec<String>,
    #[serde(default)]
    pub loaders: Vec<String>,
    #[serde(default)]
    pub exclude_loaders: Vec<String>,
    #[serde(default)]
    pub environment: Option<String>,
    #[serde(default)]
    pub open_source: bool,
    #[serde(default)]
    pub exclude_disclosures: Vec<String>,
    #[serde(default)]
    pub source: Option<String>,
}

fn facet_value(s: &str) -> Option<&str> {
    let s = s.trim();
    (!s.is_empty() && s.len() <= 64 && s.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'+')))
        .then_some(s)
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CategoryTag {
    pub name: String,
    pub header: String,
    pub icon: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
}

fn category_type(project_type: &str) -> &str {
    if project_type == "datapack" {
        "mod"
    } else {
        project_type
    }
}

pub async fn categories(project_type: &str) -> Result<Vec<CategoryTag>, String> {
    static CACHE: std::sync::OnceLock<Vec<Value>> = std::sync::OnceLock::new();
    let all = match CACHE.get() {
        Some(v) => v.clone(),
        None => {
            let client = http()?;
            let list = api_get(&client, "/tag/category").await?.as_array().cloned().unwrap_or_default();
            let _ = CACHE.set(list.clone());
            list
        }
    };
    let wanted = category_type(project_type);
    Ok(all
        .iter()
        .filter(|c| c["project_type"].as_str() == Some(wanted))
        .map(|c| CategoryTag {
            name: c["name"].as_str().unwrap_or_default().to_string(),
            header: c["header"].as_str().unwrap_or_default().to_string(),
            icon: c["icon"].as_str().unwrap_or_default().to_string(),
            label: None,
        })
        .filter(|c| !c.name.is_empty())
        .collect())
}

pub async fn search(q: &SearchQuery) -> Result<SearchPage, String> {
    let project_type = q.project_type.as_str();
    if project_type != "modpack" && project_type != "datapack" {
        folder_for(project_type)?;
    }
    let mut facets: Vec<Vec<String>> = vec![vec![format!("project_type:{project_type}")]];
    let row = q
        .row_id
        .as_deref()
        .filter(|r| !r.is_empty() && q.match_instance && project_type != "modpack");
    let mut instance_loaders = false;
    if let Some(rid) = row {
        let target = instance_target(rid)?;
        facets.push(vec![format!("versions:{}", target.game_version)]);
        if project_type == "mod" {
            let loaders = compatible_loaders(target.loader.as_deref());
            if !loaders.is_empty() {
                facets.push(loaders.iter().map(|l| format!("categories:{l}")).collect());
                instance_loaders = true;
            }
        }
    } else {
        let versions: Vec<String> = q.game_versions.iter().filter_map(|v| facet_value(v)).map(|v| format!("versions:{v}")).collect();
        if !versions.is_empty() {
            facets.push(versions);
        }
    }
    if !instance_loaders {
        let loaders: Vec<String> = q.loaders.iter().filter_map(|l| facet_value(l)).map(|l| format!("categories:{l}")).collect();
        if !loaders.is_empty() {
            facets.push(loaders);
        }
    }
    for cat in q.categories.iter().filter_map(|c| facet_value(c)) {
        facets.push(vec![format!("categories:{cat}")]);
    }
    for id in q.exclude_categories.iter().chain(q.exclude_loaders.iter()).filter_map(|c| facet_value(c)) {
        facets.push(vec![format!("categories!={id}")]);
    }
    match q.environment.as_deref() {
        Some("client") => facets.push(vec!["client_side:required".into()]),
        Some("server") => facets.push(vec!["server_side:required".into()]),
        _ => {}
    }
    if q.open_source {
        facets.push(vec!["open_source:true".into()]);
    }
    for id in q.exclude_disclosures.iter().filter_map(|d| facet_value(d)) {
        facets.push(vec![format!("disclosure_types!={id}")]);
    }
    let facets_json = serde_json::to_string(&facets).map_err(|e| e.to_string())?;
    let default_sort = if q.query.trim().is_empty() { "downloads" } else { "relevance" };
    let index = q.sort.as_deref().filter(|s| SORTS.contains(s)).unwrap_or(default_sort);
    let offset = q.page.saturating_sub(1) * PAGE_SIZE;
    let path = format!(
        "/search?query={}&facets={}&index={index}&limit={PAGE_SIZE}&offset={offset}",
        urlencode(q.query.trim()),
        urlencode(&facets_json)
    );
    let client = http()?;
    let body = api_get(&client, &path).await?;
    let hits = body["hits"]
        .as_array()
        .map(|arr| {
            arr.iter()
                .map(|h| SearchHit {
                    project_id: h["project_id"].as_str().unwrap_or_default().to_string(),
                    slug: h["slug"].as_str().unwrap_or_default().to_string(),
                    title: h["title"].as_str().unwrap_or_default().to_string(),
                    description: h["description"].as_str().unwrap_or_default().to_string(),
                    author: h["author"].as_str().unwrap_or_default().to_string(),
                    icon_url: h["icon_url"].as_str().filter(|s| !s.is_empty()).map(str::to_string),
                    downloads: h["downloads"].as_u64().unwrap_or(0),
                    follows: h["follows"].as_u64().unwrap_or(0),
                    categories: strings(&h["display_categories"]),
                    updated: h["date_modified"].as_str().unwrap_or_default().to_string(),
                    gallery: h["featured_gallery"]
                        .as_str()
                        .filter(|s| !s.is_empty())
                        .map(str::to_string)
                        .or_else(|| strings(&h["gallery"]).into_iter().next()),
                    color: h["color"].as_u64().map(|c| c as u32),
                })
                .filter(|h| !h.project_id.is_empty())
                .collect()
        })
        .unwrap_or_default();
    let total = body["total_hits"].as_u64().unwrap_or(0);
    Ok(SearchPage {
        hits,
        total,
        page: q.page.max(1),
        pages: total.div_ceil(PAGE_SIZE as u64).max(1) as u32,
    })
}
