use std::io::{Cursor, Read};
use std::path::{Component, Path, PathBuf};

use futures_util::stream::{self, StreamExt};
use serde::Serialize;
use serde_json::Value;
use tauri::AppHandle;

use crate::launcher::console_bus::{self, ProgressVariant};
use crate::launcher::content;
use crate::launcher::home;
use crate::launcher::instances;
use crate::launcher::jobs;
use crate::launcher::pack_stage::PackStage;
use crate::launcher::vanilla_install;

const PARALLEL_DOWNLOADS: usize = crate::launcher::haul::gate::DOWNLOADS_MOST as usize;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ModpackInstalled {
    pub row_id: String,
    pub label: String,
    pub version_id: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PackVersion {
    pub id: String,
    pub name: String,
    pub version_number: String,
    pub version_type: String,
    pub game_versions: Vec<String>,
    pub loaders: Vec<String>,
    pub published: String,
}

pub struct PackLink {
    pub url: String,
    pub sha1: String,
    pub size: u64,
}

pub(super) struct PackFile {
    pub(super) path: String,
    pub(super) sha1: String,
    pub(super) urls: Vec<String>,
}

fn safe_relative(root: &Path, rel: &str) -> Option<PathBuf> {
    let rel = rel.replace('\\', "/");
    let p = Path::new(&rel);
    if p.is_absolute() {
        return None;
    }
    let mut out = root.to_path_buf();
    for c in p.components() {
        match c {
            Component::Normal(part) => out.push(part),
            Component::CurDir => {}
            _ => return None,
        }
    }
    (out != root).then_some(out)
}

pub(super) fn launch_version_id(deps: &Value) -> Result<String, String> {
    let mc = deps["minecraft"].as_str().ok_or("В сборке не указана версия Minecraft")?;
    let loader = if deps.get("neoforge").is_some() {
        Some("neoforge")
    } else if deps.get("forge").is_some() {
        Some("forge")
    } else if deps.get("quilt-loader").is_some() {
        Some("quilt")
    } else if deps.get("fabric-loader").is_some() {
        Some("fabric")
    } else {
        None
    };
    Ok(match loader {
        Some(l) => format!("{mc}-{l}"),
        None => mc.to_string(),
    })
}

pub(super) fn pack_files(index: &Value) -> Vec<PackFile> {
    index["files"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|f| f["env"]["client"].as_str() != Some("unsupported"))
        .filter_map(|f| {
            let urls: Vec<String> = f["downloads"]
                .as_array()?
                .iter()
                .filter_map(|u| u.as_str().map(str::to_string))
                .collect();
            Some(PackFile {
                path: f["path"].as_str()?.to_string(),
                sha1: f["hashes"]["sha1"].as_str().unwrap_or_default().to_string(),
                urls,
            })
        })
        .filter(|f| !f.urls.is_empty())
        .collect()
}

pub(super) fn extract_overrides(archive: &mut zip::ZipArchive<Cursor<Vec<u8>>>, game_dir: &Path) -> Result<u32, String> {
    let mut count = 0;
    for i in 0..archive.len() {
        let mut entry = archive.by_index(i).map_err(|e| e.to_string())?;
        if entry.is_dir() {
            continue;
        }
        let name = entry.name().map_err(|e| e.to_string())?.replace('\\', "/");
        let rel = name
            .strip_prefix("overrides/")
            .or_else(|| name.strip_prefix("client-overrides/"));
        let Some(rel) = rel else { continue };
        let Some(dest) = safe_relative(game_dir, rel) else { continue };
        if let Some(parent) = dest.parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let mut buf = Vec::with_capacity(entry.size() as usize);
        entry.read_to_end(&mut buf).map_err(|e| e.to_string())?;
        std::fs::write(&dest, buf).map_err(|e| e.to_string())?;
        count += 1;
    }
    Ok(count)
}

fn strings(v: &Value) -> Vec<String> {
    v.as_array()
        .into_iter()
        .flatten()
        .filter_map(|s| s.as_str().map(str::to_string))
        .collect()
}

pub async fn versions(project_id: &str) -> Result<Vec<PackVersion>, String> {
    let client = content::http()?;
    let list = content::api_get(&client, &format!("/project/{}/version", content::urlencode(project_id))).await?;
    Ok(list
        .as_array()
        .into_iter()
        .flatten()
        .map(|v| PackVersion {
            id: v["id"].as_str().unwrap_or_default().to_string(),
            name: v["name"].as_str().unwrap_or_default().to_string(),
            version_number: v["version_number"].as_str().unwrap_or_default().to_string(),
            version_type: v["version_type"].as_str().unwrap_or("release").to_string(),
            game_versions: strings(&v["game_versions"]),
            loaders: strings(&v["loaders"]),
            published: v["date_published"].as_str().unwrap_or_default().to_string(),
        })
        .filter(|v| !v.id.is_empty())
        .collect())
}

async fn project_icon(client: &reqwest::Client, project_id: &str) -> Option<String> {
    let project = content::api_get(client, &format!("/project/{}", content::urlencode(project_id))).await.ok()?;
    project["icon_url"].as_str().filter(|s| s.starts_with("https://")).map(str::to_string)
}

pub async fn backfill_icons() -> Result<u32, String> {
    let client = content::http()?;
    let mut filled = 0;
    for (row_id, dir) in instances::copies_missing_icon()? {
        let Ok(raw) = std::fs::read_to_string(dir.join(".blau").join("modpack.json")) else { continue };
        let Ok(marker) = serde_json::from_str::<Value>(&raw) else { continue };
        let Some(project_id) = marker["projectId"].as_str() else { continue };
        if let Some(icon) = project_icon(&client, project_id).await {
            instances::set_copy_icon(&row_id, &icon)?;
            filled += 1;
        }
    }
    Ok(filled)
}

pub fn installed_version(game_dir: &Path) -> Option<String> {
    let raw = std::fs::read(game_dir.join(".blau").join("modpack.json")).ok()?;
    let marker: Value = serde_json::from_slice(&raw).ok()?;
    marker["versionId"].as_str().filter(|v| !v.is_empty()).map(str::to_string)
}

pub async fn pack_link(version_id: &str) -> Result<PackLink, String> {
    let version = content::api_get(&content::http()?, &format!("/version/{}", content::urlencode(version_id))).await?;
    let files = version["files"].as_array().cloned().unwrap_or_default();
    let packs: Vec<&Value> = files.iter().filter(|f| f["filename"].as_str().is_some_and(|n| n.to_lowercase().ends_with(".mrpack"))).collect();
    let file = packs.iter().find(|f| f["primary"].as_bool() == Some(true)).or_else(|| packs.first()).ok_or("У сборки нет файла")?;
    Ok(PackLink {
        url: file["url"].as_str().ok_or("У сборки нет ссылки")?.to_string(),
        sha1: file["hashes"]["sha1"].as_str().unwrap_or_default().to_string(),
        size: file["size"].as_u64().unwrap_or(0),
    })
}

async fn pick_version(client: &reqwest::Client, project_id: &str, version_id: Option<&str>) -> Result<Value, String> {
    if let Some(vid) = version_id.filter(|v| !v.is_empty()) {
        let v = content::api_get(client, &format!("/version/{}", content::urlencode(vid))).await?;
        if v["project_id"].as_str() != Some(project_id) {
            return Err("Эта версия не от этой сборки".into());
        }
        return Ok(v);
    }
    let versions = content::api_get(client, &format!("/project/{}/version", content::urlencode(project_id))).await?;
    let list = versions.as_array().cloned().unwrap_or_default();
    list.iter()
        .find(|v| v["version_type"].as_str() == Some("release"))
        .or_else(|| list.first())
        .cloned()
        .ok_or_else(|| "У сборки нет версий для скачивания".to_string())
}

pub fn instance_label(custom: Option<&str>, title: &str, mc: &str) -> String {
    if let Some(name) = custom.map(str::trim).filter(|n| !n.is_empty()) {
        return name.to_string();
    }
    if mc.is_empty() {
        title.to_string()
    } else {
        format!("{title} ({mc})")
    }
}

pub async fn install(
    app: &AppHandle,
    project_id: &str,
    title: &str,
    version_id: Option<&str>,
    name: Option<&str>,
) -> Result<ModpackInstalled, String> {
    let client = content::http()?;
    console_bus::emit_progress_with_variant(app, "modpack", 0, 1, console_bus::tr("progress.modpackDownloading", serde_json::json!({ "title": title })), ProgressVariant::Indeterminate);

    let version = pick_version(&client, project_id, version_id).await?;
    let files = version["files"].as_array().cloned().unwrap_or_default();
    let file = files
        .iter()
        .find(|f| f["primary"].as_bool() == Some(true))
        .or_else(|| files.first())
        .ok_or("У сборки нет файла")?;
    let url = file["url"].as_str().ok_or("У сборки нет ссылки")?.to_string();
    let sha1 = file["hashes"]["sha1"].as_str().unwrap_or_default();
    let size = file["size"].as_u64().unwrap_or(0);
    let stage = PackStage::open(&format!("modrinth:{project_id}:{}:{}", version["id"].as_str().unwrap_or_default(), name.unwrap_or(title))).await?;
    if !PackStage::has(stage.zip(), sha1).await {
        console_bus::download_begin(app, "modpack", console_bus::tr("progress.modpackDownloading", serde_json::json!({ "title": title })), size);
        let fetched = content::download_verified(&client, &[url], sha1, stage.zip()).await;
        console_bus::download_end();
        fetched?;
    }
    let bytes = std::fs::read(stage.zip()).map_err(|e| e.to_string())?;
    install_bytes(app, &client, bytes, title, name, Some((project_id, &version)), stage).await
}

pub async fn install_local(app: &AppHandle, path: &Path, name: Option<&str>) -> Result<ModpackInstalled, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("Не открылся файл сборки: {e}"))?;
    let title = path
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| "Сборка".to_string());
    let is_modrinth = zip::ZipArchive::new(Cursor::new(bytes.as_slice()))
        .map(|mut a| a.by_name("modrinth.index.json").is_ok())
        .unwrap_or(false);
    if !is_modrinth {
        return crate::launcher::curseforge::install_local(app, bytes, &title, name).await;
    }
    let client = content::http()?;
    let stage = PackStage::of_file(&bytes, name.unwrap_or(&title)).await?;
    install_bytes(app, &client, bytes, &title, name, None, stage).await
}

