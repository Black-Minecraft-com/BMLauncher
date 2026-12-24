use std::time::Duration;

use serde::Serialize;

use crate::launcher::launcher_log;
use crate::launcher::net;
use crate::launcher::paths;

use super::api::{API_BASE, MINECRAFT_GAME_ID};

const CUSTOM_KEY_FILE: &str = "curseforge-key.txt";

pub fn built_in_key() -> Option<&'static str> {
    option_env!("BM_CURSEFORGE_KEY").map(str::trim).filter(|k| !k.is_empty())
}

fn custom_key() -> Option<String> {
    paths::launcher_settings_dir()
        .ok()
        .and_then(|d| std::fs::read_to_string(d.join(CUSTOM_KEY_FILE)).ok())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

pub fn api_key() -> Option<String> {
    custom_key().or_else(|| built_in_key().map(str::to_string))
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct KeyState {
    pub custom: Option<String>,
    pub built_in: bool,
}

pub(super) fn masked(key: &str) -> String {
    let tail: String = key.chars().rev().take(4).collect::<Vec<_>>().into_iter().rev().collect();
    format!("••••••••{tail}")
}

pub fn state() -> KeyState {
    KeyState { custom: custom_key().map(|k| masked(&k)), built_in: built_in_key().is_some() }
}

pub async fn check_key(key: &str) -> Result<(), String> {
    let resp = net::client_builder(net::Service::CurseForge)?
        .timeout(Duration::from_secs(15))
        .build()
        .map_err(|e| e.to_string())?
        .get(format!("{API_BASE}/games/{MINECRAFT_GAME_ID}"))
        .header("x-api-key", key)
        .header("Accept", "application/json")
        .send()
        .await
        .map_err(|e| format!("Не достучался до CurseForge: {e}"))?;
    match resp.status().as_u16() {
        200 => Ok(()),
        401 | 403 => Err("CurseForge не принял этот ключ. Проверь, что скопировал его целиком".into()),
        code => Err(format!("CurseForge ответил {code} — попробуй ещё раз чуть позже")),
    }
}

pub async fn set_key(value: String) -> Result<KeyState, String> {
    let path = paths::launcher_settings_dir()?.join(CUSTOM_KEY_FILE);
    let key = value.trim().to_string();
    if key.is_empty() {
        if path.exists() {
            std::fs::remove_file(&path).map_err(|e| e.to_string())?;
        }
        launcher_log::append_line("CurseForge: вернул встроенный ключ");
        return Ok(state());
    }
    check_key(&key).await?;
    std::fs::write(&path, &key).map_err(|e| e.to_string())?;
    launcher_log::append_line("CurseForge: сохранил свой ключ, CurseForge его принял");
    Ok(state())
}
