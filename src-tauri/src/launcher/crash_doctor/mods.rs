use std::collections::HashMap;
use std::path::{Path, PathBuf};

use serde_json::Value;

pub(super) const LOADER_IDS: &[&str] = &["fabricloader", "quilt_loader", "forge", "neoforge", "fml", "javafml"];

pub(super) fn listing(game_dir: &Path) -> Vec<String> {
    let mut all: Vec<String> = std::fs::read_dir(mods_dir(game_dir))
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| Some(format!("{}:{}", e.file_name().to_string_lossy(), e.metadata().ok()?.len())))
        .collect();
    all.sort();
    all
}

pub(super) fn mods_dir(game_dir: &Path) -> PathBuf {
    game_dir.join("mods")
}

pub(crate) fn jar_mod_ids(p: &Path) -> Vec<(String, Option<String>)> {
    crate::launcher::mod_dupes::jar_mods(p).into_iter().map(|m| (m.id, m.name)).collect()
}

pub(super) fn manifest_projects(game_dir: &Path) -> HashMap<String, String> {
    let raw = std::fs::read_to_string(game_dir.join(".blau").join("content.json")).unwrap_or_default();
    let v: Value = serde_json::from_str(&raw).unwrap_or(Value::Null);
    let mut out = HashMap::new();
    if let Some(map) = v["projects"].as_object() {
        for (pid, e) in map {
            let folder = e["folder"].as_str().unwrap_or("mods");
            if folder != "mods" {
                continue;
            }
            if let Some(file) = e["fileName"].as_str() {
                out.insert(file.to_string(), pid.clone());
            }
        }
    }
    out
}
