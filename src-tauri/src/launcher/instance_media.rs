use std::fs;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use serde::Serialize;

use crate::launcher::instances::browse_target_path;
use crate::launcher::jar_meta::JarMeta;
use crate::launcher::paths;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MediaFile {
    pub name: String,
    pub size: u64,
    pub modified: Option<i64>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WorldEntry {
    pub folder: String,
    pub has_icon: bool,
    pub modified: Option<i64>,
    pub copies: u32,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ModFile {
    pub file: String,
    pub name: String,
    pub enabled: bool,
    pub size: u64,
    pub modified: Option<i64>,
    #[serde(flatten)]
    pub meta: JarMeta,
}

fn modified_secs(meta: &fs::Metadata) -> Option<i64> {
    meta.modified()
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_secs() as i64)
}

fn ext_lower(name: &str) -> String {
    Path::new(name)
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase()
}

fn plain_name(name: &str) -> Result<&str, String> {
    let n = name.trim();
    if n.is_empty() || n.contains(['/', '\\', ':']) || n == "." || n == ".." {
        return Err("Некорректное имя файла".into());
    }
    Ok(n)
}

pub fn screenshots(row_id: &str) -> Result<Vec<MediaFile>, String> {
    let dir = browse_target_path(row_id, Some("screenshots"))?;
    if !dir.is_dir() {
        return Ok(Vec::new());
    }
    let mut out: Vec<MediaFile> = fs::read_dir(&dir)
        .map_err(|e| e.to_string())?
        .filter_map(Result::ok)
        .filter_map(|e| {
            let meta = e.metadata().ok()?;
            let name = e.file_name().to_string_lossy().to_string();
            (meta.is_file() && matches!(ext_lower(&name).as_str(), "png" | "jpg" | "jpeg")).then(|| MediaFile {
                name,
                size: meta.len(),
                modified: modified_secs(&meta),
            })
        })
        .collect();
    out.sort_by(|a, b| b.modified.cmp(&a.modified).then_with(|| b.name.cmp(&a.name)));
    Ok(out)
}

pub fn delete_screenshot(row_id: &str, name: &str) -> Result<(), String> {
    let name = plain_name(name)?;
    if !matches!(ext_lower(name).as_str(), "png" | "jpg" | "jpeg") {
        return Err("Это не скриншот".into());
    }
    let path = browse_target_path(row_id, Some(&format!("screenshots/{name}")))?;
    fs::remove_file(path).map_err(|e| e.to_string())
}

pub fn worlds(row_id: &str) -> Result<Vec<WorldEntry>, String> {
    let dir = browse_target_path(row_id, Some("saves"))?;
    if !dir.is_dir() {
        return Ok(Vec::new());
    }
    let copies = dir.parent().map(crate::launcher::world_backup::WorldBackup::new);
    let mut out: Vec<WorldEntry> = fs::read_dir(&dir)
        .map_err(|e| e.to_string())?
        .filter_map(Result::ok)
        .filter_map(|e| {
            let path = e.path();
            if !path.is_dir() || !path.join("level.dat").is_file() {
                return None;
            }
            let meta = fs::metadata(path.join("level.dat")).ok()?;
            let folder = e.file_name().to_string_lossy().to_string();
            Some(WorldEntry {
                copies: copies.as_ref().map(|c| c.copies(&folder).len() as u32).unwrap_or(0),
                has_icon: path.join("icon.png").is_file(),
                modified: modified_secs(&meta),
                folder,
            })
        })
        .collect();
    out.sort_by(|a, b| b.modified.cmp(&a.modified));
    Ok(out)
}

fn mod_display_name(file: &str) -> String {
    let base = file.strip_suffix(".disabled").unwrap_or(file);
    base.strip_suffix(".jar").unwrap_or(base).to_string()
}

pub fn mods(row_id: &str) -> Result<Vec<ModFile>, String> {
    let dir = browse_target_path(row_id, Some("mods"))?;
    if !dir.is_dir() {
        return Ok(Vec::new());
    }
    let mut out: Vec<ModFile> = fs::read_dir(&dir)
        .map_err(|e| e.to_string())?
        .filter_map(Result::ok)
        .filter_map(|e| {
            let meta = e.metadata().ok()?;
            let file = e.file_name().to_string_lossy().to_string();
            let lower = file.to_ascii_lowercase();
            let enabled = lower.ends_with(".jar");
            if !meta.is_file() || !(enabled || lower.ends_with(".jar.disabled")) {
                return None;
            }
            Some(ModFile {
                name: mod_display_name(&file),
                file,
                enabled,
                size: meta.len(),
                modified: modified_secs(&meta),
                meta: JarMeta::read(&e.path()).unwrap_or_default(),
            })
        })
        .collect();
    out.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    Ok(out)
}

pub fn set_mod_enabled(row_id: &str, file: &str, enabled: bool) -> Result<String, String> {
    let file = plain_name(file)?;
    let lower = file.to_ascii_lowercase();
    let next = if enabled {
        if !lower.ends_with(".jar.disabled") {
            return Ok(file.to_string());
        }
        file[..file.len() - ".disabled".len()].to_string()
    } else {
        if !lower.ends_with(".jar") {
            return Ok(file.to_string());
        }
        format!("{file}.disabled")
    };
    let from = browse_target_path(row_id, Some(&format!("mods/{file}")))?;
    let to = browse_target_path(row_id, Some(&format!("mods/{next}")))?;
    if to.exists() {
        return Err("Такой файл уже есть".into());
    }
    fs::rename(from, to).map_err(|e| e.to_string())?;
    Ok(next)
}

fn percent_decode(s: &str) -> Option<String> {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' {
            let hex = std::str::from_utf8(bytes.get(i + 1..i + 3)?).ok()?;
            out.push(u8::from_str_radix(hex, 16).ok()?);
            i += 3;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    String::from_utf8(out).ok()
}

pub fn custom_icon_path(row_id: &str) -> Result<PathBuf, String> {
    let rid = plain_name(row_id)?;
    Ok(paths::launcher_instances_dir()?.join("icons").join(format!("{rid}.png")))
}

pub fn set_custom_icon(row_id: &str, png: Option<Vec<u8>>) -> Result<(), String> {
    let path = custom_icon_path(row_id)?;
    match png {
        Some(bytes) => {
            if let Some(dir) = path.parent() {
                fs::create_dir_all(dir).map_err(|e| e.to_string())?;
            }
            let tmp = path.with_extension("tmp.png");
            fs::write(&tmp, bytes).map_err(|e| e.to_string())?;
            fs::rename(&tmp, &path).map_err(|e| e.to_string())
        }
        None => match fs::remove_file(&path) {
            Ok(()) => Ok(()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(e) => Err(e.to_string()),
        },
    }
}

fn read_capped(path: &Path) -> Option<Vec<u8>> {
    let meta = fs::metadata(path).ok()?;
    if !meta.is_file() || meta.len() > 32 * 1024 * 1024 {
        return None;
    }
    fs::read(path).ok()
}

pub fn serve_image(uri_path: &str) -> Option<(Vec<u8>, &'static str)> {
    let decoded = percent_decode(uri_path.trim_start_matches('/'))?;
    if let Some(icon) = decoded.strip_prefix("_icons/") {
        let path = custom_icon_path(icon.strip_suffix(".png")?).ok()?;
        return read_capped(&path).map(|bytes| (bytes, "image/png"));
    }
    if let Some(name) = decoded.strip_prefix("_backdrop/") {
        return super::backdrop::serve(name);
    }
    let (row, rel) = decoded.split_once('/')?;
    let mime = match ext_lower(rel).as_str() {
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        _ => return None,
    };
    let path = browse_target_path(row, Some(rel)).ok()?;
    read_capped(&path).map(|bytes| (bytes, mime))
}
