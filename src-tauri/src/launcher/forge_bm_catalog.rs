use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use reqwest::Client;
use serde_json::Value;
use sha2::{Digest, Sha256};
use tauri::AppHandle;

use crate::launcher::console_bus;

const TTL: Duration = Duration::from_secs(120);
const DEF_CATALOG: &str = "https://b0b0b0.dev/launcher/v1/net.minecraftforge/1.json";
const DEF_PROFILES_BASE: &str = "https://b0b0b0.dev/launcher/v1/net.minecraftforge/";

struct CachedCatalog {
    loaded_at: Instant,
    root: Value,
}

static CATALOG: OnceLock<Mutex<Option<CachedCatalog>>> = OnceLock::new();

fn catalog_mutex() -> &'static Mutex<Option<CachedCatalog>> {
    CATALOG.get_or_init(|| Mutex::new(None))
}

async fn fetch_catalog_root(client: &Client) -> Option<Value> {
    let now = Instant::now();
    {
        let lock = catalog_mutex().lock().ok()?;
        if let Some(ref c) = *lock {
            if now.duration_since(c.loaded_at) < TTL {
                return Some(c.root.clone());
            }
        }
    }
    let text = client
        .get(DEF_CATALOG)
        .send()
        .await
        .ok()?
        .error_for_status()
        .ok()?
        .text()
        .await
        .ok()?;
    let root: Value = serde_json::from_str(&text).ok()?;
    if let Ok(mut lock) = catalog_mutex().lock() {
        *lock = Some(CachedCatalog {
            loaded_at: now,
            root: root.clone(),
        });
    }
    Some(root)
}

fn minecraft_matches(requires: &Value, mc_base: &str) -> bool {
    let Some(arr) = requires.as_array() else {
        return false;
    };
    for e in arr {
        let Some(o) = e.as_object() else {
            continue;
        };
        if o.get("uid").and_then(|u| u.as_str()) != Some("net.minecraft") {
            continue;
        }
        return o.get("equals").and_then(|x| x.as_str()) == Some(mc_base);
    }
    false
}

fn find_catalog_entry(catalog: &Value, forge_short: &str, mc_base: &str) -> Option<Value> {
    let versions = catalog.get("versions")?.as_array()?;
    for el in versions {
        let vo = el.as_object()?;
        if vo.get("version").and_then(|v| v.as_str())? != forge_short {
            continue;
        }
        let req = vo.get("requires")?;
        if minecraft_matches(req, mc_base) {
            return Some(Value::Object(vo.clone()));
        }
    }
    None
}

pub async fn try_load_profile_patch(
    app: &AppHandle,
    client: &Client,
    forge_short: &str,
    minecraft_base_id: &str,
) -> Option<Value> {
    if forge_short.is_empty() || minecraft_base_id.is_empty() {
        return None;
    }
    let catalog = fetch_catalog_root(client).await?;
    if catalog.get("formatVersion").and_then(|v| v.as_u64())? != 1 {
        console_bus::push(
            app,
            "Forge meta: неизвестный formatVersion в каталоге".to_string(),
        );
        return None;
    }
    let entry = find_catalog_entry(&catalog, forge_short, minecraft_base_id)?;
    let base = DEF_PROFILES_BASE.trim_end_matches('/');
    let patch_url = format!("{}/{}.json", base, forge_short);
    let bytes = client
        .get(&patch_url)
        .send()
        .await
        .ok()?
        .error_for_status()
        .ok()?
        .bytes()
        .await
        .ok()?;
    if let Some(expect) = entry.get("sha256").and_then(|s| s.as_str()) {
        let expect = expect.trim().to_lowercase();
        if !expect.is_empty() {
            let mut hasher = Sha256::new();
            hasher.update(&bytes);
            let actual = format!("{:x}", hasher.finalize());
            if expect != actual {
                let tail = expect
                    .chars()
                    .rev()
                    .take(8)
                    .collect::<String>()
                    .chars()
                    .rev()
                    .collect::<String>();
                console_bus::push(
                    app,
                    format!("Forge meta: sha256 не совпал для {} (ожидалось …{tail})", patch_url),
                );
                return None;
            }
        }
    }
    let patch: Value = serde_json::from_slice(&bytes).ok()?;
    console_bus::push(
        app,
        format!("Forge meta: загружен профиль {}", patch_url),
    );
    Some(patch)
}
