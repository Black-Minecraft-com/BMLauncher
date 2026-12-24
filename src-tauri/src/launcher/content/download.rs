use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::launcher::{haul, whole_file};

use super::api::{CDN_ORIGIN, api_get, http, json_list, urlencode, with_mirrors};
use super::target::{InstanceTarget, compatible_loaders};

pub(super) async fn best_version(
    client: &reqwest::Client,
    project_id: &str,
    target: &InstanceTarget,
    project_type: &str,
) -> Result<Value, String> {
    find_version(client, project_id, target, project_type)
        .await?
        .ok_or_else(|| format!("Нет подходящей версии для Minecraft {}", target.game_version))
}

pub(super) async fn find_version(
    client: &reqwest::Client,
    project_id: &str,
    target: &InstanceTarget,
    project_type: &str,
) -> Result<Option<Value>, String> {
    let mut path = format!(
        "/project/{}/version?game_versions={}",
        urlencode(project_id),
        json_list(&[target.game_version.as_str()])
    );
    if project_type == "mod" {
        let loaders = compatible_loaders(target.loader.as_deref());
        if loaders.is_empty() {
            return Err("Моды не работают в обычной версии без загрузчика — выбери сборку с Fabric, Forge, NeoForge или Quilt.".into());
        }
        path.push_str(&format!("&loaders={}", json_list(&loaders)));
    } else if project_type == "datapack" {
        path.push_str(&format!("&loaders={}", json_list(&["datapack"])));
    }
    let versions = api_get(client, &path).await?;
    let list = versions.as_array().cloned().unwrap_or_default();
    Ok(list.iter().find(|v| v["version_type"].as_str() == Some("release")).or_else(|| list.first()).cloned())
}

pub(super) async fn download_file(client: &reqwest::Client, file: &Value, dest: &Path) -> Result<(), String> {
    let url = file["url"].as_str().ok_or("У файла нет ссылки")?;
    let expected = file["hashes"]["sha1"].as_str().unwrap_or_default();
    download_verified(client, &[url.to_string()], expected, dest).await
}

pub(crate) async fn fetch_verified(client: &reqwest::Client, urls: &[String], sha1: &str) -> Result<Vec<u8>, String> {
    haul::bytes(client, &with_mirrors(urls), &haul::Sum::sha1(sha1)).await
}

pub(crate) async fn download_verified(client: &reqwest::Client, urls: &[String], sha1: &str, dest: &Path) -> Result<(), String> {
    let bytes = fetch_verified(client, urls, sha1).await?;
    whole_file::save(dest, &bytes).await
}

pub(crate) fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

pub(crate) fn safe_file_name(name: &str) -> Result<&str, String> {
    if name.is_empty() || name.contains(['/', '\\']) || name.starts_with('.') {
        return Err("Странное имя файла у мода".into());
    }
    Ok(name)
}

pub async fn save_version_file(version_id: &str) -> Result<PathBuf, String> {
    let id = version_id.trim();
    if id.is_empty() || id.len() > 64 || !id.bytes().all(|b| b.is_ascii_alphanumeric()) {
        return Err("Не похоже на версию Modrinth".into());
    }
    let client = http()?;
    let version = api_get(&client, &format!("/version/{}", urlencode(id))).await?;
    let files = version["files"].as_array().cloned().unwrap_or_default();
    let file = files
        .iter()
        .find(|f| f["primary"].as_bool() == Some(true))
        .or_else(|| files.first())
        .ok_or("У этой версии нет файла")?;
    let url = file["url"].as_str().filter(|u| u.starts_with(CDN_ORIGIN)).ok_or("У файла странная ссылка")?;
    let name = safe_file_name(file["filename"].as_str().unwrap_or_default())?.to_string();
    let dir = dirs::download_dir()
        .or_else(dirs::desktop_dir)
        .or_else(dirs::home_dir)
        .ok_or("Не нашёл папку «Загрузки»")?;
    let dest = free_path(&dir, &name);
    let sha1 = file["hashes"]["sha1"].as_str().unwrap_or_default();
    download_verified(&client, &[url.to_string()], sha1, &dest).await?;
    Ok(dest)
}

pub(crate) fn free_path(dir: &Path, name: &str) -> PathBuf {
    let first = dir.join(name);
    if !first.exists() {
        return first;
    }
    let (stem, ext) = match name.rfind('.') {
        Some(i) if i > 0 => (&name[..i], &name[i..]),
        _ => (name, ""),
    };
    (2..1000)
        .map(|n| dir.join(format!("{stem} ({n}){ext}")))
        .find(|p| !p.exists())
        .unwrap_or(first)
}
