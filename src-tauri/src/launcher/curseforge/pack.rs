use std::collections::HashMap;
use std::io::{Cursor, Read};
use std::path::{Path, PathBuf};

use futures_util::stream::{self, StreamExt};
use serde_json::{Value, json};
use tauri::AppHandle;

use crate::launcher::console_bus::{self, ProgressVariant};
use crate::launcher::content;
use crate::launcher::home;
use crate::launcher::jobs;
use crate::launcher::modpack::{ModpackInstalled, PackLink};
use crate::launcher::pack_stage::PackStage;
use crate::launcher::vanilla_install;

use super::api::{http, opt_url, post};
use super::download::{ManualFile, fetch_manual, get_file, manual_page};
use super::files::{all_files, file_info, file_sha1, pick_release};
use super::ids::{class_folder, project_key, project_num, version_key, version_nums};
use super::project::mod_info;

const PARALLEL_DOWNLOADS: usize = crate::launcher::haul::gate::DOWNLOADS_MOST as usize;

pub(super) fn pack_version_id(manifest: &Value) -> Result<String, String> {
    let mc = manifest["minecraft"]["version"].as_str().filter(|v| !v.is_empty()).ok_or("В сборке не указана версия Minecraft")?;
    let loaders = manifest["minecraft"]["modLoaders"].as_array().cloned().unwrap_or_default();
    let primary = loaders.iter().find(|l| l["primary"].as_bool() == Some(true)).or_else(|| loaders.first());
    let loader = primary.and_then(|l| l["id"].as_str()).and_then(|id| {
        let lower = id.to_ascii_lowercase();
        ["neoforge", "forge", "fabric", "quilt"].into_iter().find(|name| lower.starts_with(&format!("{name}-")))
    });
    Ok(match loader {
        Some(l) => format!("{mc}-{l}"),
        None => mc.to_string(),
    })
}

pub async fn pack_link(version_id: &str) -> Result<PackLink, String> {
    let (mod_id, file_id) = version_nums(version_id)?;
    let file = file_info(&http()?, mod_id, file_id).await?;
    if !file["fileName"].as_str().is_some_and(|n| n.to_lowercase().ends_with(".zip")) {
        return Err("Это не модпак".into());
    }
    Ok(PackLink {
        url: opt_url(&file["downloadUrl"]).ok_or("Автор модпака не разрешил скачивать его лаунчерам")?,
        sha1: file_sha1(&file),
        size: file["fileLength"].as_u64().unwrap_or(0),
    })
}

pub async fn install_modpack(app: &AppHandle, project_id: &str, title: &str, version_id: Option<&str>, name: Option<&str>) -> Result<ModpackInstalled, String> {
    let client = http()?;
    let mod_id = project_num(project_id)?;
    console_bus::emit_progress_with_variant(app, "modpack", 0, 1, console_bus::tr("progress.modpackDownloading", json!({ "title": title })), ProgressVariant::Indeterminate);
    let pack = mod_info(&client, mod_id).await?;
    let file = match version_id.filter(|v| !v.is_empty()) {
        Some(v) => {
            let (vm, vf) = version_nums(v)?;
            if vm != mod_id {
                return Err("Эта версия не от этой сборки".into());
            }
            file_info(&client, vm, vf).await?
        }
        None => {
            let list: Vec<Value> = all_files(&client, mod_id).await?.into_iter().filter(|f| f["isServerPack"].as_bool() != Some(true)).collect();
            pick_release(&list).ok_or("У сборки нет версий для скачивания")?
        }
    };
    let stage = PackStage::open(&format!("curseforge:{mod_id}:{}:{}", file["id"].as_u64().unwrap_or(0), name.unwrap_or(title))).await?;
    let size = file["fileLength"].as_u64().unwrap_or(0);
    if !PackStage::has(stage.zip(), &file_sha1(&file)).await {
        console_bus::download_begin(app, "modpack", console_bus::tr("progress.modpackDownloading", json!({ "title": title })), size);
        let fetched = get_file(app, &client, &pack, &file, stage.zip(), "modpack").await;
        console_bus::download_end();
        fetched?;
    }
    let bytes = std::fs::read(stage.zip()).map_err(|e| e.to_string())?;
    install_pack_bytes(app, &client, bytes, title, name, Some((mod_id, &file, &pack)), stage).await
}

pub async fn install_local(app: &AppHandle, bytes: Vec<u8>, title: &str, name: Option<&str>) -> Result<ModpackInstalled, String> {
    let client = http()?;
    let stage = PackStage::of_file(&bytes, name.unwrap_or(title)).await?;
    install_pack_bytes(app, &client, bytes, title, name, None, stage).await
}

