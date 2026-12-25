use serde::Serialize;
use tauri::AppHandle;

use super::{journal, registry};
use super::view::JobView;
use crate::launcher::home;
use crate::launcher::launcher_log;
use crate::launcher::window_keeper::WindowKeeper;

#[derive(Serialize)]
pub struct Restored {
    going: usize,
    paused: usize,
}

#[tauri::command]
pub fn jobs_list() -> Vec<JobView> {
    registry::list()
}

#[tauri::command]
pub fn jobs_cancel(id: u64) -> bool {
    registry::cancel(id)
}

#[tauri::command]
pub fn jobs_pause(id: u64) -> bool {
    registry::pause(id, true)
}

#[tauri::command]
pub fn jobs_resume(id: u64) -> bool {
    registry::pause(id, false)
}

#[tauri::command]
pub fn jobs_restore(app: AppHandle) -> Restored {
    WindowKeeper::screen_ready();
    let left = journal::take_left();
    if !left.is_empty() {
        launcher_log::append_line(&format!("Докачка: с прошлого раза осталось {}", left.len()));
    }
    let paused = left.iter().filter(|e| e.paused).count();
    let out = Restored { going: left.len() - paused, paused };
    tauri::async_runtime::spawn_blocking(|| {
        crate::launcher::haul::sweep();
        crate::launcher::pack_stage::sweep();
    });
    for entry in left {
        let app = app.clone();
        tauri::async_runtime::spawn(async move {
            if let Err(e) = registry::restored(entry.paused, entry.task.start(app)).await {
                launcher_log::append_line(&format!("Докачка «{}» не удалась: {e}", entry.title));
            }
        });
    }
    out
}

#[tauri::command]
pub fn launcher_stay() {
    WindowKeeper::screen_ready();
}

#[tauri::command]
pub fn launcher_leave(app: AppHandle, finish: bool) {
    if finish {
        WindowKeeper::finish_downloads_then_quit(&app);
    } else {
        WindowKeeper::quit(&app);
    }
}

#[tauri::command]
pub fn launcher_close_as(app: AppHandle, tray: bool, remember: bool) {
    if remember {
        if let Err(e) = home::remember_closing(tray) {
            launcher_log::append_line(&format!("Окно: не запомнил, как закрываться — {e}"));
        }
    }
    WindowKeeper::close_as_chosen(&app, tray);
}

#[tauri::command]
pub fn jobs_clear(id: Option<u64>) {
    registry::clear(id);
}

#[tauri::command]
pub fn jobs_retry(app: AppHandle, id: u64) -> bool {
    let Some(task) = registry::take_retry(id) else { return false };
    tauri::async_runtime::spawn(async move {
        if let Err(e) = task.start(app).await {
            launcher_log::append_line(&format!("Повтор не удался: {e}"));
        }
    });
    true
}
