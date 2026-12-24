use std::cmp::Ordering;
use std::collections::HashSet;

use serde_json::Value;

use crate::launcher::loader_version;

const QUILT_META_V3: &str = "https://meta.quiltmc.org/v3/versions";
pub async fn fetch_quilt_game_version_ids(client: &reqwest::Client) -> Result<HashSet<String>, String> {
    let root: Value = crate::launcher::haul::send(client.get(QUILT_META_V3))
        .await?
        .map_err(|e| e.to_string())?
        .error_for_status()
        .map_err(|e| e.to_string())?
        .json()
        .await
        .map_err(|e| e.to_string())?;

    let game_arr = if let Some(g) = root.get("game").and_then(|x| x.as_array()) {
        Some(g.as_slice())
    } else if root.is_array() {
        root.as_array().map(|a| a.as_slice())
    } else {
        None
    }
    .ok_or_else(|| "Quilt meta: ожидался объект с game[] или корневой массив".to_string())?;

    let mut set = HashSet::new();
    for el in game_arr {
        if let Some(v) = el.get("version").and_then(|x| x.as_str()) {
            if !v.is_empty() {
                set.insert(v.to_string());
            }
        }
    }
    Ok(set)
}

fn loader_version_from_combo(combo: &Value) -> Option<String> {
    combo
        .get("loader")
        .and_then(|l| l.as_object())
        .and_then(|o| o.get("version"))
        .and_then(|v| v.as_str())
        .map(str::to_string)
        .or_else(|| combo.get("version").and_then(|v| v.as_str()).map(str::to_string))
}

fn sponge_mixin_version_from_combo(combo: &Value) -> Option<String> {
    let common = combo
        .get("launcherMeta")?
        .get("libraries")?
        .get("common")?
        .as_array()?;
    for lib in common {
        let name = lib.get("name").and_then(|n| n.as_str())?;
        let prefix = "net.fabricmc:sponge-mixin:";
        if !name.starts_with(prefix) {
            continue;
        }
        let rest = &name[prefix.len()..];
        let ver = rest.split(':').next().unwrap_or(rest);
        if !ver.is_empty() {
            return Some(ver.to_string());
        }
    }
    None
}

fn parse_u32_token(s: &str) -> u32 {
    let digits: String = s.chars().filter(|c| c.is_ascii_digit()).collect();
    digits.parse().unwrap_or(0)
}

fn semver_triplet_mixin_base(ver: &str) -> (u32, u32, u32) {
    let base = ver.split('+').next().unwrap_or(ver).trim();
    let mut parts = base.split('.');
    let a = parts.next().map(parse_u32_token).unwrap_or(0);
    let b = parts.next().map(parse_u32_token).unwrap_or(0);
    let c = parts.next().map(parse_u32_token).unwrap_or(0);
    (a, b, c)
}

fn sponge_mixin_recent_enough_for_knot(ver: &str) -> bool {
    semver_triplet_mixin_base(ver).cmp(&(0, 15, 0)) != Ordering::Less
}

fn newest<'a>(versions: impl Iterator<Item = &'a String>) -> Option<String> {
    versions.max_by(|a, b| loader_version::compare(a, b)).cloned()
}

fn pick_quilt_loader_version(loaders: &[Value]) -> Result<String, String> {
    let known: Vec<(String, bool)> = loaders
        .iter()
        .filter_map(|el| {
            let recent = sponge_mixin_version_from_combo(el).is_some_and(|v| sponge_mixin_recent_enough_for_knot(&v));
            Some((loader_version_from_combo(el)?, recent))
        })
        .collect();
    let stable = |version: &str| !version.contains('-');
    newest(known.iter().filter(|(v, recent)| *recent && stable(v)).map(|(v, _)| v))
        .or_else(|| newest(known.iter().filter(|(v, _)| stable(v)).map(|(v, _)| v)))
        .or_else(|| newest(known.iter().map(|(v, _)| v)))
        .ok_or_else(|| "Quilt meta loader: ни у одной записи нет version".into())
}

pub async fn fetch_quilt_profile_json(
    client: &reqwest::Client,
    game_version: &str,
    pinned: Option<&str>,
) -> Result<Value, String> {
    if let Some(loader_ver) = pinned {
        return fetch_profile(client, game_version, loader_ver).await;
    }
    let loader_list_url = format!("{QUILT_META_V3}/loader/{}", game_version);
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
        .ok_or_else(|| format!("Quilt loader {}: не массив", game_version))?;
    if loaders.is_empty() {
        return Err(format!("Для {} нет сборок quilt-loader", game_version));
    }

    let loader_ver = pick_quilt_loader_version(loaders.as_slice())?;
    fetch_profile(client, game_version, &loader_ver).await
}

async fn fetch_profile(client: &reqwest::Client, game_version: &str, loader_ver: &str) -> Result<Value, String> {
    let profile_url = format!(
        "{QUILT_META_V3}/loader/{}/{}/profile/json",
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

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn build(version: &str, mixin: &str) -> Value {
        json!({ "loader": { "version": version }, "launcherMeta": { "libraries": { "common": [{ "name": format!("net.fabricmc:sponge-mixin:{mixin}") }] } } })
    }

    #[test]
    fn newest_stable_quilt_wins_over_an_unsorted_list_of_betas() {
        let list = [build("0.20.0-beta.9", "0.12.5+mixin.0.8.5"), build("0.27.0-beta.1", "0.15.2+mixin.0.8.7"), build("0.30.2", "0.17.4+mixin.0.8.7"), build("0.9.0", "0.11.4+mixin.0.8.5"), build("0.31.0-beta.6", "0.17.4+mixin.0.8.7"), build("0.29.2", "0.16.3+mixin.0.8.7")];
        assert_eq!(pick_quilt_loader_version(&list).unwrap(), "0.30.2");
        assert_eq!(pick_quilt_loader_version(&list[..2]).unwrap(), "0.27.0-beta.1");
        assert!(pick_quilt_loader_version(&[]).is_err());
    }
}
