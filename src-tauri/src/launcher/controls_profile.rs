use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use crate::launcher::game_options::{same_dir, GameOptions};
use crate::launcher::transfer_prefs::TransferPrefs;
use crate::launcher::{install_control, instances, launcher_log, paths};

const BACKUP: &str = "options.txt.bm-controls";

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SavedControls {
    pub from: String,
    pub at: u64,
    pub lines: Vec<(String, String)>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ControlsSummary {
    pub from: String,
    pub at: u64,
    pub sprint: Option<String>,
    pub sneak: Option<String>,
    pub keys: usize,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ControlsState {
    pub saved: Option<ControlsSummary>,
    pub copy_to_new: bool,
}

#[derive(Debug, Clone, Copy, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub enum RowFit {
    Differs,
    Same,
    OldGame,
    NeverPlayed,
    Shared,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RowPlan {
    pub row_id: String,
    pub fit: RowFit,
    pub changes: usize,
}

#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ApplyReport {
    pub changed: usize,
    pub failed: Vec<String>,
}

fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

fn path() -> Result<PathBuf, String> {
    Ok(paths::launcher_settings_dir()?.join("controls.json"))
}

pub fn load() -> Option<SavedControls> {
    let raw = std::fs::read_to_string(path().ok()?).ok()?;
    serde_json::from_str::<SavedControls>(&raw).ok().filter(|s| !s.lines.is_empty())
}

pub fn saved_options() -> Option<GameOptions> {
    load().map(|s| GameOptions::from_lines(s.lines))
}

fn save(saved: &SavedControls) -> Result<(), String> {
    let path = path()?;
    let tmp = path.with_extension("tmp.json");
    std::fs::write(&tmp, serde_json::to_vec_pretty(saved).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
    std::fs::rename(&tmp, &path).map_err(|e| e.to_string())
}

fn summary(saved: &SavedControls) -> ControlsSummary {
    let get = |k: &str| saved.lines.iter().find(|(key, _)| key == k).map(|(_, v)| v.clone());
    ControlsSummary {
        from: saved.from.clone(),
        at: saved.at,
        sprint: get("key_key.sprint"),
        sneak: get("key_key.sneak"),
        keys: saved.lines.len(),
    }
}

pub fn state() -> ControlsState {
    ControlsState { saved: load().as_ref().map(summary), copy_to_new: TransferPrefs::load().copy_controls_to_new }
}

pub fn remember(row_id: &str, label: &str) -> Result<ControlsState, String> {
    let dir = instances::existing_game_dir(row_id).ok_or("Сборка не найдена")?;
    let options = GameOptions::read(&dir).filter(GameOptions::has_controls).ok_or("В этой сборке ещё не настраивали управление — зайди в неё хоть раз")?;
    let lines = options.controls();
    save(&SavedControls { from: label.trim().to_string(), at: now(), lines })?;
    TransferPrefs::update(|p| p.copy_controls_to_new = true)?;
    launcher_log::append_line(&format!("Моё управление: запомнил из сборки {row_id}"));
    Ok(state())
}

pub fn forget() -> Result<ControlsState, String> {
    let p = path()?;
    if p.exists() {
        std::fs::remove_file(&p).map_err(|e| e.to_string())?;
    }
    launcher_log::append_line("Моё управление: забыл");
    Ok(state())
}

fn fit(dir: Option<&Path>, mine: &GameOptions, seen: &[PathBuf]) -> (RowFit, usize) {
    let Some(dir) = dir else { return (RowFit::NeverPlayed, 0) };
    if seen.iter().any(|d| same_dir(d, dir)) {
        return (RowFit::Shared, 0);
    }
    let Some(theirs) = GameOptions::read(dir) else { return (RowFit::NeverPlayed, 0) };
    if theirs.modern_keys().is_some_and(|m| Some(m) != mine.modern_keys()) {
        return (RowFit::OldGame, 0);
    }
    match theirs.differences(mine) {
        0 => (RowFit::Same, 0),
        n => (RowFit::Differs, n),
    }
}

pub fn plan(row_ids: &[String]) -> Result<Vec<RowPlan>, String> {
    let mine = saved_options().ok_or("Сначала запомни своё управление")?;
    let mut seen: Vec<PathBuf> = Vec::new();
    Ok(row_ids
        .iter()
        .map(|row_id| {
            let dir = instances::existing_game_dir(row_id);
            let (fit, changes) = fit(dir.as_deref(), &mine, &seen);
            if let Some(d) = dir {
                seen.push(d);
            }
            RowPlan { row_id: row_id.clone(), fit, changes }
        })
        .collect())
}

pub fn apply_one(dir: &Path, mine: &GameOptions) -> Result<bool, String> {
    let Some(mut theirs) = GameOptions::read(dir) else { return Ok(false) };
    if theirs.modern_keys().is_some_and(|m| Some(m) != mine.modern_keys()) || theirs.differences(mine) == 0 {
        return Ok(false);
    }
    let options = dir.join(crate::launcher::game_options::OPTIONS_FILE);
    std::fs::copy(&options, dir.join(BACKUP)).map_err(|e| format!("не вышло сохранить копию настроек: {e}"))?;
    theirs.take_from(mine, GameOptions::is_control);
    theirs.write(dir)?;
    Ok(true)
}

pub fn apply(row_ids: &[String]) -> Result<ApplyReport, String> {
    if install_control::games_running() > 0 {
        return Err("Пока запущена игра, менять управление нельзя: игра перепишет его, когда закроется. Закрой её и попробуй ещё раз.".into());
    }
    let mine = saved_options().ok_or("Сначала запомни своё управление")?;
    let mut report = ApplyReport::default();
    let mut seen: Vec<PathBuf> = Vec::new();
    for row_id in row_ids {
        let Some(dir) = instances::existing_game_dir(row_id) else { continue };
        if seen.iter().any(|d| same_dir(d, &dir)) {
            continue;
        }
        seen.push(dir.clone());
        match apply_one(&dir, &mine) {
            Ok(true) => report.changed += 1,
            Ok(false) => {}
            Err(e) => {
                launcher_log::append_line(&format!("Моё управление: сборка {row_id} — {e}"));
                report.failed.push(row_id.clone());
            }
        }
    }
    launcher_log::append_line(&format!("Моё управление: поставил в {} сборок, не вышло в {}", report.changed, report.failed.len()));
    Ok(report)
}

#[tauri::command]
pub fn controls_state() -> ControlsState {
    state()
}

#[tauri::command]
pub async fn controls_remember(row_id: String, label: String) -> Result<ControlsState, String> {
    tauri::async_runtime::spawn_blocking(move || remember(&row_id, &label)).await.map_err(|e| e.to_string())?
}

#[tauri::command]
pub fn controls_forget() -> Result<ControlsState, String> {
    forget()
}

#[tauri::command]
pub async fn controls_plan(row_ids: Vec<String>) -> Result<Vec<RowPlan>, String> {
    tauri::async_runtime::spawn_blocking(move || plan(&row_ids)).await.map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn controls_apply(row_ids: Vec<String>) -> Result<ApplyReport, String> {
    for row_id in &row_ids {
        crate::launcher::instance_lock::guard(row_id)?;
    }
    tauri::async_runtime::spawn_blocking(move || apply(&row_ids)).await.map_err(|e| e.to_string())?
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dir(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("bm-controls-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    fn mine() -> GameOptions {
        GameOptions::from_lines(vec![
            ("key_key.sprint".into(), "key.keyboard.left.shift".into()),
            ("key_key.sneak".into(), "key.keyboard.left.control".into()),
            ("mouseSensitivity".into(), "0.4".into()),
        ])
    }

    #[test]
    fn swaps_only_controls_and_keeps_a_copy() {
        let d = dir("swap");
        std::fs::write(
            d.join("options.txt"),
            "version:3953\nkey_key.sprint:key.keyboard.left.control\nkey_key.sneak:key.keyboard.left.shift\nrenderDistance:16\nlang:ru_ru\n",
        )
        .unwrap();
        assert!(apply_one(&d, &mine()).unwrap());
        let after = std::fs::read_to_string(d.join("options.txt")).unwrap();
        let before = std::fs::read_to_string(d.join(BACKUP)).unwrap();
        let _ = std::fs::remove_dir_all(&d);
        assert!(after.contains("key_key.sprint:key.keyboard.left.shift"));
        assert!(after.contains("key_key.sneak:key.keyboard.left.control"));
        assert!(after.contains("renderDistance:16"));
        assert!(after.contains("lang:ru_ru"));
        assert!(after.contains("version:3953"));
        assert!(before.contains("key_key.sprint:key.keyboard.left.control"));
    }

    #[test]
    fn leaves_old_games_with_number_keys_alone() {
        let d = dir("old");
        std::fs::write(d.join("options.txt"), "version:1343\nkey_key.sprint:29\nkey_key.sneak:42\n").unwrap();
        let (f, _) = fit(Some(&d), &mine(), &[]);
        let changed = apply_one(&d, &mine()).unwrap();
        let after = std::fs::read_to_string(d.join("options.txt")).unwrap();
        let _ = std::fs::remove_dir_all(&d);
        assert_eq!(f, RowFit::OldGame);
        assert!(!changed);
        assert!(after.contains("key_key.sprint:29"));
    }

    #[test]
    fn same_controls_need_nothing() {
        let d = dir("same");
        std::fs::write(
            d.join("options.txt"),
            "key_key.sprint:key.keyboard.left.shift\nkey_key.sneak:key.keyboard.left.control\nmouseSensitivity:0.4\n",
        )
        .unwrap();
        let (f, n) = fit(Some(&d), &mine(), &[]);
        let changed = apply_one(&d, &mine()).unwrap();
        let _ = std::fs::remove_dir_all(&d);
        assert_eq!((f, n), (RowFit::Same, 0));
        assert!(!changed);
    }

    #[test]
    fn never_played_is_left_for_first_launch() {
        let d = dir("never");
        let (f, _) = fit(Some(&d), &mine(), &[]);
        let _ = std::fs::remove_dir_all(&d);
        assert_eq!(f, RowFit::NeverPlayed);
    }
}
