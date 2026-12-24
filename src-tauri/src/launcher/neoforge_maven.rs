use std::path::{Path, PathBuf};

use serde_json::Value;
use tauri::AppHandle;

use crate::launcher::haul;
use crate::launcher::console_bus;
use crate::launcher::install_control;
use crate::launcher::jobs;
use crate::launcher::paths::{self, MinecraftPaths};

const NEOFORGE_MAVEN: &str = "https://maven.neoforged.net/releases/";

pub fn installer_cache_path(mc: &MinecraftPaths, neo_version: &str) -> PathBuf {
    mc.neoforge_installer_cache_dir()
        .join(format!("neoforge-{neo_version}-installer.jar"))
}

pub async fn ensure_installer_jar(
    app: &AppHandle,
    client: &reqwest::Client,
    mc: &MinecraftPaths,
    neo_version: &str,
) -> Result<PathBuf, String> {
    if install_control::cancel_requested() {
        return Err("Отменено".into());
    }
    let p = installer_cache_path(mc, neo_version);
    let _installer = jobs::hold(format!("installer:neo-{neo_version}")).await?;
    if tokio::fs::metadata(&p).await.map(|m| m.len() > 0).unwrap_or(false) {
        return Ok(p);
    }
    if let Some(parent) = p.parent() {
        tokio::fs::create_dir_all(parent)
            .await
            .map_err(|e| e.to_string())?;
    }
    let url = format!(
        "{NEOFORGE_MAVEN}net/neoforged/neoforge/{neo_version}/neoforge-{neo_version}-installer.jar"
    );
    console_bus::push(app, format!("Скачиваем установщик NeoForge {}…", neo_version));
    console_bus::emit_progress_with_variant(
        app,
        "install",
        0,
        1,
        console_bus::tr("progress.neoforgeInstaller", serde_json::json!({})),
        console_bus::ProgressVariant::Indeterminate,
    );
    let bytes = haul::plain(client, &url).await.map_err(|e| jobs::unless_cancelled(e, "Установщик NeoForge"))?;
    crate::launcher::whole_file::save(&p, &bytes).await?;
    console_bus::push(
        app,
        format!(
            "Установщик NeoForge записан: {} ({} байт)",
            paths::path_for_display(p.as_path()),
            bytes.len()
        ),
    );
    Ok(p)
}

fn read_zip_json(installer: &Path, entry_name: &str) -> Result<Value, String> {
    let f = std::fs::File::open(installer).map_err(|e| e.to_string())?;
    let mut archive =
        zip::ZipArchive::new(std::io::BufReader::new(f)).map_err(|e| e.to_string())?;
    let mut entry = archive
        .by_name(entry_name)
        .map_err(|_| format!("В установщике NeoForge нет {}", entry_name))?;
    let mut s = String::new();
    std::io::Read::read_to_string(&mut entry, &mut s).map_err(|e| e.to_string())?;
    serde_json::from_str(&s).map_err(|e| format!("{}: {}", entry_name, e))
}

pub fn read_installer_profile(installer: &Path) -> Result<Value, String> {
    read_zip_json(installer, "version.json")
}

fn maven_path_from_coord(coord: &str) -> Option<String> {
    let (coord, ext) = match coord.split_once('@') {
        Some((c, e)) => (c, e),
        None => (coord, "jar"),
    };
    let parts: Vec<&str> = coord.split(':').collect();
    if parts.len() < 3 {
        return None;
    }
    let (group, artifact, version) = (parts[0], parts[1], parts[2]);
    let file = match parts.get(3).filter(|c| !c.is_empty()) {
        Some(classifier) => format!("{artifact}-{version}-{classifier}.{ext}"),
        None => format!("{artifact}-{version}.{ext}"),
    };
    Some(format!(
        "{}/{artifact}/{version}/{file}",
        group.replace('.', "/")
    ))
}

pub fn patched_client_path(installer: &Path, libraries_root: &Path) -> Result<PathBuf, String> {
    let install_profile = read_zip_json(installer, "install_profile.json")?;
    let raw = install_profile
        .get("data")
        .and_then(|d| d.get("PATCHED"))
        .and_then(|p| p.get("client"))
        .and_then(|c| c.as_str())
        .ok_or_else(|| "install_profile.json: нет data.PATCHED.client".to_string())?;
    let coord = raw.trim().trim_start_matches('[').trim_end_matches(']');
    let rel = maven_path_from_coord(coord)
        .ok_or_else(|| format!("install_profile.json: странная координата {}", raw))?;
    Ok(libraries_root.join(rel))
}

pub fn patched_client_probably_ready(libraries_root: &Path, neo_version: &str) -> bool {
    [
        format!("net/neoforged/neoforge/{neo_version}/neoforge-{neo_version}-client.jar"),
        format!(
            "net/neoforged/minecraft-client-patched/{neo_version}/minecraft-client-patched-{neo_version}.jar"
        ),
    ]
    .iter()
    .any(|rel| {
        libraries_root
            .join(rel)
            .metadata()
            .map(|m| m.len() > 0)
            .unwrap_or(false)
    })
}

pub fn neoforge_version_from_profile(ver: &Value) -> Option<String> {
    let game = ver.get("arguments")?.get("game")?.as_array()?;
    game.windows(2)
        .find(|w| w[0].as_str() == Some("--fml.neoForgeVersion"))
        .and_then(|w| w[1].as_str())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

pub fn stage_vanilla_for_installer(
    mc: &MinecraftPaths,
    base_id: &str,
    game_dir: &Path,
) -> Result<(), String> {
    let dest_dir = game_dir.join("versions").join(base_id);
    std::fs::create_dir_all(&dest_dir).map_err(|e| e.to_string())?;
    for (src, name) in [
        (mc.version_json_path(base_id), format!("{base_id}.json")),
        (mc.version_jar_path(base_id), format!("{base_id}.jar")),
    ] {
        let dest = dest_dir.join(name);
        let same = match (src.metadata(), dest.metadata()) {
            (Ok(a), Ok(b)) => a.len() == b.len(),
            _ => false,
        };
        if !same {
            std::fs::copy(&src, &dest).map_err(|e| {
                format!(
                    "Не удалось подготовить {} для установщика: {}",
                    paths::path_for_display(src.as_path()),
                    e
                )
            })?;
        }
    }
    Ok(())
}
