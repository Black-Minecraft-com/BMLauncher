mod found;
mod importer;
mod profile;
mod sources;

use std::collections::HashSet;
use std::path::Path;
use std::sync::Mutex;

use serde::Serialize;

pub use found::FoundInstance;
pub use importer::{cancel, run, ImportReport};

use sources::{FolderSource, LauncherSource};

const MARKER: &str = "imported.json";

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportScan {
    pub instances: Vec<FoundInstance>,
}

static FOUND: Mutex<Vec<FoundInstance>> = Mutex::new(Vec::new());

fn remember(found: &[FoundInstance]) {
    let mut cache = FOUND.lock().unwrap_or_else(|e| e.into_inner());
    for item in found {
        cache.retain(|c| c.id != item.id);
        cache.push(item.clone());
    }
}

pub(crate) fn lookup(ids: &[String]) -> Vec<FoundInstance> {
    let cache = FOUND.lock().unwrap_or_else(|e| e.into_inner());
    ids.iter().filter_map(|id| cache.iter().find(|c| &c.id == id).cloned()).collect()
}

fn imported_ids() -> HashSet<String> {
    crate::launcher::instances::copy_dirs()
        .into_iter()
        .filter_map(|dir| std::fs::read_to_string(dir.join(".blau").join(MARKER)).ok())
        .filter_map(|raw| serde_json::from_str::<serde_json::Value>(&raw).ok())
        .filter_map(|v| v["sourceId"].as_str().map(str::to_string))
        .collect()
}

fn finish(mut found: Vec<FoundInstance>) -> ImportScan {
    let imported = imported_ids();
    let mut seen = HashSet::new();
    found.retain(|f| seen.insert(f.id.clone()));
    for f in &mut found {
        f.imported = imported.contains(&f.id);
    }
    remember(&found);
    ImportScan { instances: found }
}

pub fn scan_installed() -> ImportScan {
    let mut found = Vec::new();
    for source in sources::all() {
        let mut roots = source.default_roots();
        let mut seen = HashSet::new();
        roots.retain(|r| r.is_dir() && seen.insert(sources::dir_key(r)));
        for root in roots {
            found.extend(source.scan(&root));
        }
    }
    finish(found)
}

pub fn scan_folder(dir: &Path) -> Result<ImportScan, String> {
    if !dir.is_dir() {
        return Err("Папка не найдена".into());
    }
    for source in sources::all() {
        let found = source.scan(dir);
        if !found.is_empty() {
            return Ok(finish(found));
        }
    }
    let found = FolderSource.scan(dir);
    if found.is_empty() {
        return Err("В этой папке не нашёл сборок Minecraft".into());
    }
    Ok(finish(found))
}

pub fn write_marker(game_dir: &Path, item: &FoundInstance) {
    let dir = game_dir.join(".blau");
    let _ = std::fs::create_dir_all(&dir);
    let body = serde_json::json!({ "sourceId": item.id, "launcher": item.launcher, "path": item.path });
    let _ = std::fs::write(dir.join(MARKER), body.to_string());
}