pub async fn install_index(app: &AppHandle, index: &Value, name: &str, settings: Vec<(String, Vec<u8>)>) -> Result<ModpackInstalled, String> {
    use std::io::Write;
    let mut packed = zip::ZipWriter::new(Cursor::new(Vec::new()));
    packed.start_file("modrinth.index.json", zip::write::SimpleFileOptions::default()).map_err(|e| e.to_string())?;
    packed.write_all(index.to_string().as_bytes()).map_err(|e| e.to_string())?;
    let stored = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    for (path, body) in settings {
        packed.start_file(format!("overrides/{path}"), stored).map_err(|e| e.to_string())?;
        packed.write_all(&body).map_err(|e| e.to_string())?;
    }
    let bytes = packed.finish().map_err(|e| e.to_string())?.into_inner();
    let client = content::http()?;
    let stage = PackStage::of_file(&bytes, name).await?;
    install_bytes(app, &client, bytes, name, Some(name), None, stage).await
}

async fn install_bytes(
    app: &AppHandle,
    client: &reqwest::Client,
    bytes: Vec<u8>,
    title: &str,
    name: Option<&str>,
    site: Option<(&str, &Value)>,
    stage: PackStage,
) -> Result<ModpackInstalled, String> {
    let mut archive = zip::ZipArchive::new(Cursor::new(bytes)).map_err(|_| "Файл сборки повреждён".to_string())?;
    let index: Value = {
        let mut entry = archive
            .by_name("modrinth.index.json")
            .map_err(|_| "Это не сборка Modrinth (нет modrinth.index.json)".to_string())?;
        let mut raw = String::new();
        entry.read_to_string(&mut raw).map_err(|e| e.to_string())?;
        serde_json::from_str(&raw).map_err(|e| format!("Не читается описание сборки: {e}"))?
    };

    let vid = launch_version_id(&index["dependencies"])?;
    let pack_name = index["name"].as_str().filter(|s| !s.trim().is_empty()).unwrap_or(title).to_string();
    let mc = index["dependencies"]["minecraft"].as_str().unwrap_or_default();
    let label = instance_label(name, title, mc);

    console_bus::emit_progress_with_variant(app, "modpack", 0, 1, console_bus::tr("progress.installingMinecraft", serde_json::json!({ "version": vid })), ProgressVariant::Indeterminate);
    let home = home::load_home()?;
    vanilla_install::ensure_vanilla_client(app, &vid, &home).await?;

    let icon_url = match site {
        Some((project_id, _)) => project_icon(client, project_id).await,
        None => None,
    };
    fill_instance(app, client, &index, &mut archive, stage.dir(), &pack_name).await?;
    let (row_id, game_dir) = stage.settle(&vid, &label, icon_url)?;
    let _row = jobs::hold(jobs::row_key(&row_id)).await?;

    crate::launcher::game_options::ControlsSeed::apply(&game_dir, false, &vid);
    if let Some((project_id, version)) = site {
        let marker = serde_json::json!({
            "projectId": project_id,
            "versionId": version["id"].as_str().unwrap_or_default(),
            "name": pack_name,
        });
        let marker_dir = game_dir.join(".blau");
        let _ = std::fs::create_dir_all(&marker_dir);
        let _ = std::fs::write(marker_dir.join("modpack.json"), marker.to_string());
    }

    console_bus::emit_progress_with_variant(
        app,
        "modpack",
        1,
        1,
        console_bus::tr("progress.modpackDone", serde_json::json!({ "name": label })),
        ProgressVariant::Success,
    );
    if let Some(job) = jobs::current() {
        job.belongs_to(&row_id, &label);
    }
    Ok(ModpackInstalled { row_id, label, version_id: vid })
}

