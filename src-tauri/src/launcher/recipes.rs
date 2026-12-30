pub mod kit;
pub mod look;

use super::banners::{aside, game_root, shelf, versions, BannerVersion};
use super::{datapack, install_control, instance_lock, instances, jobs, launcher_log, pictures};

pub use kit::RecipeKit;
pub use datapack::Pages;

const SHELF: &str = "recipes.json";
const WHAT: &str = "Рецепты в мир";

#[derive(Debug, Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WorldRecipes {
    pub book: serde_json::Value,
    pub open: bool,
}

#[tauri::command]
pub async fn recipes_versions() -> Result<Vec<BannerVersion>, String> {
    aside(|| Ok(versions::with_recipes(&game_root()?))).await
}

#[tauri::command]
pub async fn recipes_kit(version: String, language: String) -> Result<RecipeKit, String> {
    aside(move || {
        let root = game_root()?;
        let source = versions::find(&root, &version).ok_or("Версия не установлена")?;
        kit::read(&root, &source, &language)
    })
    .await
}

#[tauri::command]
pub async fn recipes_shelf() -> Result<serde_json::Value, String> {
    aside(|| shelf::load(&shelf::path(SHELF)?)).await
}

#[tauri::command]
pub async fn recipes_shelf_save(shelf: serde_json::Value) -> Result<(), String> {
    aside(move || shelf::save(&shelf::path(SHELF)?, &shelf)).await
}

#[tauri::command]
pub async fn recipes_world(row_id: String, world: String) -> Result<WorldRecipes, String> {
    aside(move || {
        let row_id = row_id.trim();
        let (_, game_dir) = instances::resolve_launch_target(row_id)?;
        let shelf = datapack::Shelf::new(&datapack::RECIPES, &game_dir, &world)?;
        Ok(WorldRecipes { book: shelf.book()?, open: shelf.open() })
    })
    .await
}

#[tauri::command]
pub async fn recipes_world_put(row_id: String, world: String, pages: Pages) -> Result<(), String> {
    aside(move || {
        let row_id = row_id.trim();
        install_control::row_idle(row_id, WHAT)?;
        jobs::row_free(row_id)?;
        instance_lock::guard(row_id)?;
        let (_, game_dir) = instances::resolve_launch_target(row_id)?;
        datapack::Shelf::new(&datapack::RECIPES, &game_dir, &world)?.put(&pages)?;
        launcher_log::append_line(&format!("Рецепты в мире «{}» сборки {row_id}: файлов {}", world.trim(), pages.len()));
        Ok(())
    })
    .await
}

#[tauri::command]
pub async fn recipes_file(name: String, pages: Pages) -> Result<String, String> {
    aside(move || pictures::keep_file(&datapack::zipped(&datapack::RECIPES, &pages)?, dirs::download_dir(), "recipes", &name, "zip")).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore]
    fn opening_speed() {
        let root = std::path::PathBuf::from(std::env::var("BM_ROOT").unwrap());
        let game = std::env::var("BM_GAME").unwrap();
        for turn in 1..=3 {
            let start = std::time::Instant::now();
            let list = versions::with_recipes(&root).len();
            let listed = start.elapsed().as_millis();
            let source = versions::find(&root, &game).unwrap();
            let found = start.elapsed().as_millis();
            let kit = kit::read(&root, &source, "ru").unwrap();
            let read = start.elapsed().as_millis();
            let text = serde_json::to_vec(&kit).unwrap();
            println!("{turn}: версий {list}, список {listed}, поиск {}, чтение {}, упаковка {}, КБ {}", found - listed, read - found, start.elapsed().as_millis() - read, text.len() / 1024);
        }
    }
}
