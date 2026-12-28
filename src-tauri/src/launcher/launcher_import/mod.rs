mod found;
mod importer;
mod pile;
mod planted;
mod profile;
mod sources;
mod world_age;

use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::sync::Mutex;

use serde::Serialize;

pub use found::FoundInstance;
pub use importer::{cancel, run, ImportReport};

use crate::launcher::game_options::same_dir;
use found::LauncherKind;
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

pub(crate) type Places = HashMap<String, String>;

pub(crate) fn lookup(ids: &[String]) -> Vec<FoundInstance> {
    let cache = FOUND.lock().unwrap_or_else(|e| e.into_inner());
    ids.iter().filter_map(|id| cache.iter().find(|c| &c.id == id).cloned()).collect()
}

fn imported_ids() -> HashSet<String> {
    crate::launcher::instances::copy_dirs()
        .into_iter()
        .filter_map(|dir| std::fs::read_to_string(dir.join(".blau").join(MARKER)).ok())
        .filter_map(|raw| serde_json::from_str::<serde_json::Value>(&raw).ok())
        .flat_map(|v| {
            let also: Vec<String> = v["also"].as_array().into_iter().flatten().filter_map(|a| a.as_str().map(str::to_string)).collect();
            v["sourceId"].as_str().map(str::to_string).into_iter().chain(also)
        })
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
    finish(without_twins(found))
}

fn without_twins(mut found: Vec<FoundInstance>) -> Vec<FoundInstance> {
    let rank = |kind: LauncherKind| match kind {
        LauncherKind::Tlauncher => 0,
        LauncherKind::Legacylauncher => 1,
        LauncherKind::Official => 2,
        _ => 3,
    };
    let taken: HashSet<(u8, std::path::PathBuf)> =
        found.iter().map(|f| (rank(f.launcher), f.game_dir.clone())).filter(|(r, _)| *r < 2).collect();
    found.retain(|f| {
        let own = rank(f.launcher);
        own == 3 || !taken.iter().any(|(r, dir)| *r < own && same_dir(dir, &f.game_dir))
    });
    found
}

pub fn scan_folder(dir: &Path) -> Result<ImportScan, String> {
    if !dir.is_dir() {
        return Err("Папка не найдена".into());
    }
    let piles = |s: &dyn LauncherSource| matches!(s.kind(), LauncherKind::Tlauncher | LauncherKind::Legacylauncher);
    let (sorting, plain): (Vec<_>, Vec<_>) = sources::all().into_iter().partition(|s| piles(s.as_ref()));
    let found = without_twins(sorting.iter().flat_map(|s| s.scan(dir)).collect());
    if !found.is_empty() {
        return Ok(finish(found));
    }
    for source in plain {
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
    let body = serde_json::json!({ "sourceId": item.id, "launcher": item.launcher, "path": item.path, "also": item.also });
    let _ = std::fs::write(dir.join(MARKER), body.to_string());
}
