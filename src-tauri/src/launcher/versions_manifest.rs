use std::collections::{HashMap, HashSet};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::launcher::fabric_meta;
use crate::launcher::forge_meta;
use crate::launcher::neoforge_meta;
use crate::launcher::quilt_meta;
use crate::launcher::paths;

const PRIMARY_MANIFEST: &str = "https://piston-meta.mojang.com/mc/game/version_manifest_v2.json";

const CATALOG_CACHE_MAX_AGE_SECS: u64 = 2 * 60 * 60;

const JUNK_PREFIXES: [&str; 3] = ["rd-", "c0.", "inf-"];
const JUNK_IDS: [&str; 1] = ["a1.0.5_01"];

pub fn is_shit_version(id: &str) -> bool {
    JUNK_IDS.contains(&id) || JUNK_PREFIXES.iter().any(|prefix| id.starts_with(prefix))
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MinecraftVersionBrief {
    pub id: String,
    pub version_type: String,
    pub release_time: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VanillaCatalog {
    pub versions: Vec<MinecraftVersionBrief>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub latest_release: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub latest_snapshot: Option<String>,
}

fn brief_from_manifest_entry(item: &Value) -> Option<MinecraftVersionBrief> {
    let id = item.get("id").and_then(|x| x.as_str()).unwrap_or("");
    if id.is_empty() || is_shit_version(id) {
        return None;
    }
    Some(MinecraftVersionBrief {
        id: id.to_string(),
        version_type: item
            .get("type")
            .and_then(|x| x.as_str())
            .unwrap_or("unknown")
            .to_string(),
        release_time: item
            .get("releaseTime")
            .and_then(|x| x.as_str())
            .unwrap_or("")
            .to_string(),
    })
}

fn manifest_versions_array(root: &Value) -> Option<&Vec<Value>> {
    root.get("versions").and_then(|v| v.as_array())
}

fn merge_manifest_entries_preserving_first(arr: &[Value]) -> Vec<MinecraftVersionBrief> {
    let mut by_id: HashMap<String, MinecraftVersionBrief> = HashMap::new();
    for item in arr {
        if let Some(v) = brief_from_manifest_entry(item) {
            by_id.entry(v.id.clone()).or_insert(v);
        }
    }
    let mut list: Vec<MinecraftVersionBrief> = by_id.into_values().collect();
    list.sort_by(|a, b| b.release_time.cmp(&a.release_time));
    list
}

fn filter_cached_list(list: Vec<MinecraftVersionBrief>) -> Vec<MinecraftVersionBrief> {
    let mut seen = HashSet::new();
    let mut out: Vec<MinecraftVersionBrief> = list
        .into_iter()
        .filter(|v| !is_shit_version(v.id.as_str()))
        .filter(|v| seen.insert(v.id.clone()))
        .collect();
    out.sort_by(|a, b| b.release_time.cmp(&a.release_time));
    out
}

fn write_versions_cache(catalog: &VanillaCatalog) -> Result<(), String> {
    let p = paths::launcher_versions_cache_path()?;
    if let Some(parent) = p.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let envelope = serde_json::json!({
        "versions": &catalog.versions,
        "latestRelease": &catalog.latest_release,
        "latestSnapshot": &catalog.latest_snapshot,
        "lastUpdate": ""
    });
    let raw = serde_json::to_string(&envelope).map_err(|e| e.to_string())?;
    std::fs::write(&p, raw.as_bytes()).map_err(|e| e.to_string())
}

fn read_versions_cache() -> Result<VanillaCatalog, String> {
    let p = paths::launcher_versions_cache_path()?;
    let raw = std::fs::read_to_string(&p).map_err(|e| e.to_string())?;
    let val: Value = serde_json::from_str(&raw).map_err(|e| e.to_string())?;
    match val {
        Value::Array(arr) => {
            let list: Vec<MinecraftVersionBrief> =
                serde_json::from_value(Value::Array(arr)).map_err(|e| e.to_string())?;
            Ok(VanillaCatalog {
                versions: filter_cached_list(list),
                latest_release: None,
                latest_snapshot: None,
            })
        }
        Value::Object(ref o) => {
            let inner = o
                .get("versions")
                .cloned()
                .ok_or_else(|| "versions_cache: missing versions".to_string())?;
            let list: Vec<MinecraftVersionBrief> =
                serde_json::from_value(inner).map_err(|e| e.to_string())?;
            let latest_release = o
                .get("latestRelease")
                .and_then(|x| x.as_str())
                .filter(|s| !s.is_empty())
                .map(|s| s.to_string());
            let latest_snapshot = o
                .get("latestSnapshot")
                .and_then(|x| x.as_str())
                .filter(|s| !s.is_empty())
                .map(|s| s.to_string());
            Ok(VanillaCatalog {
                versions: filter_cached_list(list),
                latest_release,
                latest_snapshot,
            })
        }
        _ => Err("versions_cache: invalid root".into()),
    }
}

fn parse_latest_ids(root: &Value) -> (Option<String>, Option<String>) {
    let latest = root.get("latest");
    let rel = latest
        .and_then(|l| l.get("release"))
        .and_then(|x| x.as_str())
        .filter(|s| !s.is_empty())
        .map(|s| s.to_string());
    let snap = latest
        .and_then(|l| l.get("snapshot"))
        .and_then(|x| x.as_str())
        .filter(|s| !s.is_empty())
        .map(|s| s.to_string());
    (rel, snap)
}

pub(crate) fn is_mod_loader_flavor_id(id: &str) -> bool {
    id.ends_with("-fabric")
        || id.ends_with("-forge")
        || id.ends_with("-quilt")
        || id.ends_with("-neoforge")
}

fn loader_pair_eligible_base_game_row(id: &str) -> bool {
    !id.contains('w') && !is_mod_loader_flavor_id(id)
}

struct LoaderGames {
    fabric: HashSet<String>,
    quilt: HashSet<String>,
    forge: HashSet<String>,
    neoforge: HashSet<String>,
}

impl LoaderGames {
    fn by_suffix(&self) -> [(&'static str, &HashSet<String>); 4] {
        [
            ("fabric", &self.fabric),
            ("quilt", &self.quilt),
            ("forge", &self.forge),
            ("neoforge", &self.neoforge),
        ]
    }
}

fn pair_loader_rows_for_catalog(
    vanilla_sorted: Vec<MinecraftVersionBrief>,
    loaders: &LoaderGames,
) -> Vec<MinecraftVersionBrief> {
    let table = loaders.by_suffix();
    let mut out = Vec::with_capacity(vanilla_sorted.len().saturating_mul(2));
    for v in vanilla_sorted {
        let eligible = loader_pair_eligible_base_game_row(v.id.as_str());
        out.push(v.clone());
        if !eligible {
            continue;
        }
        for (suffix, games) in table {
            if games.contains(v.id.as_str()) {
                out.push(MinecraftVersionBrief {
                    id: format!("{}-{}", v.id, suffix),
                    version_type: format!("{}-{}", v.version_type, suffix),
                    release_time: v.release_time.clone(),
                });
            }
        }
    }
    out
}

fn rebuild_vanilla_strip_modloaders_then_pair_loaders(
    versions: Vec<MinecraftVersionBrief>,
    loaders: &LoaderGames,
) -> Vec<MinecraftVersionBrief> {
    let mut vanilla: Vec<MinecraftVersionBrief> = versions
        .into_iter()
        .filter(|v| !is_mod_loader_flavor_id(v.id.as_str()))
        .collect();
    vanilla.sort_by(|a, b| b.release_time.cmp(&a.release_time));
    pair_loader_rows_for_catalog(vanilla, loaders)
}

fn catalog_from_manifest_root(
    root: &Value,
    loaders: &LoaderGames,
) -> Result<VanillaCatalog, String> {
    let arr =
        manifest_versions_array(root).ok_or_else(|| "Invalid manifest: versions".to_string())?;
    let vanilla_sorted = merge_manifest_entries_preserving_first(arr);
    let (latest_release, latest_snapshot) = parse_latest_ids(root);
    Ok(VanillaCatalog {
        versions: pair_loader_rows_for_catalog(vanilla_sorted, loaders),
        latest_release,
        latest_snapshot,
    })
}

async fn fetch_manifest_root(client: &reqwest::Client) -> Result<Value, String> {
    let resp = client
        .get(PRIMARY_MANIFEST)
        .send()
        .await
        .map_err(|e| format!("Manifest request failed: {}", e))?;
    if !resp.status().is_success() {
        return Err(format!("Manifest HTTP {}", resp.status()));
    }
    resp.json().await.map_err(|e| e.to_string())
}

fn catalog_cache_fresh_enough() -> bool {
    let path = match paths::launcher_versions_cache_path() {
        Ok(p) => p,
        Err(_) => return false,
    };
    let meta = match std::fs::metadata(&path) {
        Ok(m) => m,
        Err(_) => return false,
    };
    let modified = match meta.modified() {
        Ok(t) => t,
        Err(_) => return false,
    };
    std::time::SystemTime::now()
        .duration_since(modified)
        .map(|d| d.as_secs() < CATALOG_CACHE_MAX_AGE_SECS)
        .unwrap_or(false)
}

pub async fn fetch_vanilla_catalog(force_refresh: bool) -> Result<VanillaCatalog, String> {
    let client = crate::launcher::net::client_builder(crate::launcher::net::Service::Minecraft)?
        .timeout(std::time::Duration::from_secs(45))
        .build()
        .map_err(|e| e.to_string())?;

    let (fabric_games, quilt_games, forge_promos, neoforge_games) = tokio::join!(
        fabric_meta::fetch_fabric_game_version_ids(&client),
        quilt_meta::fetch_quilt_game_version_ids(&client),
        forge_meta::fetch_forge_promotions(&client),
        neoforge_meta::fetch_neoforge_game_version_ids(&client),
    );
    let loaders = LoaderGames {
        fabric: fabric_games.unwrap_or_default(),
        quilt: quilt_games.unwrap_or_default(),
        forge: forge_promos
            .map(|root| forge_meta::forge_game_version_ids_from_promotions(&root))
            .unwrap_or_default(),
        neoforge: neoforge_games.unwrap_or_default(),
    };

    if !force_refresh && catalog_cache_fresh_enough() {
        if let Ok(mut cat) = read_versions_cache() {
            if !cat.versions.is_empty() {
                cat.versions =
                    rebuild_vanilla_strip_modloaders_then_pair_loaders(cat.versions, &loaders);
                return Ok(cat);
            }
        }
    }

    match fetch_manifest_root(&client).await {
        Ok(root) => {
            if let Ok(p) = paths::launcher_version_manifest_v2_path() {
                if let Some(parent) = p.parent() {
                    let _ = std::fs::create_dir_all(parent);
                }
                if let Ok(s) = serde_json::to_string_pretty(&root) {
                    let _ = std::fs::write(&p, s);
                }
            }
            let cat = catalog_from_manifest_root(&root, &loaders)?;
            let _ = write_versions_cache(&cat);
            Ok(cat)
        }
        Err(net_err) => {
            let mut cat = read_versions_cache().map_err(|cache_err| {
                format!("Сеть: {}. Кеш versions_cache.json: {}", net_err, cache_err)
            })?;
            cat.versions =
                rebuild_vanilla_strip_modloaders_then_pair_loaders(cat.versions, &loaders);
            Ok(cat)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_prototypes_are_never_offered() {
        for id in ["rd-132211", "rd-20090515", "rd-161348", "c0.0.11a", "c0.0.13a_03", "c0.30_01c", "inf-20100618", "a1.0.5_01"] {
            assert!(is_shit_version(id), "{id}");
        }
        for id in ["a1.0.4", "a1.2.6", "b1.7.3", "1.0", "1.8.9", "1.21.1-fabric", "26.4", "26.1-rc-1", "25w14craftmine"] {
            assert!(!is_shit_version(id), "{id}");
        }
    }
}
