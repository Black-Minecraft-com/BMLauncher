use std::path::Path;
use std::sync::Mutex;

use reqwest::Client;
use serde_json::Value;
use sha1::{Digest, Sha1};

use crate::launcher::{forge_maven, launcher_log, paths};

pub const VERSION_MANIFEST_V2_URL: &str =
    "https://piston-meta.mojang.com/mc/game/version_manifest_v2.json";

pub fn sha1_hex(data: &[u8]) -> String {
    let digest = Sha1::digest(data);
    digest.iter().map(|b| format!("{:02x}", b)).collect()
}

pub fn sha1_hex_file(path: &Path) -> Result<String, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("sha1 read {}: {}", path.display(), e))?;
    Ok(sha1_hex(&bytes))
}

pub fn piston_base_game_id(version_id: &str) -> &str {
    if let Some(b) = version_id.strip_suffix("-neoforge") {
        return b;
    }
    if let Some(b) = version_id.strip_suffix("-fabric") {
        return b;
    }
    if let Some(b) = version_id.strip_suffix("-quilt") {
        return b;
    }
    if let Some(b) = version_id.strip_suffix("-forge") {
        return b;
    }
    version_id
}

pub fn loader_base_game_id(version_id: &str) -> Option<&str> {
    if version_id.ends_with("-neoforge") {
        return version_id.strip_suffix("-neoforge");
    }
    if version_id.ends_with("-fabric") {
        return version_id.strip_suffix("-fabric");
    }
    if version_id.ends_with("-quilt") {
        return version_id.strip_suffix("-quilt");
    }
    if version_id.ends_with("-forge") {
        return version_id.strip_suffix("-forge");
    }
    None
}

pub fn required_profile_ids_for_launch(version_id: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    if let Some(b) = loader_base_game_id(version_id) {
        out.push(b.to_string());
    }
    out.push(version_id.to_string());
    out
}

pub fn all_minecraft_profiles_present(
    version_id: &str,
    mc_dir_override: Option<&str>,
) -> Result<bool, String> {
    for id in required_profile_ids_for_launch(version_id) {
        if !paths::is_version_installed(&id, mc_dir_override)? {
            return Ok(false);
        }
        if id.ends_with("-forge") && forge_client_missing(&id, mc_dir_override)? {
            launcher_log::append_line(&format!("{id}: нет пропатченного клиента Forge"));
            return Ok(false);
        }
    }
    Ok(true)
}

fn forge_client_missing(id: &str, mc_dir_override: Option<&str>) -> Result<bool, String> {
    let raw = std::fs::read_to_string(paths::version_json_path(id, mc_dir_override)?).map_err(|e| e.to_string())?;
    let profile: Value = serde_json::from_str(&raw).map_err(|e| e.to_string())?;
    Ok(forge_maven::bootstrap_client_missing(&profile, &paths::version_home_path(id, mc_dir_override)?))
}

pub fn find_manifest_version_url_and_sha(
    manifest: &Value,
    id: &str,
) -> Option<(String, String)> {
    let arr = manifest.get("versions")?.as_array()?;
    for v in arr {
        if v.get("id").and_then(|x| x.as_str()) == Some(id) {
            let url = v.get("url")?.as_str()?.to_string();
            let sha1 = v.get("sha1")?.as_str()?.to_string();
            return Some((url, sha1));
        }
    }
    None
}

pub async fn load_or_fetch_manifest_v2(client: &Client) -> Result<Value, String> {
    let disk_path = paths::launcher_version_manifest_v2_path()?;
    let problem = match crate::launcher::haul::send(client.get(VERSION_MANIFEST_V2_URL)).await? {
        Ok(net) if net.status().is_success() => match net.json::<Value>().await {
            Ok(root) => {
                if let Some(parent) = disk_path.parent() {
                    let _ = std::fs::create_dir_all(parent);
                }
                if let Ok(pretty) = serde_json::to_string_pretty(&root) {
                    let _ = std::fs::write(&disk_path, pretty);
                }
                return Ok(root);
            }
            Err(e) => format!("ответ не прочитался: {e}"),
        },
        Ok(net) => format!("HTTP {}", net.status()),
        Err(e) => e.to_string(),
    };
    launcher_log::append_line(&format!("Список версий Mojang не скачался ({problem}) — беру сохранённый"));
    let raw = std::fs::read_to_string(&disk_path)
        .map_err(|e| format!("Список версий Mojang не скачался ({problem}), сохранённого нет: {e}"))?;
    serde_json::from_str(&raw).map_err(|e| format!("Сохранённый список версий Mojang испорчен: {e}"))
}

