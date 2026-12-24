use crate::launcher::content_deps;
use crate::launcher::install_control;
use crate::launcher::instance_media;
use crate::launcher::instance_packs;
use crate::launcher::instances;
use crate::launcher::launcher_log;
use crate::launcher::mod_dupes;

#[tauri::command]
pub fn instance_screenshots(row_id: String) -> Result<Vec<instance_media::MediaFile>, String> {
    instance_media::screenshots(row_id.trim())
}

#[tauri::command]
pub fn instance_screenshot_delete(row_id: String, name: String) -> Result<(), String> {
    crate::launcher::instance_lock::guard(&row_id)?;
    instance_media::delete_screenshot(row_id.trim(), &name)
}

#[tauri::command]
pub fn instance_worlds(row_id: String) -> Result<Vec<instance_media::WorldEntry>, String> {
    instance_media::worlds(row_id.trim())
}

#[tauri::command]
pub fn instance_world_copies(row_id: String, world: String) -> Result<Vec<crate::launcher::world_backup::WorldCopy>, String> {
    let (_, game_dir) = instances::resolve_launch_target(row_id.trim())?;
    Ok(crate::launcher::world_backup::WorldBackup::new(&game_dir).copies(&world))
}

#[tauri::command]
pub async fn instance_world_restore(row_id: String, world: String, file: String) -> Result<(), String> {
    let rid = row_id.trim().to_string();
    install_control::row_idle(&rid, "Откат мира")?;
    crate::launcher::jobs::row_free(&rid)?;
    crate::launcher::instance_lock::guard(&rid)?;
    let (_, game_dir) = instances::resolve_launch_target(&rid)?;
    let out = tokio::task::spawn_blocking(move || crate::launcher::world_backup::WorldBackup::new(&game_dir).restore(&world, &file))
        .await
        .map_err(|e| e.to_string())?;
    match &out {
        Ok(()) => launcher_log::append_line(&format!("Сборка {rid}: мир откатил на копию")),
        Err(e) => launcher_log::append_line(&format!("Сборка {rid}: откатить мир не вышло — {e}")),
    }
    out
}

#[tauri::command]
pub async fn instance_mods(row_id: String) -> Result<Vec<instance_media::ModFile>, String> {
    tokio::task::spawn_blocking(move || instance_media::mods(row_id.trim()))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn instance_pack_load(row_id: String) -> Result<crate::launcher::resource_load::PackLoad, String> {
    let game_dir = instances::browse_target_path(row_id.trim(), None)?;
    tokio::task::spawn_blocking(move || crate::launcher::resource_load::measure(&game_dir))
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn instance_mod_set_enabled(row_id: String, file: String, enabled: bool) -> Result<String, String> {
    install_control::row_idle(row_id.trim(), "Включение/выключение мода")?;
    crate::launcher::jobs::row_free(row_id.trim())?;
    crate::launcher::instance_lock::guard(&row_id)?;
    instance_media::set_mod_enabled(row_id.trim(), &file, enabled)
}

#[tauri::command]
pub async fn instance_mod_links(row_id: String) -> Result<Vec<content_deps::ModLink>, String> {
    content_deps::links(row_id.trim()).await
}

#[tauri::command]
pub fn instance_mods_remove(row_id: String, files: Vec<String>) -> Result<(), String> {
    install_control::row_idle(row_id.trim(), "Удаление модов")?;
    crate::launcher::jobs::row_free(row_id.trim())?;
    crate::launcher::instance_lock::guard_files(&row_id, &files)?;
    content_deps::remove_mods(row_id.trim(), &files)
}

#[tauri::command]
pub fn instance_mod_duplicates(row_id: String) -> Result<Vec<mod_dupes::DuplicateMod>, String> {
    mod_dupes::duplicates(row_id.trim())
}

#[tauri::command]
pub fn instance_mod_duplicate_remove(row_id: String, mod_id: String) -> Result<Vec<String>, String> {
    install_control::row_idle(row_id.trim(), "Удаление модов")?;
    crate::launcher::jobs::row_free(row_id.trim())?;
    crate::launcher::instance_lock::guard(&row_id)?;
    mod_dupes::remove_duplicate(row_id.trim(), mod_id.trim())
}

#[tauri::command]
pub fn instance_pack_list(row_id: String, kind: String) -> Result<Vec<instance_packs::PackFile>, String> {
    let folder = instance_packs::folder_for(&kind)?;
    instance_packs::list(row_id.trim(), folder)
}

#[tauri::command]
pub fn instance_pack_set_enabled(row_id: String, file: String, enabled: bool) -> Result<(), String> {
    install_control::row_idle(row_id.trim(), "Включение/выключение ресурспака")?;
    crate::launcher::jobs::row_free(row_id.trim())?;
    crate::launcher::instance_lock::guard(&row_id)?;
    instance_packs::set_resource_pack_enabled(row_id.trim(), &file, enabled)
}

#[tauri::command]
pub fn instance_pack_remove(row_id: String, kind: String, file: String) -> Result<(), String> {
    let folder = instance_packs::folder_for(&kind)?;
    install_control::row_idle(row_id.trim(), "Удаление пака")?;
    crate::launcher::jobs::row_free(row_id.trim())?;
    crate::launcher::instance_lock::guard(&row_id)?;
    instance_packs::remove(row_id.trim(), folder, &file)
}

#[tauri::command]
pub fn instance_watch(row_id: Option<String>) {
    instance_packs::watch(row_id);
}
