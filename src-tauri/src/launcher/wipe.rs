use std::fs;
use std::path::{Path, PathBuf};

use serde::Serialize;

use crate::launcher::{home, install_control, launcher_log, paths};

pub const WIPE_GAME_RUNNING: &str = "Сначала закрой все запущенные игры";
pub const WIPE_UNSAFE: &str = "Папка Minecraft выглядит неподходящей — ничего не удалил";

const MINECRAFT_MARKERS: &[&str] = &["versions", "assets", "libraries", "home"];

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WipeTarget {
    pub path: String,
    pub bytes: u64,
}

fn targets() -> Result<Vec<PathBuf>, String> {
    let h = home::load_home()?;
    let custom = h.minecraft_directory.as_deref().map(str::trim).filter(|s| !s.is_empty()).is_some();
    let mc = paths::resolve_minecraft_data_root(h.minecraft_directory.as_deref())?;
    let java = paths::launcher_java_vers_root()?;
    let app = paths::app_dir()?;
    let looks_unsafe = mc.parent().is_none()
        || app.starts_with(&mc)
        || dirs::home_dir().is_some_and(|home| home == mc)
        || (custom && !MINECRAFT_MARKERS.iter().any(|d| mc.join(d).exists()));
    if looks_unsafe {
        return Err(WIPE_UNSAFE.into());
    }
    Ok(vec![java, mc])
}

fn dir_bytes(p: &Path) -> u64 {
    let Ok(entries) = fs::read_dir(p) else {
        return 0;
    };
    entries
        .flatten()
        .map(|e| match e.file_type() {
            Ok(ft) if ft.is_dir() => dir_bytes(&e.path()),
            Ok(ft) if ft.is_file() => e.metadata().map(|m| m.len()).unwrap_or(0),
            _ => 0,
        })
        .sum()
}

pub fn preview() -> Result<Vec<WipeTarget>, String> {
    Ok(targets()?
        .into_iter()
        .map(|p| WipeTarget {
            bytes: dir_bytes(&p),
            path: p.display().to_string(),
        })
        .collect())
}

pub fn wipe_all(permanent: bool) -> Result<(), String> {
    if install_control::games_running() > 0 {
        return Err(WIPE_GAME_RUNNING.into());
    }
    for p in targets()? {
        if !p.exists() {
            continue;
        }
        if permanent {
            fs::remove_dir_all(&p).map_err(|e| format!("{}: {e}", p.display()))?;
        } else {
            trash::delete(&p).map_err(|e| format!("{}: {e}", p.display()))?;
        }
    }
    let how = if permanent { "безвозвратно" } else { "в корзину" };
    launcher_log::append_line(&format!("Очистка: Java и папка Minecraft удалены {how} по запросу игрока"));
    Ok(())
}
