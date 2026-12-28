use std::thread;
use std::time::{Duration, Instant};

use tauri::AppHandle;

use crate::launcher::retreat::Retreat;
use crate::launcher::{install_control, launcher_log, WindowKeeper};

#[cfg(windows)]
#[path = "windows.rs"]
mod sys;
#[cfg(target_os = "macos")]
#[path = "macos.rs"]
mod sys;
#[cfg(target_os = "linux")]
#[path = "linux.rs"]
mod sys;

const WAIT: Duration = Duration::from_secs(180);
const STEP: Duration = Duration::from_millis(400);
const REGISTERED: Duration = Duration::from_secs(3);
const SETTLE: Duration = Duration::from_millis(900);
const BLIND_WAIT: Duration = Duration::from_secs(25);

pub fn watch(app: &AppHandle, pid: u32, focus: bool, retreat: Retreat) {
    if !focus && !retreat.waits_for_window() {
        return;
    }
    let me = std::process::id();
    let blind = sys::refusal();
    let ours_at_start = blind.is_none() && sys::foreground_pid() == me;
    if focus && ours_at_start {
        sys::allow(pid);
    }
    let app = app.clone();
    thread::spawn(move || {
        if let Some(why) = blind {
            launcher_log::append_line(&format!("Окно игры (PID {pid}): не вижу его — {why}"));
            thread::sleep(BLIND_WAIT);
            retreat.when_game_is_open(&app, pid);
            return;
        }
        let Some(window) = wait_window(pid) else {
            return;
        };
        if focus {
            bring_forward(&app, pid, window, ours_at_start);
        }
        thread::sleep(SETTLE);
        retreat.when_game_is_open(&app, pid);
    });
}

pub fn show_running(app: &AppHandle) {
    let app = app.clone();
    thread::spawn(move || {
        let shown = sys::refusal().is_none()
            && install_control::running_pids()
                .into_iter()
                .rev()
                .find_map(|pid| sys::game_window(pid).map(|window| (pid, window)))
                .is_some_and(|(pid, window)| sys::raise(&app, pid, window));
        if !shown {
            WindowKeeper::reveal(&app);
        }
    });
}

fn wait_window(pid: u32) -> Option<sys::Handle> {
    let started = Instant::now();
    while started.elapsed() < WAIT {
        thread::sleep(STEP);
        if started.elapsed() > REGISTERED && !install_control::is_running(pid) {
            return None;
        }
        if let Some(window) = sys::game_window(pid) {
            return Some(window);
        }
    }
    launcher_log::append_line(&format!("Не нашёл окно игры (PID {pid}) за {} с", WAIT.as_secs()));
    None
}

fn bring_forward(app: &AppHandle, pid: u32, window: sys::Handle, ours_at_start: bool) {
    let me = std::process::id();
    let front = sys::foreground_pid();
    if front == pid {
        launcher_log::append_line(&format!("Окно игры (PID {pid}) само вышло вперёд"));
        return;
    }
    let launcher_hidden = ours_at_start && WindowKeeper::hidden_for_game();
    if front != me && front != 0 && !launcher_hidden {
        launcher_log::append_line(&format!(
            "Окно игры (PID {pid}) появилось, но игрок уже в другой программе — вперёд не вывожу"
        ));
        return;
    }
    let ok = sys::raise(app, pid, window);
    launcher_log::append_line(&if ok {
        format!("Окно игры (PID {pid}) появилось — вывел его вперёд")
    } else {
        format!("Окно игры (PID {pid}) появилось, но система не дала вывести его вперёд")
    });
}