async fn install_pack_bytes(
    app: &AppHandle,
    client: &reqwest::Client,
    bytes: Vec<u8>,
    title: &str,
    name: Option<&str>,
    site: Option<(u64, &Value, &Value)>,
    stage: PackStage,
) -> Result<ModpackInstalled, String> {
    let mut archive = zip::ZipArchive::new(Cursor::new(bytes)).map_err(|_| "Файл сборки повреждён".to_string())?;
    let manifest: Value = {
        let mut entry = archive.by_name("manifest.json").map_err(|_| "Это не сборка CurseForge (нет manifest.json)".to_string())?;
        let mut raw = String::new();
        entry.read_to_string(&mut raw).map_err(|e| e.to_string())?;
        serde_json::from_str(&raw).map_err(|e| format!("Не читается описание сборки: {e}"))?
    };
    let vid = pack_version_id(&manifest)?;
    let pack_name = manifest["name"].as_str().filter(|s| !s.trim().is_empty()).unwrap_or(title).to_string();
    let mc = manifest["minecraft"]["version"].as_str().unwrap_or_default();
    let label = crate::launcher::modpack::instance_label(name, title, mc);

    console_bus::emit_progress_with_variant(app, "modpack", 0, 1, console_bus::tr("progress.installingMinecraft", json!({ "version": vid })), ProgressVariant::Indeterminate);
    let home = home::load_home()?;
    vanilla_install::ensure_vanilla_client(app, &vid, &home).await?;

    let icon = match site {
        Some((_, _, pack)) => opt_url(&pack["logo"]["thumbnailUrl"]).or_else(|| opt_url(&pack["logo"]["url"])),
        None => None,
    };
    fill_pack(app, client, &manifest, &mut archive, stage.dir(), &pack_name).await?;
    let (row_id, game_dir) = stage.settle(&vid, &label, icon)?;
    let _row = jobs::hold(jobs::row_key(&row_id)).await?;
    crate::launcher::game_options::ControlsSeed::apply(&game_dir, false, &vid);
    if let Some((mod_id, file, _)) = site {
        let marker = json!({
            "projectId": project_key(mod_id),
            "versionId": version_key(mod_id, file["id"].as_u64().unwrap_or(0)),
            "name": pack_name,
        });
        let marker_dir = game_dir.join(".blau");
        let _ = std::fs::create_dir_all(&marker_dir);
        let _ = std::fs::write(marker_dir.join("modpack.json"), marker.to_string());
    }
    console_bus::emit_progress_with_variant(app, "modpack", 1, 1, console_bus::tr("progress.modpackDone", json!({ "name": label })), ProgressVariant::Success);
    if let Some(job) = jobs::current() {
        job.belongs_to(&row_id, &label);
    }
    Ok(ModpackInstalled { row_id, label, version_id: vid })
}

async fn fill_pack(
    app: &AppHandle,
    client: &reqwest::Client,
    manifest: &Value,
    archive: &mut zip::ZipArchive<Cursor<Vec<u8>>>,
    game_dir: &Path,
    pack_name: &str,
) -> Result<(), String> {
    let wanted: Vec<(u64, u64)> = manifest["files"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|f| f["required"].as_bool() != Some(false))
        .filter_map(|f| Some((f["projectID"].as_u64()?, f["fileID"].as_u64()?)))
        .collect();
    let mut files: HashMap<u64, Value> = HashMap::new();
    let mut mods: HashMap<u64, Value> = HashMap::new();
    for chunk in wanted.chunks(500) {
        let ids: Vec<u64> = chunk.iter().map(|(_, f)| *f).collect();
        let body = post(client, "/mods/files", &json!({ "fileIds": ids })).await?;
        for f in body["data"].as_array().into_iter().flatten() {
            if let Some(id) = f["id"].as_u64() {
                files.insert(id, f.clone());
            }
        }
        let mod_ids: Vec<u64> = chunk.iter().map(|(m, _)| *m).collect();
        let body = post(client, "/mods", &json!({ "modIds": mod_ids })).await?;
        for m in body["data"].as_array().into_iter().flatten() {
            if let Some(id) = m["id"].as_u64() {
                mods.insert(id, m.clone());
            }
        }
    }
    let mut direct: Vec<(String, String, PathBuf)> = Vec::new();
    let mut manual: Vec<ManualFile> = Vec::new();
    for (mod_id, file_id) in &wanted {
        let file = files.get(file_id).ok_or_else(|| format!("CurseForge не отдал файл {file_id} из сборки"))?;
        let m = mods.get(mod_id).cloned().unwrap_or(Value::Null);
        let Some(folder) = class_folder(m["classId"].as_u64().unwrap_or(6)) else { continue };
        let name = content::safe_file_name(file["fileName"].as_str().unwrap_or_default())?.to_string();
        let dest = game_dir.join(folder).join(&name);
        let sha1 = file_sha1(file);
        match opt_url(&file["downloadUrl"]) {
            Some(url) => direct.push((url, sha1, dest)),
            None => manual.push(ManualFile {
                name: m["name"].as_str().unwrap_or(&name).to_string(),
                page: manual_page(&m, *file_id),
                file_name: name,
                sha1,
                size: file["fileLength"].as_u64().unwrap_or(0),
                dest,
            }),
        }
    }
    let total = direct.len() as u32;
    let mut done = 0u32;
    {
        let mut results = stream::iter(direct.into_iter().map(|(url, sha1, dest)| async move {
            if PackStage::has(&dest, &sha1).await {
                return Ok(());
            }
            content::download_verified(client, std::slice::from_ref(&url), &sha1, &dest).await.map_err(|e| format!("{url}: {e}"))
        }))
        .buffer_unordered(PARALLEL_DOWNLOADS);
        while let Some(r) = results.next().await {
            r?;
            done += 1;
            console_bus::emit_progress(app, "modpack", done, total.max(1), console_bus::tr("progress.modpackFiles", json!({ "name": pack_name, "done": done, "total": total })));
        }
    }
    let mut absent = Vec::new();
    for f in manual {
        if !PackStage::has(&f.dest, &f.sha1).await {
            absent.push(f);
        }
    }
    fetch_manual(app, absent, "modpack").await?;
    jobs::seal()?;
    crate::launcher::modpack::extract_overrides(archive, game_dir)?;
    Ok(())
}
