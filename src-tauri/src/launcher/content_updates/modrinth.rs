use std::collections::HashMap;
use std::sync::Arc;

use serde_json::{Value, json};

use crate::launcher::content;

use super::file_swap::DownloadCache;
use super::planner::ABANDONED_AFTER_DAYS;
use super::report::{Health, VersionBrief};

#[derive(Debug, Clone)]
pub(super) struct RemoteFile {
    url: String,
    sha1: String,
    pub(super) file_name: String,
    pub(super) size: u64,
}

#[derive(Debug, Clone)]
pub(super) struct RemoteVersion {
    pub(super) id: String,
    pub(super) project_id: String,
    pub(super) number: String,
    pub(super) name: String,
    pub(super) published: String,
    pub(super) channel: String,
    pub(super) loaders: Vec<String>,
    pub(super) game_versions: Vec<String>,
    pub(super) hashes: Vec<String>,
    pub(super) file: Option<RemoteFile>,
    look: Option<RemoteFile>,
    pub(super) changelog: String,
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

pub(super) fn timestamp(s: &str) -> Option<chrono::DateTime<chrono::FixedOffset>> {
    chrono::DateTime::parse_from_rfc3339(s).ok()
}

impl RemoteFile {
    fn parse(f: &Value) -> Option<Self> {
        Some(Self {
            url: f["url"].as_str()?.to_string(),
            sha1: f["hashes"]["sha1"].as_str().unwrap_or_default().to_string(),
            file_name: f["filename"].as_str()?.to_string(),
            size: f["size"].as_u64().unwrap_or(0),
        })
    }
}

impl RemoteVersion {
    pub(super) fn is_look(&self, sha1: &str) -> bool {
        self.look.as_ref().is_some_and(|f| f.sha1.eq_ignore_ascii_case(sha1))
    }

    pub(super) fn only_look(mut self) -> Option<Self> {
        self.file = Some(self.look.take()?);
        Some(self)
    }

    fn parse(v: &Value) -> Option<Self> {
        let id = text(&v["id"]);
        if id.is_empty() {
            return None;
        }
        let files = v["files"].as_array().cloned().unwrap_or_default();
        let primary = files.iter().find(|f| f["primary"].as_bool() == Some(true)).or_else(|| files.first());
        Some(Self {
            id,
            project_id: text(&v["project_id"]),
            number: text(&v["version_number"]),
            name: text(&v["name"]),
            published: text(&v["date_published"]),
            channel: text(&v["version_type"]),
            loaders: strings(&v["loaders"]),
            game_versions: strings(&v["game_versions"]),
            hashes: files.iter().filter_map(|f| f["hashes"]["sha1"].as_str().map(str::to_lowercase)).collect(),
            file: primary.and_then(RemoteFile::parse),
            look: files.iter().find(|f| f["file_type"].as_str().is_some_and(|t| t.ends_with("resource-pack"))).and_then(RemoteFile::parse),
            changelog: text(&v["changelog"]),
        })
    }

    pub(super) fn newer_than(&self, other: &RemoteVersion) -> bool {
        if self.id == other.id || self.project_id != other.project_id {
            return false;
        }
        match (timestamp(&self.published), timestamp(&other.published)) {
            (Some(a), Some(b)) => a > b,
            _ => self.published > other.published,
        }
    }

    pub(super) fn brief(&self) -> VersionBrief {
        VersionBrief {
            id: self.id.clone(),
            number: self.number.clone(),
            name: self.name.clone(),
            published: self.published.clone(),
            channel: self.channel.clone(),
        }
    }
}

#[derive(Debug, Clone)]
pub(super) struct ProjectInfo {
    pub(super) title: String,
    pub(super) slug: String,
    pub(super) icon_url: Option<String>,
    pub(super) project_type: String,
    pub(super) health: Health,
}

pub(super) struct Modrinth {
    pub(super) client: reqwest::Client,
}

impl Modrinth {
    pub(super) fn new() -> Result<Self, String> {
        Ok(Self { client: content::http()? })
    }

