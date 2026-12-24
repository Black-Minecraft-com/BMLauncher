use std::path::Path;

use serde::Serialize;
use serde_json::Value;
use tauri::AppHandle;

use crate::launcher::instances;

use super::api::http;
use super::download::{best_version, download_file, safe_file_name};
use super::install::install;
use super::staging::Staging;
use super::target::target_for_version;
use super::world_packs::{Parcel, dress, lay, say};

const LOOK: &str = "required-resource-pack";

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase", tag = "mode")]
pub enum DatapackPlan {
    Mod,
    World { worlds: Vec<String> },
    Unavailable { reason: String },
}

pub(crate) fn list_worlds(game_dir: &Path) -> Vec<String> {
    let mut worlds: Vec<String> = std::fs::read_dir(game_dir.join("saves"))
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.path().join("level.dat").is_file())
        .filter_map(|e| e.file_name().to_str().map(str::to_string))
        .collect();
    worlds.sort_by_key(|w| w.to_lowercase());
    worlds
}

pub async fn datapack_plan(row_id: &str, project_id: &str) -> Result<DatapackPlan, String> {
    let (vid, game_dir) = instances::resolve_launch_target(row_id)?;
    let target = target_for_version(&vid);
    let client = http()?;
    if target.loader.is_some() && best_version(&client, project_id, &target, "mod").await.is_ok() {
        return Ok(DatapackPlan::Mod);
    }
    if let Err(e) = best_version(&client, project_id, &target, "datapack").await {
        return Ok(DatapackPlan::Unavailable { reason: e });
    }
    Ok(DatapackPlan::World {
        worlds: list_worlds(&game_dir),
    })
}

pub async fn install_datapack(
    app: &AppHandle,
    row_id: &str,
    project_id: &str,
    world: Option<&str>,
) -> Result<Vec<String>, String> {
    crate::launcher::instance_lock::guard(row_id)?;
    let Some(world) = world.filter(|w| !w.is_empty()) else {
        return install(app, row_id, project_id, "mod").await;
    };
    let (vid, game_dir) = instances::resolve_launch_target(row_id)?;
    if !list_worlds(&game_dir).iter().any(|w| w == world) {
        return Err("Такого мира нет в этой сборке".into());
    }
    let target = target_for_version(&vid);
    let client = http()?;
    let version = best_version(&client, project_id, &target, "datapack").await?;
    let files = version["files"].as_array().cloned().unwrap_or_default();
    let file = best_part(&files).ok_or("У версии нет файлов")?;
    say(app, world, false);
    let mut staging = Staging::open(&game_dir)?;
    let file_name = safe_file_name(file["filename"].as_str().unwrap_or_default())?.to_string();
    let path = staging.slot(&file_name)?;
    download_file(&client, file, &path).await?;
    let mut clothes = None;
    if let Some(look) = files.iter().find(|f| f["file_type"].as_str() == Some(LOOK)) {
        let name = safe_file_name(look["filename"].as_str().unwrap_or_default())?.to_string();
        let path = staging.slot(&name)?;
        download_file(&client, look, &path).await?;
        clothes = Some((path, name));
    }
    let version_id = version["id"].as_str().unwrap_or_default().to_string();
    crate::launcher::jobs::seal()?;
    if let Some((path, name)) = &clothes {
        dress(&game_dir, &target, path, name)?;
    }
    lay(&game_dir, &target, world, staging, &path, Parcel { project: project_id, version: version_id, file_name })?;
    say(app, world, true);
    Ok(vec![project_id.to_string()])
}

fn best_part(files: &[Value]) -> Option<&Value> {
    let is_zip = |f: &&Value| f["file_type"].is_null() && f["filename"].as_str().is_some_and(|n| n.to_ascii_lowercase().ends_with(".zip"));
    let primary = files.iter().find(|f| f["primary"].as_bool() == Some(true));
    primary.filter(is_zip).or_else(|| files.iter().find(is_zip)).or(primary).or_else(|| files.first())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn zip_wins_over_jar_and_resource_pack() {
        let files = [
            json!({ "filename": "lands.jar", "primary": true }),
            json!({ "filename": "look.zip", "file_type": "required-resource-pack" }),
            json!({ "filename": "lands.zip" }),
        ];
        assert_eq!(best_part(&files).unwrap()["filename"], "lands.zip");
        assert_eq!(best_part(&files[..2]).unwrap()["filename"], "lands.jar");
    }
}
