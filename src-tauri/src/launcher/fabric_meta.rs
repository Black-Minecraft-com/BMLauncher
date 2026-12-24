use std::collections::HashSet;

use serde_json::Value;

const FABRIC_META_VERSIONS: &str = "https://meta.fabricmc.net/v2/versions";

pub async fn fetch_fabric_game_version_ids(client: &reqwest::Client) -> Result<HashSet<String>, String> {
    let root: Value = crate::launcher::haul::send(client.get(FABRIC_META_VERSIONS))
        .await?
        .map_err(|e| e.to_string())?
        .error_for_status()
        .map_err(|e| e.to_string())?
        .json()
        .await
        .map_err(|e| e.to_string())?;
    let Some(game) = root.get("game").and_then(|g| g.as_array()) else {
        return Err("Fabric meta: нет game".into());
    };
    let mut set = HashSet::new();
    for el in game {
        if let Some(v) = el.get("version").and_then(|x| x.as_str()) {
            if !v.is_empty() {
                set.insert(v.to_string());
            }
        }
    }
    Ok(set)
}

pub async fn fetch_fabric_profile_json(
    client: &reqwest::Client,
    game_version: &str,
    pinned: Option<&str>,
) -> Result<Value, String> {
    if let Some(loader_ver) = pinned {
        return fetch_profile(client, game_version, loader_ver).await;
    }
    let loader_list_url = format!(
        "https://meta.fabricmc.net/v2/versions/loader/{}",
        game_version
    );
    let arr: Value = crate::launcher::haul::send(client.get(&loader_list_url))
        .await?
        .map_err(|e| e.to_string())?
        .error_for_status()
        .map_err(|e| e.to_string())?
        .json()
        .await
        .map_err(|e| e.to_string())?;
    let loaders = arr
        .as_array()
        .ok_or_else(|| format!("Fabric loader {}: не массив", game_version))?;
    let first = loaders
        .first()
        .ok_or_else(|| format!("Fabric: нет loader для {}", game_version))?;
    let loader_ver = first
        .get("loader")
        .and_then(|x| x.get("version"))
        .and_then(|x| x.as_str())
        .ok_or_else(|| "Fabric: loader.version".to_string())?;
    fetch_profile(client, game_version, loader_ver).await
}

async fn fetch_profile(client: &reqwest::Client, game_version: &str, loader_ver: &str) -> Result<Value, String> {
    let profile_url = format!(
        "https://meta.fabricmc.net/v2/versions/loader/{}/{}/profile/json",
        game_version, loader_ver
    );
    let profile: Value = crate::launcher::haul::send(client.get(&profile_url))
        .await?
        .map_err(|e| e.to_string())?
        .error_for_status()
        .map_err(|e| e.to_string())?
        .json()
        .await
        .map_err(|e| e.to_string())?;
    Ok(profile)
}
