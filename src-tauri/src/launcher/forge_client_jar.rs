use std::fs;
use std::path::{Path, PathBuf};

use tauri::AppHandle;

use crate::launcher::console_bus;
use crate::launcher::forge_maven;

pub fn forge_short_version(full_forge_id: &str, base_id: &str) -> String {
    let prefix = format!("{base_id}-");
    if full_forge_id.starts_with(&prefix) {
        return full_forge_id[prefix.len()..].to_string();
    }
    full_forge_id
        .find('-')
        .map(|i| full_forge_id[i + 1..].to_string())
        .unwrap_or_else(|| full_forge_id.to_string())
}

fn forge_libraries_root(game_dir: &Path) -> PathBuf {
    game_dir
        .join("libraries")
        .join("net")
        .join("minecraftforge")
        .join("forge")
}

pub fn patched_forge_client_jar_usable(jar: &Path) -> bool {
    jar.is_file() && !should_remove_client_jar_candidate(jar)
}

fn should_remove_client_jar_candidate(jar: &Path) -> bool {
    let Ok(meta) = fs::metadata(jar) else {
        return false;
    };
    if !meta.is_file() {
        return false;
    }
    let len = meta.len();
    if len < 64 * 1024 {
        return true;
    }
    let Ok(f) = fs::File::open(jar) else {
        return true;
    };
    let Ok(mut z) = zip::ZipArchive::new(std::io::BufReader::new(f)) else {
        return true;
    };
    if z.len() < 8 {
        return true;
    }
    let has_mc = z.by_name("net/minecraft/client/Minecraft.class").is_ok()
        || z.by_name("net/minecraft/client/main/Main.class").is_ok();
    !has_mc
}

fn delete_jar_with_retries(jar: &Path) {
    for attempt in 0..12 {
        if !jar.is_file() {
            return;
        }
        #[cfg(windows)]
        {
            let _ = fs::metadata(jar).and_then(|m| {
                let mut perms = m.permissions();
                perms.set_readonly(false);
                fs::set_permissions(jar, perms)
            });
        }
        if fs::remove_file(jar).is_ok() {
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(200));
        let _ = attempt;
    }
}

pub fn try_delete_stale_forge_client_jars_before_launch(game_dir: &Path) {
    let root = forge_libraries_root(game_dir);
    let Ok(rd) = fs::read_dir(&root) else {
        return;
    };
    for ent in rd.flatten() {
        let Ok(ft) = ent.file_type() else {
            continue;
        };
        if !ft.is_dir() {
            continue;
        }
        let name = ent.file_name().to_string_lossy().into_owned();
        let jar = ent.path().join(format!("forge-{name}-client.jar"));
        if should_remove_client_jar_candidate(&jar) {
            delete_jar_with_retries(&jar);
        }
    }
}

pub fn has_ready_forge_client_jar(game_dir: &Path) -> bool {
    let root = forge_libraries_root(game_dir);
    let Ok(rd) = fs::read_dir(&root) else {
        return false;
    };
    for ent in rd.flatten() {
        let Ok(ft) = ent.file_type() else {
            continue;
        };
        if !ft.is_dir() {
            continue;
        }
        let name = ent.file_name().to_string_lossy().into_owned();
        let univ = ent.path().join(format!("forge-{name}-universal.jar"));
        if univ.is_file() {
            return true;
        }
        let jar = ent.path().join(format!("forge-{name}-client.jar"));
        if jar.is_file() && !should_remove_client_jar_candidate(&jar) {
            return true;
        }
    }
    false
}

pub fn discover_forge_full_id_with_usable_client(game_dir: &Path) -> Option<String> {
    let root = forge_libraries_root(game_dir);
    let rd = fs::read_dir(&root).ok()?;
    let mut names: Vec<String> = Vec::new();
    for ent in rd.flatten() {
        let ft = ent.file_type().ok()?;
        if !ft.is_dir() {
            continue;
        }
        names.push(ent.file_name().to_string_lossy().into_owned());
    }
    names.sort();
    names.reverse();
    for name in names {
        let jar = root.join(&name).join(format!("forge-{name}-client.jar"));
        if patched_forge_client_jar_usable(&jar) {
            return Some(name);
        }
    }
    None
}

pub fn patched_forge_client_ready_for_native_launch(game_dir: &Path) -> bool {
    discover_forge_full_id_with_usable_client(game_dir).is_some()
}

pub fn patch_json_with_forge_client_if_missing(json_path: &Path, full_forge_id: &str) -> Result<(), String> {
    let raw = fs::read_to_string(json_path).map_err(|e| e.to_string())?;
    let mut jo: serde_json::Value = serde_json::from_str(&raw).map_err(|e| e.to_string())?;
    forge_maven::reconcile_forge_client_library(&mut jo, full_forge_id);
    let pretty = serde_json::to_string_pretty(&jo).map_err(|e| e.to_string())?;
    fs::write(json_path, pretty).map_err(|e| e.to_string())?;
    Ok(())
}

pub fn patch_json_with_forge_client_if_missing_logged(
    app: &AppHandle,
    json_path: &Path,
    full_forge_id: &str,
) {
    if let Err(e) = patch_json_with_forge_client_if_missing(json_path, full_forge_id) {
        console_bus::push(
            app,
            format!("Forge: не удалось дополнить JSON forge-client: {}", e),
        );
    }
}
