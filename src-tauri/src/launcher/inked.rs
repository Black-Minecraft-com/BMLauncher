mod font;
mod kit;

use super::banners::{aside, game_root, shelf, versions};

pub use font::Rare;
pub use kit::TextKit;

const SHELF: &str = "coloured-text.json";

fn source(version: &str) -> Result<(std::path::PathBuf, versions::Source), String> {
    let root = game_root()?;
    let source = versions::find(&root, version).ok_or("Версия не установлена")?;
    Ok((root, source))
}

#[tauri::command]
pub async fn inked_kit(version: String, language: String) -> Result<TextKit, String> {
    aside(move || {
        let (root, source) = source(&version)?;
        kit::read(&root, &source, &language)
    })
    .await
}

#[tauri::command]
pub async fn inked_rare(version: String, letters: String) -> Result<Rare, String> {
    aside(move || {
        let (root, source) = source(&version)?;
        font::rare(&root, &source, &letters)
    })
    .await
}

#[tauri::command]
pub async fn inked_shelf() -> Result<serde_json::Value, String> {
    aside(|| shelf::load(&shelf::path(SHELF)?)).await
}

#[tauri::command]
pub async fn inked_shelf_save(shelf: serde_json::Value) -> Result<(), String> {
    aside(move || shelf::save(&shelf::path(SHELF)?, &shelf)).await
}
