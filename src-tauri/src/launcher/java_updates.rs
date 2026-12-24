use std::path::PathBuf;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter};

use crate::launcher::{home, install_control, java_runtime, launcher_log, paths};

const EVERY_SECS: u64 = 24 * 3600;
const FIRST_WAIT: Duration = Duration::from_secs(90);
const RETRY_WAIT: Duration = Duration::from_secs(3600);

#[derive(Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct State {
    last_check: u64,
}

fn state_path() -> Result<PathBuf, String> {
    Ok(paths::launcher_settings_dir()?.join("java-updates.json"))
}

fn load_state() -> State {
    state_path()
        .ok()
        .and_then(|p| std::fs::read(p).ok())
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or_default()
}

fn save_state(s: &State) {
    if let (Ok(p), Ok(b)) = (state_path(), serde_json::to_vec_pretty(s)) {
        let _ = std::fs::write(p, b);
    }
}

fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

#[derive(Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct JavaUpdateReport {
    pub updated: Vec<String>,
    pub fresh: Vec<String>,
    pub busy: Vec<String>,
    pub failed: Vec<String>,
}

fn label(vendor: &str, major: u32, intel: bool) -> String {
    format!("{} {major}{}", java_runtime::vendor_name(vendor), if intel { " (Intel)" } else { "" })
}

pub async fn check_all(app: &AppHandle, why: &str) -> JavaUpdateReport {
    let mut report = JavaUpdateReport::default();
    let runtimes = java_runtime::vendor_runtimes();
    launcher_log::append_line(&format!(
        "Обновления Java ({why}): проверяю скачанные лаунчером — {} шт.",
        runtimes.len()
    ));
    for rt in runtimes {
        let name = label(&rt.vendor, rt.major, rt.intel);
        let have = java_runtime::installed_version(&rt.dir).unwrap_or_else(|| "?".into());
        if let Some(pid) = install_control::java_in_use(&rt.dir) {
            launcher_log::append_line(&format!(
                "Обновления Java: {name} ({have}) сейчас в игре (PID {pid}) — проверю, когда игру закроют"
            ));
            report.busy.push(name);
            continue;
        }
        let latest = match java_runtime::latest_checksum(&rt.vendor, rt.major, rt.intel).await {
            Ok(s) => s,
            Err(e) => {
                launcher_log::append_line(&format!("Обновления Java: {name} — не смог спросить у поставщика: {e}"));
                report.failed.push(name);
                continue;
            }
        };
        if java_runtime::installed_checksum(&rt.dir).as_deref() == Some(latest.as_str()) {
            launcher_log::append_line(&format!("Обновления Java: {name} ({have}) — свежая"));
            report.fresh.push(name);
            continue;
        }
        launcher_log::append_line(&format!("Обновления Java: {name} ({have}) — у поставщика новее, скачиваю"));
        match java_runtime::update_vendor_runtime(app, &rt.vendor, rt.major, rt.intel).await {
            Ok(()) => {
                let now_have = java_runtime::installed_version(&rt.dir).unwrap_or_else(|| "?".into());
                launcher_log::append_line(&format!("Обновления Java: {name} обновлена: {have} → {now_have}"));
                report.updated.push(name);
            }
            Err(e) if e == install_control::JAVA_BUSY => {
                launcher_log::append_line(&format!("Обновления Java: {name} — игру запустили, пока качал; заменю позже"));
                report.busy.push(name);
            }
            Err(e) => {
                launcher_log::append_line(&format!("Обновления Java: {name} — не обновилась: {e}"));
                report.failed.push(name);
            }
        }
    }
    if report.busy.is_empty() && report.failed.is_empty() {
        save_state(&State { last_check: now() });
    }
    if !report.updated.is_empty() {
        let _ = app.emit("java-runtimes-changed", ());
    }
    report
}

pub fn start(app: AppHandle) {
    std::thread::spawn(move || {
        std::thread::sleep(FIRST_WAIT);
        loop {
            let auto = home::load_home().map(|h| h.java_auto_update).unwrap_or(true);
            let due = now().saturating_sub(load_state().last_check) >= EVERY_SECS;
            if auto && due {
                tauri::async_runtime::block_on(check_all(&app, "раз в сутки"));
            }
            std::thread::sleep(RETRY_WAIT);
        }
    });
}

#[tauri::command]
pub async fn java_updates_check_now(app: AppHandle) -> JavaUpdateReport {
    check_all(&app, "игрок нажал «Проверить»").await
}