static DECLINED_THIS_SESSION: Mutex<Vec<String>> = Mutex::new(Vec::new());

fn declined_this_session(base_version_id: &str) -> bool {
    DECLINED_THIS_SESSION
        .lock()
        .map(|list| list.iter().any(|id| id == base_version_id))
        .unwrap_or(false)
}

pub fn clear_declined_for_base(base_version_id: &str) {
    if let Ok(mut list) = DECLINED_THIS_SESSION.lock() {
        list.retain(|id| id != base_version_id);
    }
}

pub fn record_declined(base_version_id: &str) {
    if let Ok(mut list) = DECLINED_THIS_SESSION.lock() {
        if !list.iter().any(|id| id == base_version_id) {
            list.push(base_version_id.to_string());
        }
    }
}

fn installed_listing_sha_for_base(base_version_id: &str) -> Option<String> {
    let dir = paths::launcher_vanilla_package_cache_dir(base_version_id).ok()?;
    let raw = std::fs::read_to_string(dir.join("mojang_listing_sha1.txt")).ok()?;
    let sha = raw.trim().to_lowercase();
    (!sha.is_empty()).then_some(sha)
}

pub async fn write_launcher_package_sidecar(
    version_id: &str,
    json_bytes: &[u8],
    listing_sha1: &str,
) -> Result<(), String> {
    let dir = paths::launcher_vanilla_package_cache_dir(version_id)?;
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let pretty: Value = serde_json::from_slice(json_bytes).map_err(|e| e.to_string())?;
    let pretty_s = serde_json::to_string_pretty(&pretty).map_err(|e| e.to_string())?;
    std::fs::write(dir.join("package.json"), pretty_s).map_err(|e| e.to_string())?;
    std::fs::write(dir.join("mojang_listing_sha1.txt"), listing_sha1.trim().to_lowercase())
        .map_err(|e| e.to_string())?;
    Ok(())
}

#[derive(Debug)]
pub enum OfficialUpdatePrompt {
    Proceed,
    NeedsChoice {
        base_version_id: String,
        remote_sha1: String,
        local_sha1: Option<String>,
    },
}

pub async fn evaluate_official_update_prompt(
    launch_version_id: &str,
    mc_dir_override: Option<&str>,
    client: &Client,
) -> Result<OfficialUpdatePrompt, String> {
    let base = piston_base_game_id(launch_version_id).to_string();
    let log = |line: String| launcher_log::append_line(&format!("Обновление {base} от Mojang: {line}"));
    if declined_this_session(&base) {
        log("в этой сессии уже ответили «как есть» — запускаю скачанную".into());
        return Ok(OfficialUpdatePrompt::Proceed);
    }
    let manifest = match load_or_fetch_manifest_v2(client).await {
        Ok(m) => m,
        Err(e) => {
            log(format!("проверить не вышло ({e}) — запускаю скачанную"));
            return Ok(OfficialUpdatePrompt::Proceed);
        }
    };
    let Some((_url, remote_sha1)) = find_manifest_version_url_and_sha(&manifest, base.as_str())
    else {
        log("такой версии нет в списке Mojang — проверять нечего".into());
        return Ok(OfficialUpdatePrompt::Proceed);
    };
    let remote_lower = remote_sha1.to_lowercase();
    let json_path = paths::version_json_path(&base, mc_dir_override)?;
    if !json_path.is_file() {
        log(format!("файла {} нет — проверять нечего", json_path.display()));
        return Ok(OfficialUpdatePrompt::Proceed);
    }
    let listing = installed_listing_sha_for_base(&base);
    if listing.as_deref() == Some(remote_lower.as_str()) {
        log(format!("скачанная свежая ({remote_lower})"));
        return Ok(OfficialUpdatePrompt::Proceed);
    }
    let local_lower = match sha1_hex_file(json_path.as_path()) {
        Ok(sha) => sha.to_lowercase(),
        Err(e) => {
            log(format!("не прочитался свой файл ({e}) — запускаю как есть"));
            return Ok(OfficialUpdatePrompt::Proceed);
        }
    };
    if local_lower == remote_lower {
        log(format!("скачанная свежая ({remote_lower})"));
        return Ok(OfficialUpdatePrompt::Proceed);
    }
    log(format!(
        "у Mojang {remote_lower}, у нас {} (файл {local_lower}) — спрашиваю игрока",
        listing.as_deref().unwrap_or("неизвестно")
    ));
    Ok(OfficialUpdatePrompt::NeedsChoice {
        base_version_id: base,
        remote_sha1: remote_lower,
        local_sha1: Some(local_lower),
    })
}
