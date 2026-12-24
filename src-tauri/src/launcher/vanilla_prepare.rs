use std::path::PathBuf;

use reqwest::Client;
use serde_json::Value;
use tauri::AppHandle;

use crate::launcher::asset_install;
use crate::launcher::console_bus;
use crate::launcher::home::HomePersist;
use crate::launcher::library_install;
use crate::launcher::paths;
use crate::launcher::version_merge;

pub async fn ensure_vanilla_assets_and_libs(
    app: &AppHandle,
    client: &Client,
    home: &HomePersist,
    version_id: &str,
    ver: &Value,
) -> Result<Vec<PathBuf>, String> {
    let mc = paths::MinecraftPaths::resolve(home.minecraft_directory.as_deref())?;
    let game_dir = mc.version_home_path(version_id);
    let libs_root = mc.libraries_dir(version_id);
    let natives_dir = mc.natives_dir(version_id);
    let assets_dir = mc.assets_root_dir();

    tokio::fs::create_dir_all(&libs_root)
        .await
        .map_err(|e| e.to_string())?;
    tokio::fs::create_dir_all(&assets_dir)
        .await
        .map_err(|e| e.to_string())?;
    tokio::fs::create_dir_all(&game_dir)
        .await
        .map_err(|e| e.to_string())?;
    tokio::fs::create_dir_all(&natives_dir)
        .await
        .map_err(|e| e.to_string())?;

    let ver = version_merge::resolve_inheritance(&mc, ver)?;

    let ai = ver
        .get("assetIndex")
        .and_then(|a| a.as_object())
        .ok_or_else(|| "В version.json нет assetIndex".to_string())?;
    let idx_id = ai
        .get("id")
        .and_then(|x| x.as_str())
        .ok_or_else(|| "assetIndex.id".to_string())?;
    let idx_url = ai
        .get("url")
        .and_then(|x| x.as_str())
        .ok_or_else(|| "assetIndex.url".to_string())?;
    let idx_sha1 = ai.get("sha1").and_then(|x| x.as_str()).unwrap_or_default();

    console_bus::push(app, format!("Качаем ассеты: {}", idx_id));
    asset_install::ensure_assets(app, client, &assets_dir, idx_id, idx_url, idx_sha1).await?;

    console_bus::push(app, String::from("Качаем библиотеки"));
    library_install::ensure_libraries(
        app,
        client,
        &libs_root,
        &natives_dir,
        &ver,
        version_id,
        game_dir.as_path(),
    )
    .await
}
