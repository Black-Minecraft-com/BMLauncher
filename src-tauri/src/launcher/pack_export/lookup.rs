use std::collections::HashMap;

use serde_json::{json, Value};

use crate::launcher::content;

const HASH_CHUNK: usize = 300;
const PROJECT_CHUNK: usize = 100;

#[derive(Debug, Clone)]
pub struct RemoteFile {
    pub project_id: String,
    pub url: String,
}

#[derive(Debug, Clone)]
pub struct Sides {
    pub client: String,
    pub server: String,
}

impl Sides {
    fn normalize(side: &str) -> &'static str {
        match side {
            "unsupported" => "unsupported",
            "optional" => "optional",
            _ => "required",
        }
    }

    pub fn client_env(&self) -> &'static str {
        Self::normalize(&self.client)
    }

    pub fn server_env(&self) -> &'static str {
        Self::normalize(&self.server)
    }
}

#[derive(Debug, Default)]
pub struct Catalog {
    files: HashMap<String, RemoteFile>,
    sides: HashMap<String, Sides>,
    pub online: bool,
}

impl Catalog {
    pub fn offline() -> Self {
        Self::default()
    }

    #[cfg(test)]
    pub fn with(files: Vec<(String, RemoteFile)>, sides: Vec<(String, Sides)>) -> Self {
        Self { files: files.into_iter().collect(), sides: sides.into_iter().collect(), online: true }
    }

    pub async fn fetch(sha1s: &[String]) -> Self {
        if sha1s.is_empty() {
            return Self { online: true, ..Self::default() };
        }
        let Ok(client) = content::http() else { return Self::offline() };
        let mut catalog = Self { online: true, ..Self::default() };
        for chunk in sha1s.chunks(HASH_CHUNK) {
            match content::api_post(&client, "/version_files", &json!({ "hashes": chunk, "algorithm": "sha1" })).await {
                Ok(found) => catalog.absorb_versions(&found),
                Err(_) => catalog.online = false,
            }
        }
        let mut ids: Vec<String> = catalog.files.values().map(|f| f.project_id.clone()).collect();
        ids.sort();
        ids.dedup();
        for chunk in ids.chunks(PROJECT_CHUNK) {
            let list = serde_json::to_string(chunk).unwrap_or_else(|_| "[]".into());
            match content::api_get(&client, &format!("/projects?ids={}", content::urlencode(&list))).await {
                Ok(projects) => catalog.absorb_projects(&projects),
                Err(_) => catalog.online = false,
            }
        }
        catalog
    }

    fn absorb_versions(&mut self, found: &Value) {
        let Some(map) = found.as_object() else { return };
        for (hash, version) in map {
            let Some(project_id) = version["project_id"].as_str() else { continue };
            let hash = hash.to_lowercase();
            let file = version["files"].as_array().into_iter().flatten().find(|f| {
                f["hashes"]["sha1"].as_str().map(str::to_lowercase).as_deref() == Some(hash.as_str())
            });
            let Some(url) = file.and_then(|f| f["url"].as_str()).filter(|u| u.starts_with("https://")) else { continue };
            self.files.insert(hash, RemoteFile { project_id: project_id.to_string(), url: url.to_string() });
        }
    }

    fn absorb_projects(&mut self, projects: &Value) {
        for p in projects.as_array().into_iter().flatten() {
            let Some(id) = p["id"].as_str() else { continue };
            self.sides.insert(
                id.to_string(),
                Sides {
                    client: p["client_side"].as_str().unwrap_or("unknown").to_string(),
                    server: p["server_side"].as_str().unwrap_or("unknown").to_string(),
                },
            );
        }
    }

    pub fn file(&self, sha1: &str) -> Option<&RemoteFile> {
        self.files.get(&sha1.to_lowercase())
    }

    pub fn sides(&self, project_id: &str) -> Option<&Sides> {
        self.sides.get(project_id)
    }
}
