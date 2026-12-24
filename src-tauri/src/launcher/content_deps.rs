use std::collections::HashMap;
use std::path::{Path, PathBuf};

use serde::Serialize;

use crate::launcher::content::{self, ContentManifest, InstalledEntry};
use crate::launcher::instances;

const MODS: &str = "mods";
const DISABLED: &str = ".disabled";
const BATCH: usize = 80;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ModLink {
    pub project_id: String,
    pub file: String,
    pub dependency: bool,
    pub requires: Vec<String>,
}

impl InstalledEntry {
    fn enabled_path(&self, game_dir: &Path) -> PathBuf {
        game_dir.join(&self.folder).join(&self.file_name)
    }

    fn disabled_path(&self, game_dir: &Path) -> PathBuf {
        game_dir.join(&self.folder).join(format!("{}{DISABLED}", self.file_name))
    }

    pub(crate) fn both_paths(&self, game_dir: &Path) -> [PathBuf; 2] {
        [self.enabled_path(game_dir), self.disabled_path(game_dir)]
    }

    pub(crate) fn file_on_disk(&self, game_dir: &Path) -> Option<PathBuf> {
        self.both_paths(game_dir).into_iter().find(|p| p.is_file())
    }

    fn holds_mod_file(&self, file: &str) -> bool {
        self.folder == MODS && (file == self.file_name || file.strip_suffix(DISABLED) == Some(self.file_name.as_str()))
    }
}

struct DependencyRestorer<'a> {
    game_dir: &'a Path,
}

impl DependencyRestorer<'_> {
    fn pending(manifest: &ContentManifest) -> Vec<String> {
        let mut ids: Vec<String> = manifest
            .projects
            .values()
            .filter(|e| e.folder == MODS && e.requires.is_none() && !e.version_id.is_empty())
            .map(|e| e.version_id.clone())
            .collect();
        ids.sort();
        ids.dedup();
        ids
    }

    async fn fetch(ids: &[String]) -> HashMap<String, Vec<String>> {
        let mut found: HashMap<String, Vec<String>> = HashMap::new();
        let Ok(client) = content::http() else {
            return found;
        };
        for chunk in ids.chunks(BATCH) {
            let Ok(list) = serde_json::to_string(chunk) else {
                break;
            };
            let Ok(body) = content::api_get(&client, &format!("/versions?ids={}", content::urlencode(&list))).await else {
                break;
            };
            for id in chunk {
                found.insert(id.clone(), Vec::new());
            }
            for v in body.as_array().into_iter().flatten() {
                if let Some(id) = v["id"].as_str() {
                    found.insert(id.to_string(), content::required_projects(v));
                }
            }
        }
        found
    }

    async fn restore(&self, manifest: ContentManifest) -> ContentManifest {
        let ids = Self::pending(&manifest);
        if ids.is_empty() {
            return manifest;
        }
        let found = Self::fetch(&ids).await;
        if found.is_empty() {
            return manifest;
        }
        let mut fresh = content::load_manifest(self.game_dir);
        for entry in fresh.projects.values_mut() {
            if entry.requires.is_none() {
                if let Some(requires) = found.get(&entry.version_id) {
                    entry.requires = Some(requires.clone());
                }
            }
        }
        match content::save_manifest(self.game_dir, &fresh) {
            Ok(()) => fresh,
            Err(_) => manifest,
        }
    }
}

pub async fn links(row_id: &str) -> Result<Vec<ModLink>, String> {
    let (_, game_dir) = instances::resolve_launch_target(row_id)?;
    let manifest = DependencyRestorer { game_dir: &game_dir }
        .restore(content::load_manifest(&game_dir))
        .await;
    Ok(manifest
        .projects
        .iter()
        .filter(|(_, e)| e.folder == MODS)
        .filter_map(|(project_id, e)| {
            let file = e.file_on_disk(&game_dir)?.file_name()?.to_str()?.to_string();
            let mut requires: Vec<String> = e.requires.iter().flatten().filter_map(|id| manifest.resolve(id)).collect();
            requires.sort();
            requires.dedup();
            Some(ModLink {
                project_id: project_id.clone(),
                file,
                dependency: e.dependency,
                requires,
            })
        })
        .collect())
}

fn mod_file_name(file: &str) -> Result<&str, String> {
    let name = file.trim();
    let lower = name.to_ascii_lowercase();
    if name.is_empty() || name.starts_with('.') || name.contains(['/', '\\', ':']) || !(lower.ends_with(".jar") || lower.ends_with(".jar.disabled")) {
        return Err("Некорректное имя файла".into());
    }
    Ok(name)
}

pub fn remove_mods(row_id: &str, files: &[String]) -> Result<(), String> {
    let (_, game_dir) = instances::resolve_launch_target(row_id)?;
    let mut manifest = content::load_manifest(&game_dir);
    let mut failure: Option<String> = None;
    for file in files {
        let name = match mod_file_name(file) {
            Ok(n) => n,
            Err(e) => {
                failure.get_or_insert(e);
                continue;
            }
        };
        let path = game_dir.join(MODS).join(name);
        if path.is_file() {
            if let Err(e) = content::to_trash(&path) {
                failure.get_or_insert(e);
                continue;
            }
        }
        manifest.projects.retain(|_, e| !e.holds_mod_file(name));
        let base = name.strip_suffix(DISABLED).unwrap_or(name);
        manifest.aliases.retain(|_, file| !file.eq_ignore_ascii_case(base));
    }
    content::save_manifest(&game_dir, &manifest)?;
    failure.map_or(Ok(()), Err)
}
