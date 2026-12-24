use std::path::PathBuf;

use tauri::AppHandle;
use tauri_plugin_dialog::DialogExt;

pub async fn pick_folder(app: &AppHandle, title: &str) -> Result<Option<PathBuf>, String> {
    let app = app.clone();
    let title = title.to_string();
    tokio::task::spawn_blocking(move || {
        app.dialog()
            .file()
            .set_title(title)
            .blocking_pick_folder()
            .map(|p| p.into_path().map_err(|e| e.to_string()))
            .transpose()
    })
    .await
    .map_err(|e| e.to_string())?
}

pub async fn pick_file(app: &AppHandle, title: &str) -> Result<Option<PathBuf>, String> {
    let app = app.clone();
    let title = title.to_string();
    tokio::task::spawn_blocking(move || {
        app.dialog()
            .file()
            .set_title(title)
            .blocking_pick_file()
            .map(|p| p.into_path().map_err(|e| e.to_string()))
            .transpose()
    })
    .await
    .map_err(|e| e.to_string())?
}