    pub(super) async fn current_versions(&self, hashes: &[String]) -> Result<HashMap<String, RemoteVersion>, String> {
        let mut out = HashMap::new();
        for chunk in hashes.chunks(400) {
            let body = json!({ "hashes": chunk, "algorithm": "sha1" });
            let map = content::api_post(&self.client, "/version_files", &body).await?;
            for (hash, v) in map.as_object().into_iter().flatten() {
                if let Some(version) = RemoteVersion::parse(v) {
                    out.insert(hash.to_lowercase(), version);
                }
            }
        }
        Ok(out)
    }

    pub(super) async fn latest_versions(&self, hashes: &[String], loaders: &[String], game_version: &str) -> Result<HashMap<String, RemoteVersion>, String> {
        let mut out = HashMap::new();
        for chunk in hashes.chunks(400) {
            let body = json!({ "hashes": chunk, "algorithm": "sha1", "loaders": loaders, "game_versions": [game_version] });
            let map = content::api_post(&self.client, "/version_files/update", &body).await?;
            for (hash, v) in map.as_object().into_iter().flatten() {
                if let Some(version) = RemoteVersion::parse(v) {
                    out.insert(hash.to_lowercase(), version);
                }
            }
        }
        Ok(out)
    }

    pub(super) async fn projects(&self, ids: &[String]) -> HashMap<String, ProjectInfo> {
        let mut out = HashMap::new();
        let now = chrono::Utc::now();
        for chunk in ids.chunks(80) {
            let list: Vec<&str> = chunk.iter().map(String::as_str).collect();
            let Ok(body) = content::api_get(&self.client, &format!("/projects?ids={}", content::json_list(&list))).await else {
                continue;
            };
            for p in body.as_array().into_iter().flatten() {
                let id = text(&p["id"]);
                if id.is_empty() {
                    continue;
                }
                let stale = timestamp(p["updated"].as_str().unwrap_or_default())
                    .is_some_and(|t| (now - t.with_timezone(&chrono::Utc)).num_days() > ABANDONED_AFTER_DAYS);
                let health = if p["status"].as_str() == Some("archived") {
                    Health::Archived
                } else if stale {
                    Health::Abandoned
                } else {
                    Health::Fine
                };
                out.insert(
                    id,
                    ProjectInfo {
                        title: text(&p["title"]),
                        slug: text(&p["slug"]),
                        icon_url: p["icon_url"].as_str().filter(|s| !s.is_empty()).map(str::to_string),
                        project_type: text(&p["project_type"]),
                        health,
                    },
                );
            }
        }
        out
    }

    pub(super) async fn project_versions(&self, project_id: &str, loaders: &[String], game_version: &str) -> Result<Vec<RemoteVersion>, String> {
        let loaders: Vec<&str> = loaders.iter().map(String::as_str).collect();
        let path = format!(
            "/project/{}/version?game_versions={}&loaders={}",
            content::urlencode(project_id),
            content::json_list(&[game_version]),
            content::json_list(&loaders)
        );
        let list = content::api_get(&self.client, &path).await?;
        Ok(list.as_array().into_iter().flatten().filter_map(RemoteVersion::parse).collect())
    }

    pub(super) async fn all_versions(&self, project_id: &str) -> Result<Vec<RemoteVersion>, String> {
        let path = format!("/project/{}/version", content::urlencode(project_id));
        let list = content::api_get(&self.client, &path).await?;
        Ok(list.as_array().into_iter().flatten().filter_map(RemoteVersion::parse).collect())
    }

    pub(super) async fn download(&self, file: &RemoteFile) -> Result<Arc<Vec<u8>>, String> {
        if let Some(hit) = DownloadCache::get(&file.sha1) {
            return Ok(hit);
        }
        let bytes = Arc::new(content::fetch_verified(&self.client, std::slice::from_ref(&file.url), &file.sha1).await?);
        DownloadCache::put(&file.sha1, bytes.clone());
        Ok(bytes)
    }
}
