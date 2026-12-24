use std::collections::HashSet;

use serde_json::Value;

const PROMOTIONS_SLIM_URL: &str =
    "https://files.minecraftforge.net/net/minecraftforge/forge/promotions_slim.json";

pub async fn fetch_forge_promotions(client: &reqwest::Client) -> Result<Value, String> {
    crate::launcher::haul::send(client.get(PROMOTIONS_SLIM_URL))
        .await?
        .map_err(|e| e.to_string())?
        .error_for_status()
        .map_err(|e| e.to_string())?
        .json()
        .await
        .map_err(|e| e.to_string())
}

pub fn forge_game_version_ids_from_promotions(root: &Value) -> HashSet<String> {
    let mut set = HashSet::new();
    let Some(promos) = root.get("promos").and_then(|p| p.as_object()) else {
        return set;
    };
    for key in promos.keys() {
        if let Some(mc) = key.strip_suffix("-recommended") {
            set.insert(mc.to_string());
        } else if let Some(mc) = key.strip_suffix("-latest") {
            set.insert(mc.to_string());
        }
    }
    set
}

pub fn resolve_full_forge_id(root: &Value, mc_version: &str) -> Option<String> {
    let promos = root.get("promos")?.as_object()?;
    let keys = [
        format!("{mc_version}-latest"),
        format!("{mc_version}-recommended"),
    ];
    let mut suffix: Option<&str> = None;
    for k in &keys {
        if let Some(v) = promos.get(k.as_str()).and_then(|x| x.as_str()) {
            suffix = Some(v);
            break;
        }
    }
    let suf = suffix?;
    if suf.starts_with(&format!("{mc_version}-")) {
        Some(suf.to_string())
    } else {
        Some(format!("{mc_version}-{suf}"))
    }
}
