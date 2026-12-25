mod kit;
mod pack;

use super::banners::{aside, game_root, shelf, versions, BannerVersion};
use super::{content, install_control, instance_lock, instances, jobs, launcher_log, pictures};

pub use kit::DecorKit;
pub use pack::Sheets;

const SHELF: &str = "decor.json";
const WHAT: &str = "Тотем и картины";

#[tauri::command]
pub async fn decor_versions() -> Result<Vec<BannerVersion>, String> {
    aside(|| Ok(versions::with_paintings(&game_root()?))).await
}

#[tauri::command]
pub async fn decor_kit(version: String, language: String) -> Result<DecorKit, String> {
    aside(move || {
        let root = game_root()?;
        let source = versions::find(&root, &version).ok_or("Версия не установлена")?;
        kit::read(&root, &source, &language)
    })
    .await
}

#[tauri::command]
pub async fn decor_shelf() -> Result<serde_json::Value, String> {
    aside(|| shelf::load(&shelf::path(SHELF)?)).await
}

#[tauri::command]
pub async fn decor_shelf_save(shelf: serde_json::Value) -> Result<(), String> {
    aside(move || shelf::save(&shelf::path(SHELF)?, &shelf)).await
}

#[tauri::command]
pub async fn decor_put(row_id: String, sheets: Sheets) -> Result<(), String> {
    aside(move || {
        let row_id = row_id.trim();
        install_control::row_idle(row_id, WHAT)?;
        jobs::row_free(row_id)?;
        instance_lock::guard(row_id)?;
        let (version, game_dir) = instances::resolve_launch_target(row_id)?;
        let game = content::target_for_version(&version).game_version;
        pack::put(&game_dir, &game, &sheets)?;
        launcher_log::append_line(&format!("Тотем и картины в сборке {row_id}: файлов {}", sheets.len()));
        Ok(())
    })
    .await
}

#[tauri::command]
pub async fn decor_inside(row_id: String) -> Result<bool, String> {
    aside(move || Ok(pack::inside(&instances::resolve_launch_target(row_id.trim())?.1))).await
}

#[tauri::command]
pub async fn decor_file(version: String, name: String, sheets: Sheets) -> Result<String, String> {
    aside(move || pictures::keep_file(&pack::zipped(&version, &sheets)?, dirs::download_dir(), "resourcepack", &name, "zip")).await
}
