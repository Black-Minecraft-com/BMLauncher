use std::collections::{BTreeSet, HashMap};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::launcher::instances;

use super::target::{InstanceTarget, target_for_version};

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct InstalledEntry {
    pub(crate) version_id: String,
    pub(crate) file_name: String,
    pub(crate) folder: String,
    #[serde(default)]
    pub(crate) dependency: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) requires: Option<Vec<String>>,
    #[serde(default)]
    pub(crate) game_version: Option<String>,
    #[serde(default)]
    pub(crate) loader: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InstalledProject {
    pub project_id: String,
    pub version_id: String,
    pub matches_instance: bool,
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub(crate) struct ContentManifest {
    #[serde(default)]
    pub(crate) projects: HashMap<String, InstalledEntry>,
    #[serde(default, skip_serializing_if = "HashMap::is_empty")]
    pub(crate) aliases: HashMap<String, String>,
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub(crate) boosted: BTreeSet<String>,
}

impl ContentManifest {
    pub(crate) fn put(&mut self, key: String, entry: InstalledEntry) {
        self.forget_file(&entry.folder, &entry.file_name, Some(&key));
        self.aliases.remove(&key);
        self.boosted.remove(&key);
        self.projects.insert(key, entry);
    }

    pub(crate) fn dependency_file(&self, key: &str, game_dir: &Path) -> Option<PathBuf> {
        if let Some(path) = self.projects.get(key).and_then(|e| e.file_on_disk(game_dir)) {
            return Some(path);
        }
        let file = self.aliases.get(key)?;
        let mods = game_dir.join("mods");
        [mods.join(file), mods.join(format!("{file}.disabled"))].into_iter().find(|p| p.is_file())
    }

    pub(crate) fn resolve(&self, key: &str) -> Option<String> {
        if self.projects.contains_key(key) {
            return Some(key.to_string());
        }
        let file = self.aliases.get(key)?;
        self.projects
            .iter()
            .find(|(_, e)| e.folder == "mods" && e.file_name.eq_ignore_ascii_case(file))
            .map(|(k, _)| k.clone())
    }

    pub(super) fn forget_file(&mut self, folder: &str, file_name: &str, keep: Option<&str>) {
        self.projects
            .retain(|k, e| keep == Some(k.as_str()) || e.folder != folder || !e.file_name.eq_ignore_ascii_case(file_name));
    }
}

pub(super) fn manifest_path(game_dir: &Path) -> PathBuf {
    game_dir.join(".blau").join("content.json")
}

pub(crate) fn load_manifest(game_dir: &Path) -> ContentManifest {
    std::fs::read_to_string(manifest_path(game_dir))
        .ok()
        .and_then(|raw| serde_json::from_str(&raw).ok())
        .unwrap_or_default()
}

pub(crate) fn save_manifest(game_dir: &Path, manifest: &ContentManifest) -> Result<(), String> {
    let p = manifest_path(game_dir);
    if let Some(parent) = p.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let body = serde_json::to_vec_pretty(manifest).map_err(|e| e.to_string())?;
    std::fs::write(p, body).map_err(|e| e.to_string())
}

pub fn installed_projects(row_id: &str) -> Result<Vec<String>, String> {
    let (_, game_dir) = instances::resolve_launch_target(row_id)?;
    let manifest = load_manifest(&game_dir);
    Ok(manifest
        .projects
        .into_iter()
        .filter(|(_, e)| e.file_on_disk(&game_dir).is_some())
        .map(|(id, _)| id)
        .collect())
}

pub fn installed_details(row_id: &str) -> Result<Vec<InstalledProject>, String> {
    let (vid, game_dir) = instances::resolve_launch_target(row_id)?;
    let target = target_for_version(&vid);
    Ok(load_manifest(&game_dir)
        .projects
        .into_iter()
        .filter(|(_, e)| e.file_on_disk(&game_dir).is_some())
        .map(|(project_id, e)| InstalledProject {
            project_id,
            matches_instance: e.matches(&target),
            version_id: e.version_id,
        })
        .collect())
}

impl InstalledEntry {
    fn matches(&self, target: &InstanceTarget) -> bool {
        let game_ok = self.game_version.as_deref().is_none_or(|g| g == target.game_version);
        let loader_ok = self.folder != "mods" || self.loader.is_none() || self.loader == target.loader;
        game_ok && loader_ok
    }
}

pub(crate) fn record_updated_file(game_dir: &Path, folder: &str, old_file: &str, new_file: &str, version_id: &str) -> Result<(), String> {
    let mut manifest = load_manifest(game_dir);
    let mut changed = false;
    for entry in manifest.projects.values_mut() {
        if entry.folder == folder && entry.file_name == old_file {
            entry.file_name = new_file.to_string();
            entry.version_id = version_id.to_string();
            changed = true;
        }
    }
    if changed {
        save_manifest(game_dir, &manifest)?;
    }
    Ok(())
}
