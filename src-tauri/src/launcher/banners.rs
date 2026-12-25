pub(super) mod art;
pub(super) mod names;
pub(super) mod shelf;
pub(super) mod versions;

use crate::launcher::home;
use crate::launcher::{paths, pictures};

pub use art::BannerKit;
pub use versions::BannerVersion;

const SHELF: &str = "banners.json";

pub(super) fn game_root() -> Result<std::path::PathBuf, String> {
    paths::resolve_minecraft_data_root(home::load_home()?.minecraft_directory.as_deref())
}

pub(super) async fn aside<T: Send + 'static>(work: impl FnOnce() -> Result<T, String> + Send + 'static) -> Result<T, String> {
    tauri::async_runtime::spawn_blocking(work).await.map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn banners_versions() -> Result<Vec<BannerVersion>, String> {
    aside(|| Ok(versions::list(&game_root()?))).await
}

#[tauri::command]
pub async fn banners_kit(version: String, language: String) -> Result<BannerKit, String> {
    aside(move || {
        let root = game_root()?;
        let source = versions::find(&root, &version).ok_or("Версия не установлена")?;
        art::read(&root, &source, &language)
    })
    .await
}

#[tauri::command]
pub async fn banners_shelf() -> Result<serde_json::Value, String> {
    aside(|| shelf::load(&shelf::path(SHELF)?)).await
}

#[tauri::command]
pub async fn banners_shelf_save(shelf: serde_json::Value) -> Result<(), String> {
    aside(move || shelf::save(&shelf::path(SHELF)?, &shelf)).await
}

#[tauri::command]
pub async fn banners_picture(png_base64: String, name: String) -> Result<String, String> {
    aside(move || pictures::keep(&pictures::decode(&png_base64)?, "banner", &name)).await
}
