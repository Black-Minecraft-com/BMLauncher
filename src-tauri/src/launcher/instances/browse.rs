use std::fs;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use serde::Serialize;

use crate::launcher::home;
use crate::launcher::paths;

use super::copies::copy_dest;
use super::manifest::load_manifest;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InstanceBrowseEntry {
    pub name: String,
    pub is_dir: bool,
    pub size: u64,
    pub modified: Option<i64>,
}

pub fn resolve_launch_target(row_id: &str) -> Result<(String, PathBuf), String> {
    let game_home = resolve_game_home_for_row(row_id)?;
    let h = home::load_home()?;
    let mc = h.minecraft_directory.as_deref();
    let man = load_manifest()?;
    if let Some(c) = man.copies.iter().find(|c| c.id == row_id) {
        return Ok((c.source_version_id.clone(), game_home));
    }
    if paths::is_version_installed(row_id, mc)? {
        return Ok((row_id.to_string(), game_home));
    }
    Err("Сборка не найдена".into())
}

fn resolve_game_home_for_row(row_id: &str) -> Result<PathBuf, String> {
    if row_id.is_empty() {
        return Err("Пустой id".into());
    }
    let h = home::load_home()?;
    let mc = h.minecraft_directory.as_deref();
    let man = load_manifest()?;
    if paths::is_version_installed(row_id, mc)? {
        return paths::version_home_path(row_id, mc);
    }
    if man.copies.iter().any(|c| c.id == row_id) {
        let p = copy_dest(mc, row_id)?;
        fs::create_dir_all(&p).map_err(|e| e.to_string())?;
        return Ok(p);
    }
    Err("Сборка не найдена".into())
}

fn browsable_join_under_root(root: &Path, rel: &str) -> Result<PathBuf, String> {
    let rel = rel.trim().trim_start_matches(['/', '\\']);
    if rel.is_empty() {
        return Ok(root.to_path_buf());
    }
    let mut out = root.to_path_buf();
    for seg in rel.split(['/', '\\']) {
        if seg.is_empty() || seg == "." {
            continue;
        }
        if seg == ".." {
            return Err("Некорректный путь".into());
        }
        if seg.contains(':') {
            return Err("Некорректный путь".into());
        }
        out.push(seg);
    }
    if !out.starts_with(root) {
        return Err("Путь выходит за пределы сборки".into());
    }
    Ok(out)
}

pub(crate) fn browse_target_path(row_id: &str, relative_path: Option<&str>) -> Result<PathBuf, String> {
    let root = resolve_game_home_for_row(row_id)?;
    browsable_join_under_root(&root, relative_path.unwrap_or(""))
}

pub fn browse_list_dir(
    row_id: String,
    relative_path: Option<String>,
) -> Result<Vec<InstanceBrowseEntry>, String> {
    let rid = row_id.trim();
    let dir = browse_target_path(rid, relative_path.as_deref())?;
    if !dir.is_dir() {
        return Err("Не является папкой".into());
    }
    let mut entries: Vec<InstanceBrowseEntry> = Vec::new();
    for e in fs::read_dir(&dir).map_err(|e| e.to_string())? {
        let e = e.map_err(|err| err.to_string())?;
        let meta = e.metadata().map_err(|err| err.to_string())?;
        let name = e.file_name().to_string_lossy().to_string();
        let modified = meta.modified().ok().and_then(|t| {
            t.duration_since(UNIX_EPOCH)
                .ok()
                .map(|d| d.as_secs() as i64)
        });
        entries.push(InstanceBrowseEntry {
            name,
            is_dir: meta.is_dir(),
            size: if meta.is_file() { meta.len() } else { 0 },
            modified,
        });
    }
    entries.sort_by(|a, b| match (a.is_dir, b.is_dir) {
        (true, false) => std::cmp::Ordering::Less,
        (false, true) => std::cmp::Ordering::Greater,
        _ => a
            .name
            .to_lowercase()
            .cmp(&b.name.to_lowercase())
            .then_with(|| a.name.cmp(&b.name)),
    });
    Ok(entries)
}

pub fn browse_open_entry(row_id: String, relative_path: String) -> Result<(), String> {
    let path = browse_target_path(row_id.trim(), Some(relative_path.as_str()))?;
    if !path.exists() {
        return Err("Файл не найден".into());
    }
    crate::launcher::shell_open::open_or_select(path.as_path())
}

fn gone_file(path: &Path) -> bool {
    let kind = path.extension().and_then(|e| e.to_str()).unwrap_or_default();
    !path.exists() && ["jar", "zip", "disabled"].iter().any(|k| kind.eq_ignore_ascii_case(k))
}

pub fn browse_reveal_in_explorer(
    row_id: String,
    relative_path: Option<String>,
) -> Result<(), String> {
    let rid = row_id.trim();
    let path = browse_target_path(rid, relative_path.as_deref())?;
    if path.is_file() {
        return crate::launcher::shell_open::reveal_file(&path.components().collect::<PathBuf>());
    }
    let reveal = match path.parent() {
        Some(folder) if gone_file(&path) => folder.to_path_buf(),
        _ => path,
    };
    fs::create_dir_all(&reveal).map_err(|e| e.to_string())?;
    crate::launcher::shell_open::reveal_path(reveal.as_path())
}