async fn fill_instance(
    app: &AppHandle,
    client: &reqwest::Client,
    index: &Value,
    archive: &mut zip::ZipArchive<Cursor<Vec<u8>>>,
    game_dir: &Path,
    pack_name: &str,
) -> Result<(), String> {
    let files = pack_files(index);
    let total = files.len() as u32;
    let mut targets = Vec::with_capacity(files.len());
    for f in files {
        let dest = safe_relative(game_dir, &f.path).ok_or_else(|| format!("Странный путь в сборке: {}", f.path))?;
        targets.push((f, dest));
    }

    let mut done = 0u32;
    let mut results = stream::iter(targets.into_iter().map(|(f, dest)| async move {
        if PackStage::has(&dest, &f.sha1).await {
            return Ok(());
        }
        content::download_verified(client, &f.urls, &f.sha1, &dest)
            .await
            .map_err(|e| format!("{}: {e}", f.path))
    }))
    .buffer_unordered(PARALLEL_DOWNLOADS);

    while let Some(r) = results.next().await {
        r?;
        done += 1;
        console_bus::emit_progress(app, "modpack", done, total.max(1), console_bus::tr("progress.modpackFiles", serde_json::json!({ "name": pack_name, "done": done, "total": total })));
    }

    jobs::seal()?;
    extract_overrides(archive, game_dir)?;
    Ok(())
}
