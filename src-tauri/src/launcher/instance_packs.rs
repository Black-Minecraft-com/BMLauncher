use std::fs;
use std::sync::Mutex;
use std::time::{Duration, UNIX_EPOCH};

use serde::Serialize;
use tauri::{AppHandle, Emitter};

use crate::launcher::content;
use crate::launcher::game_options::OPTIONS_FILE;
use crate::launcher::instances::{self, browse_target_path};
use crate::launcher::packs;

pub const CHANGED_EVENT: &str = "instance-content-changed";
const TICK: Duration = Duration::from_millis(1500);
const WATCHED_DIRS: [&str; 3] = ["mods", "resourcepacks", "shaderpacks"];
const WATCHED_FILES: [&str; 4] = [OPTIONS_FILE, "config/iris.properties", "config/oculus.properties", "optionsshaders.txt"];

static WATCHED: Mutex<Option<String>> = Mutex::new(None);

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PackFile {
    pub file: String,
    pub name: String,
    pub is_dir: bool,
    pub enabled: bool,
    pub size: u64,
    pub modified: Option<i64>,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct Changed {
    row_id: String,
}

type Stamp = (String, u64, Option<i64>);

fn modified_secs(meta: &fs::Metadata) -> Option<i64> {
    meta.modified().ok().and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map(|d| d.as_secs() as i64)
}

pub fn folder_for(kind: &str) -> Result<&'static str, String> {
    match kind {
        "resourcepack" => Ok("resourcepacks"),
        "shader" => Ok("shaderpacks"),
        _ => Err("Неизвестный тип пака".into()),
    }
}

fn plain_name(name: &str) -> Result<&str, String> {
    if name.is_empty() || name.starts_with('.') || name.contains(['/', '\\', ':']) {
        return Err("Некорректное имя файла".into());
    }
    Ok(name)
}

fn display_name(file: &str) -> String {
    let is_zip = file.len() > 4 && file[file.len() - 4..].eq_ignore_ascii_case(".zip");
    if is_zip {
        file[..file.len() - 4].to_string()
    } else {
        file.to_string()
    }
}

pub fn list(row_id: &str, folder: &str) -> Result<Vec<PackFile>, String> {
    let dir = browse_target_path(row_id, Some(folder))?;
    if !dir.is_dir() {
        return Ok(Vec::new());
    }
    let root = browse_target_path(row_id, None)?;
    let active_packs = if folder == "resourcepacks" { packs::active(&root) } else { Vec::new() };
    let shader = if folder == "shaderpacks" { packs::active_shader(&root) } else { None };
    let mut out: Vec<PackFile> = fs::read_dir(&dir)
        .map_err(|e| e.to_string())?
        .filter_map(Result::ok)
        .filter_map(|e| {
            let meta = e.metadata().ok()?;
            let file = e.file_name().to_string_lossy().to_string();
            if file.starts_with('.') || !(meta.is_dir() || (meta.is_file() && file.to_ascii_lowercase().ends_with(".zip"))) {
                return None;
            }
            let enabled = match folder {
                "resourcepacks" => active_packs.contains(&file),
                _ => shader.as_deref() == Some(file.as_str()),
            };
            Some(PackFile {
                name: display_name(&file),
                file,
                is_dir: meta.is_dir(),
                enabled,
                size: if meta.is_file() { meta.len() } else { 0 },
                modified: modified_secs(&meta),
            })
        })
        .collect();
    out.sort_by_key(|p| p.name.to_lowercase());
    Ok(out)
}

pub fn set_resource_pack_enabled(row_id: &str, file: &str, enabled: bool) -> Result<(), String> {
    let file = plain_name(file)?;
    let root = browse_target_path(row_id, None)?;
    if enabled {
        let (vid, _) = instances::resolve_launch_target(row_id)?;
        packs::enable(&root, &content::target_for_version(&vid).game_version, file)?;
    } else {
        packs::disable(&root, file)?;
    }
    Ok(())
}

pub fn remove(row_id: &str, folder: &str, file: &str) -> Result<(), String> {
    let file = plain_name(file)?;
    let path = browse_target_path(row_id, Some(&format!("{folder}/{file}")))?;
    if path.exists() {
        content::to_trash(&path)?;
    }
    if folder == "resourcepacks" {
        let root = browse_target_path(row_id, None)?;
        packs::disable(&root, file)?;
    }
    Ok(())
}

pub fn watch(row_id: Option<String>) {
    if let Ok(mut watched) = WATCHED.lock() {
        *watched = row_id.map(|r| r.trim().to_string()).filter(|r| !r.is_empty());
    }
}

fn stamp(row_id: &str) -> Vec<Stamp> {
    let mut out: Vec<Stamp> = Vec::new();
    for dir in WATCHED_DIRS {
        let Ok(path) = browse_target_path(row_id, Some(dir)) else { continue };
        let Ok(entries) = fs::read_dir(&path) else { continue };
        for entry in entries.flatten() {
            if let Ok(meta) = entry.metadata() {
                out.push((format!("{dir}/{}", entry.file_name().to_string_lossy()), meta.len(), modified_secs(&meta)));
            }
        }
    }
    for file in WATCHED_FILES {
        let Ok(path) = browse_target_path(row_id, Some(file)) else { continue };
        if let Ok(meta) = fs::metadata(&path) {
            out.push((file.to_string(), meta.len(), modified_secs(&meta)));
        }
    }
    out.sort();
    out
}

pub fn start(app: AppHandle) {
    let _ = std::thread::Builder::new().name("instance-content-watch".into()).spawn(move || {
        let mut seen: Option<(String, Vec<Stamp>)> = None;
        loop {
            std::thread::sleep(TICK);
            let Some(row_id) = WATCHED.lock().ok().and_then(|w| w.clone()) else {
                seen = None;
                continue;
            };
            let now = stamp(&row_id);
            let changed = matches!(&seen, Some((prev_row, prev)) if *prev_row == row_id && *prev != now);
            if changed {
                let _ = app.emit(CHANGED_EVENT, Changed { row_id: row_id.clone() });
            }
            seen = Some((row_id, now));
        }
    });
}
