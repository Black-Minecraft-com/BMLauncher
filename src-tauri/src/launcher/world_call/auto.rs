use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, MutexGuard};
use std::time::Duration;

use serde::Deserialize;
use tauri::AppHandle;

use super::commands;
use super::lan::Watcher;
use super::panel;
use crate::launcher::install_control;
use crate::launcher::instances;
use crate::launcher::launcher_log;
use crate::launcher::sandbox;
use crate::launcher::world_cloud;

const REST: Duration = Duration::from_secs(1);
const NEAR_EVERY: Duration = Duration::from_secs(3);
const LISTEN: Duration = Duration::from_secs(5);

#[derive(Debug, Clone, Default, Deserialize)]
pub struct Texts {
    pub knock: String,
    pub copied: String,
    pub failed: String,
}

#[derive(Default)]
struct Settings {
    on: bool,
    texts: Texts,
}

static SETTINGS: Mutex<Option<Settings>> = Mutex::new(None);
static DECLINED: Mutex<Option<u16>> = Mutex::new(None);
static STARTED: AtomicBool = AtomicBool::new(false);

fn hold<T>(slot: &'static Mutex<T>) -> MutexGuard<'static, T> {
    slot.lock().unwrap_or_else(|e| e.into_inner())
}

pub fn is_on() -> bool {
    hold(&SETTINGS).as_ref().is_some_and(|s| s.on)
}

pub fn texts() -> Texts {
    hold(&SETTINGS).as_ref().map(|s| s.texts.clone()).unwrap_or_default()
}

pub fn decline(port: Option<u16>) {
    *hold(&DECLINED) = port;
}

#[tauri::command]
pub async fn world_call_auto(app: AppHandle, on: bool, texts: Texts) {
    *hold(&SETTINGS) = Some(Settings { on, texts });
    if !STARTED.swap(true, Ordering::SeqCst) {
        tokio::spawn(watch(app));
        tokio::spawn(greet());
    }
}

fn row_with_open_world() -> Option<String> {
    let rows = instances::library_snapshot().ok()?.rows;
    let mut open = rows.into_iter().map(|r| r.row_id).filter(|id| !install_control::row_idle_quiet(id) && has_open_world(id));
    let found = open.next()?;
    open.next().is_none().then_some(found)
}

fn has_open_world(row_id: &str) -> bool {
    let Some(dir) = instances::existing_game_dir(row_id) else { return false };
    let Ok(worlds) = std::fs::read_dir(dir.join("saves")) else { return false };
    worlds.flatten().any(|w| w.path().join("level.dat").is_file() && world_cloud::in_use(&w.path()))
}

async fn heard_world() -> Option<u16> {
    let watcher = Watcher::open().ok()?;
    let listen = async {
        loop {
            if let Some(port) = watcher.next().await {
                return port;
            }
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
    };
    tokio::time::timeout(LISTEN, listen).await.ok()
}

fn greet_games() {
    for (row_id, dir) in install_control::running_places() {
        if commands::can_host(&row_id) && !sandbox::wanted(&row_id) {
            let _ = panel::say_near(&dir);
        }
    }
}

async fn greet() {
    loop {
        tokio::time::sleep(NEAR_EVERY).await;
        if install_control::game_running() && is_on() && commands::allowed().is_ok() {
            let _ = tokio::task::spawn_blocking(greet_games).await;
        }
    }
}

async fn watch(app: AppHandle) {
    loop {
        tokio::time::sleep(REST).await;
        if !install_control::game_running() {
            decline(None);
            continue;
        }
        if !is_on() || commands::is_hosting() || commands::allowed().is_err() {
            continue;
        }
        let Some(port) = heard_world().await else { continue };
        if *hold(&DECLINED) == Some(port) || !is_on() || commands::is_hosting() {
            continue;
        }
        let row = tokio::task::spawn_blocking(row_with_open_world).await.ok().flatten();
        let Some(row_id) = row else { continue };
        if let Err(e) = commands::begin(app.clone(), &row_id).await {
            launcher_log::append_line(&format!("Мир для друзей: сам не открылся — {e}"));
            decline(Some(port));
        }
    }
}
