use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Mutex;

use chrono::Utc;
use serde::{Deserialize, Serialize};

use crate::launcher::paths;

#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayStat {
    #[serde(default)]
    pub last_played: i64,
    #[serde(default)]
    pub total_seconds: u64,
}

static LOCK: Mutex<()> = Mutex::new(());

fn stats_path() -> Result<PathBuf, String> {
    Ok(paths::launcher_instances_dir()?.join("play_stats.json"))
}

fn read_map() -> HashMap<String, PlayStat> {
    let Ok(p) = stats_path() else {
        return HashMap::new();
    };
    std::fs::read_to_string(p)
        .ok()
        .and_then(|raw| serde_json::from_str(&raw).ok())
        .unwrap_or_default()
}

fn write_map(map: &HashMap<String, PlayStat>) -> Result<(), String> {
    let p = stats_path()?;
    let tmp = p.with_extension("tmp.json");
    let body = serde_json::to_vec_pretty(map).map_err(|e| e.to_string())?;
    std::fs::write(&tmp, body).map_err(|e| e.to_string())?;
    std::fs::rename(&tmp, &p).map_err(|e| e.to_string())
}

fn update(key: &str, change: impl FnOnce(&mut PlayStat)) {
    if key.is_empty() {
        return;
    }
    let _guard = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut map = read_map();
    change(map.entry(key.to_string()).or_default());
    let _ = write_map(&map);
}

pub fn load_all() -> HashMap<String, PlayStat> {
    let _guard = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    read_map()
}

pub fn mark_started(key: &str) {
    crate::launcher::pulse::played();
    update(key, |s| s.last_played = Utc::now().timestamp());
}

pub fn add_session(key: &str, seconds: u64) {
    update(key, |s| {
        s.total_seconds = s.total_seconds.saturating_add(seconds);
        s.last_played = Utc::now().timestamp();
    });
}
