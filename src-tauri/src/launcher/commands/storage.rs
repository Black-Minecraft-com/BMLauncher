use serde::Serialize;
use tauri::AppHandle;

use crate::launcher::home;
use crate::launcher::launcher_log;
use crate::launcher::paths;
use crate::launcher::shell_open;
use crate::launcher::storage;

#[tauri::command]
pub async fn launcher_wipe_preview() -> Result<Vec<crate::launcher::wipe::WipeTarget>, String> {
    tauri::async_runtime::spawn_blocking(crate::launcher::wipe::preview)
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
pub fn launcher_wipe_all(permanent: bool) -> Result<(), String> {
    crate::launcher::wipe::wipe_all(permanent)
}

#[tauri::command]
pub fn launcher_open_data_folder() -> Result<(), String> {
    let dir = paths::app_dir()?;
    shell_open::reveal_path(dir.as_path())
}

#[tauri::command]
pub fn launcher_open_minecraft_game_folder() -> Result<(), String> {
    let home = home::load_home()?;
    let dir = paths::resolve_minecraft_data_root(home.minecraft_directory.as_deref())?;
    shell_open::reveal_path(dir.as_path())
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LauncherLogInfo {
    pub logs_directory: String,
    pub latest_log_file: String,
}

#[tauri::command]
pub fn launcher_log_info() -> Result<LauncherLogInfo, String> {
    Ok(LauncherLogInfo {
        logs_directory: paths::path_for_display(paths::launcher_logs_dir()?.as_path()),
        latest_log_file: paths::path_for_display(paths::launcher_latest_log_path()?.as_path()),
    })
}

#[tauri::command]
pub fn launcher_log_path() -> Result<String, String> {
    let p = paths::launcher_log_path()?;
    Ok(paths::path_for_display(p.as_path()))
}

#[tauri::command]
pub fn launcher_open_log_folder() -> Result<(), String> {
    let dir = paths::launcher_logs_dir()?;
    shell_open::reveal_path(dir.as_path())
}

#[tauri::command]
pub fn launcher_log_ui(message: String) {
    let text: String = message.chars().take(4000).collect();
    launcher_log::append_line(&format!("[окно] {text}"));
}

#[tauri::command]
pub fn storage_info() -> Result<storage::StorageInfo, String> {
    storage::storage_info()
}

#[tauri::command]
pub fn storage_plan_move(app: AppHandle, target: Option<String>) -> Result<storage::MovePlan, String> {
    storage::plan_move(&app, target.as_deref())
}

#[tauri::command]
pub async fn storage_move(app: AppHandle, target: Option<String>) -> Result<storage::MoveResult, String> {
    storage::move_games(app, target).await
}

#[tauri::command]
pub fn storage_move_cancel() {
    storage::cancel_move();
}

#[tauri::command]
pub async fn storage_pick_folder(app: AppHandle) -> Result<Option<String>, String> {
    storage::pick_folder(app).await
}
