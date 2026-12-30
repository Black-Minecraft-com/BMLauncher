use std::time::Duration;

use crate::launcher::banners::{aside, shelf};
use crate::launcher::net::{client_builder_as, Service};
use crate::launcher::skins::{data_url, png_size};

const SHELF: &str = "capes.json";
const OPTIFINE: &str = "https://optifine.net/capes/";
const OPTIFINE_MARK: &str = "optifine:";
const BIGGEST: usize = 1024 * 1024;

fn is_nick(nick: &str) -> bool {
    matches!(nick.len(), 1..=16) && nick.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
}

pub fn optifine_nick(cape: &str) -> Option<&str> {
    cape.strip_prefix(OPTIFINE_MARK).filter(|nick| is_nick(nick))
}

#[tauri::command]
pub async fn capes_shelf() -> Result<serde_json::Value, String> {
    aside(|| shelf::load(&shelf::path(SHELF)?)).await
}

#[tauri::command]
pub async fn capes_shelf_save(shelf: serde_json::Value) -> Result<(), String> {
    aside(move || shelf::save(&shelf::path(SHELF)?, &shelf)).await
}

#[tauri::command]
pub async fn capes_optifine(nick: String) -> Result<Option<String>, String> {
    if !is_nick(&nick) {
        return Ok(None);
    }
    let client = client_builder_as(Service::Minecraft, "BMLauncher")?.timeout(Duration::from_secs(15)).build().map_err(|e| e.to_string())?;
    let answer = client.get(format!("{OPTIFINE}{nick}.png")).send().await.map_err(|e| e.to_string())?;
    if answer.status() == reqwest::StatusCode::NOT_FOUND {
        return Ok(None);
    }
    let bytes = answer.error_for_status().map_err(|e| e.to_string())?.bytes().await.map_err(|e| e.to_string())?;
    let fits = bytes.len() <= BIGGEST && png_size(&bytes).is_some_and(|(wide, high)| wide <= 1024 && high <= wide);
    Ok(fits.then(|| data_url(&bytes)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_plain_nick_is_asked_about() {
        assert_eq!(optifine_nick("optifine:Some_One"), Some("Some_One"));
        for wrong in ["optifine:", "optifine:../a", "optifine:seventeen_letters", "Some_One"] {
            assert_eq!(optifine_nick(wrong), None, "{wrong}");
        }
    }

    #[test]
    #[ignore]
    fn a_bought_cape_comes_and_an_unknown_nick_gives_nothing() {
        tauri::async_runtime::block_on(async {
            assert!(capes_optifine("sp614x".into()).await.unwrap().is_some());
            assert!(capes_optifine("zz_no_such_9x".into()).await.unwrap().is_none());
        });
    }
}
