use std::path::Path;

use serde_json::json;
use tauri::AppHandle;

use crate::launcher::console_bus::{self, ProgressVariant};
use crate::launcher::launcher_log;
use crate::launcher::packs::{self, PackKind};
use crate::launcher::world_backup::WorldBackup;

use super::download::safe_file_name;
use super::manifest::{InstalledEntry, load_manifest, save_manifest};
use super::staging::{Staged, Staging};
use super::target::InstanceTarget;

pub(crate) struct Parcel<'a> {
    pub(crate) project: &'a str,
    pub(crate) version: String,
    pub(crate) file_name: String,
}

pub(crate) fn say(app: &AppHandle, world: &str, done: bool) {
    let (key, variant) = if done { ("progress.datapackDone", ProgressVariant::Success) } else { ("progress.datapackPutting", ProgressVariant::Indeterminate) };
    console_bus::emit_progress_with_variant(app, "content", u32::from(done), 1, console_bus::tr(key, json!({ "world": world })), variant);
}

fn leave_other_worlds_alone(game_dir: &Path, project: &str, folder: &str) -> Result<(), String> {
    let mut manifest = load_manifest(game_dir);
    if manifest.projects.get(project).is_some_and(|e| e.folder != folder) {
        manifest.projects.remove(project);
        save_manifest(game_dir, &manifest)?;
    }
    Ok(())
}

pub(crate) fn lay(game_dir: &Path, target: &InstanceTarget, world: &str, mut staging: Staging, path: &Path, parcel: Parcel<'_>) -> Result<(), String> {
    let done = packs::settle(PackKind::Data, path, safe_file_name(&parcel.file_name)?)?;
    if done.land {
        WorldBackup::new(game_dir).copy_world(world)?;
        launcher_log::append_line(&format!("Датапак {} меняет земли мира, сначала сохранил копию «{world}»", done.file_name));
    }
    let folder = format!("saves/{world}/datapacks");
    leave_other_worlds_alone(game_dir, parcel.project, &folder)?;
    staging.items.push(Staged {
        key: parcel.project.to_string(),
        path: path.to_path_buf(),
        entry: InstalledEntry {
            version_id: parcel.version,
            file_name: done.file_name,
            folder,
            dependency: false,
            game_version: Some(target.game_version.clone()),
            loader: None,
            requires: None,
        },
        replaces: Vec::new(),
    });
    staging.commit().map(|_| ())
}

pub(crate) fn dress(game_dir: &Path, target: &InstanceTarget, path: &Path, file_name: &str) -> Result<(), String> {
    let done = packs::settle(PackKind::Resource, path, safe_file_name(file_name)?)?;
    if done.kind != PackKind::Resource {
        return Err("Вместо ресурс-пака внутри что-то другое".into());
    }
    let dir = game_dir.join("resourcepacks");
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    std::fs::rename(path, dir.join(&done.file_name)).map_err(|e| e.to_string())?;
    packs::enable(game_dir, &target.game_version, &done.file_name).map(|_| ())
}
