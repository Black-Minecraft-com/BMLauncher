use std::io::{Cursor, Read};
use std::path::Path;

use serde_json::json;
use tauri::AppHandle;

use crate::launcher::console_bus;
use crate::launcher::content;
use crate::launcher::curseforge;
use crate::launcher::modpack::{self, PackLink};

use super::recipe::known_source;

const MAX_ARCHIVE: u64 = 700 * 1024 * 1024;
const MAX_UNPACKED: u64 = 1024 * 1024 * 1024;
const FOREIGN_DIRS: [&str; 7] = ["mods", "saves", "backups", "logs", "crash-reports", "screenshots", ".blau"];
const PROGRAMS: [&str; 15] = ["jar", "exe", "dll", "bat", "cmd", "com", "ps1", "vbs", "msi", "scr", "lnk", "sh", "so", "dylib", "command"];
const PERSONAL: [&str; 3] = ["options.txt", "optionsof.txt", "optionsshaders.txt"];

pub type Settings = Vec<(String, Vec<u8>)>;

pub fn known_id(id: &str) -> bool {
    let digits = |s: &str| (1..=12).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_digit());
    match id.strip_prefix("cf:") {
        Some(rest) => rest.split_once(':').is_some_and(|(project, file)| digits(project) && digits(file)),
        None => (1..=64).contains(&id.len()) && id.bytes().all(|b| b.is_ascii_alphanumeric()),
    }
}

fn setting_path(entry: &str) -> Option<String> {
    let entry = entry.replace('\\', "/");
    let rel = entry.strip_prefix("overrides/").or_else(|| entry.strip_prefix("client-overrides/"))?;
    let parts: Vec<&str> = rel.split('/').filter(|p| !p.is_empty() && *p != ".").collect();
    let strange = |p: &&str| *p == ".." || p.ends_with(['.', ' ']) || p.chars().any(|c| c.is_control() || matches!(c, ':' | '*' | '?' | '"' | '<' | '>' | '|'));
    if parts.is_empty() || parts.iter().any(|p| strange(p)) {
        return None;
    }
    let first = parts[0].to_lowercase();
    let last = parts[parts.len() - 1].to_lowercase();
    let program = last.rsplit_once('.').is_some_and(|(_, ext)| PROGRAMS.contains(&ext));
    let foreign = FOREIGN_DIRS.contains(&first.as_str()) || (parts.len() == 1 && last.starts_with("servers.dat"));
    (!program && !foreign).then(|| parts.join("/"))
}

pub fn read(bytes: &[u8]) -> Result<Settings, String> {
    let mut archive = zip::ZipArchive::new(Cursor::new(bytes)).map_err(|_| "Файл сборки повреждён".to_string())?;
    let mut out = Settings::new();
    let mut left = MAX_UNPACKED;
    for i in 0..archive.len() {
        let entry = archive.by_index(i).map_err(|e| e.to_string())?;
        if entry.is_dir() {
            continue;
        }
        let name = entry.name().map_err(|e| e.to_string())?.to_string();
        let Some(rel) = setting_path(&name) else { continue };
        let mut body = Vec::new();
        entry.take(left + 1).read_to_end(&mut body).map_err(|e| e.to_string())?;
        left = left.checked_sub(body.len() as u64).ok_or("Настройки модпака слишком большие")?;
        out.retain(|(path, _)| !path.eq_ignore_ascii_case(&rel));
        out.push((rel, body));
    }
    Ok(out)
}

pub fn lay(settings: &Settings, game_dir: &Path) -> Result<(), String> {
    for (rel, body) in settings {
        let dest = game_dir.join(rel);
        if PERSONAL.contains(&rel.to_lowercase().as_str()) && dest.exists() {
            continue;
        }
        if let Some(parent) = dest.parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        std::fs::write(&dest, body).map_err(|e| format!("{rel}: {e}"))?;
    }
    Ok(())
}

async fn link(version_id: &str) -> Result<PackLink, String> {
    if curseforge::is_cf(version_id) {
        curseforge::pack_link(version_id).await
    } else {
        modpack::pack_link(version_id).await
    }
}

pub async fn fetch(app: &AppHandle, version_id: &str, title: &str) -> Result<Settings, String> {
    if !known_id(version_id) {
        return Err("Непонятный модпак".into());
    }
    let link = link(version_id).await?;
    if !known_source(&link.url) || link.sha1.len() != 40 {
        return Err("У модпака странная ссылка".into());
    }
    if link.size > MAX_ARCHIVE {
        return Err("Модпак слишком большой".into());
    }
    console_bus::download_begin(app, "modpack", console_bus::tr("progress.modpackDownloading", json!({ "title": title })), link.size);
    let bytes = content::fetch_verified(&content::http()?, &[link.url], &link.sha1).await;
    console_bus::download_end();
    let bytes = bytes?;
    tokio::task::spawn_blocking(move || read(&bytes)).await.map_err(|e| e.to_string())?
}
