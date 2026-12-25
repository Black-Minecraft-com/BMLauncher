mod charms;
mod kit;
mod wear;

use super::banners::{aside, game_root, shelf, versions};

pub use kit::GearKit;

const SHELF: &str = "gear.json";

#[tauri::command]
pub async fn gear_kit(version: String, language: String) -> Result<GearKit, String> {
    aside(move || {
        let root = game_root()?;
        let source = versions::find(&root, &version).ok_or("Версия не установлена")?;
        kit::read(&root, &source, &language)
    })
    .await
}

#[tauri::command]
pub async fn gear_shelf() -> Result<serde_json::Value, String> {
    aside(|| shelf::load(&shelf::path(SHELF)?)).await
}

#[tauri::command]
pub async fn gear_shelf_save(shelf: serde_json::Value) -> Result<(), String> {
    aside(move || shelf::save(&shelf::path(SHELF)?, &shelf)).await
}
