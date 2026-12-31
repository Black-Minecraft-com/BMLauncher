use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::thread;
use std::time::Instant;

use tauri::{AppHandle, Emitter};

use crate::launcher::console_bus;
use crate::launcher::crash_doctor::{self, CrashWatch};
use crate::launcher::launcher_log;
use crate::launcher::left_games::{self, LeftGame};
use crate::launcher::play_stats;
use crate::launcher::pulse;
use crate::launcher::retreat::Retreat;
use crate::launcher::window_keeper::WindowKeeper;

static RUNNING: Mutex<Vec<Running>> = Mutex::new(Vec::new());

struct Running {
    pid: u32,
    row_id: String,
    version_id: String,
    game_dir: PathBuf,
    java: PathBuf,
    started: u64,
    count_time: bool,
    needs_launcher: bool,
}

pub const ROW_BUSY: &str = "Эта сборка сейчас запущена — закрой игру и попробуй ещё раз";
pub const JAVA_BUSY: &str = "Эта Java сейчас работает в запущенной игре — закрой игру и попробуй ещё раз";

fn same_dir(a: &Path, b: &Path) -> bool {
    match (std::fs::canonicalize(a), std::fs::canonicalize(b)) {
        (Ok(x), Ok(y)) => x == y,
        _ => a == b,
    }
}

fn refuse(what: &str, pid: u32, why: &str) -> String {
    launcher_log::append_line(&format!("Отказ: {what} — занято запущенной игрой (PID {pid})"));
    why.to_string()
}

pub fn row_idle(row_id: &str, what: &str) -> Result<(), String> {
    let dir = crate::launcher::instances::existing_game_dir(row_id);
    let g = RUNNING.lock().map_err(|e| e.to_string())?;
    let hit = g
        .iter()
        .find(|r| r.row_id == row_id || dir.as_deref().is_some_and(|d| same_dir(d, &r.game_dir)));
    match hit {
        Some(r) => Err(refuse(&format!("{what} в «{row_id}»"), r.pid, ROW_BUSY)),
        None => Ok(()),
    }
}

pub fn row_idle_quiet(row_id: &str) -> bool {
    let dir = crate::launcher::instances::existing_game_dir(row_id);
    RUNNING.lock().is_ok_and(|g| !g.iter().any(|r| r.row_id == row_id || dir.as_deref().is_some_and(|d| same_dir(d, &r.game_dir))))
}

pub fn version_idle(version_id: &str, what: &str) -> Result<(), String> {
    let g = RUNNING.lock().map_err(|e| e.to_string())?;
    let uses = |r: &&Running| {
        r.version_id == version_id
            || r.version_id.ends_with(&format!("-{version_id}"))
            || r.version_id.starts_with(&format!("{version_id}-"))
    };
    match g.iter().find(uses) {
        Some(r) => Err(refuse(&format!("{what} версии {version_id}"), r.pid, ROW_BUSY)),
        None => Ok(()),
    }
}

pub fn java_in_use(java_home: &Path) -> Option<u32> {
    let home = std::fs::canonicalize(java_home).unwrap_or_else(|_| java_home.to_path_buf());
    let g = RUNNING.lock().ok()?;
    g.iter()
        .find(|r| {
            let exe = std::fs::canonicalize(&r.java).unwrap_or_else(|_| r.java.clone());
            exe.starts_with(&home)
        })
        .map(|r| r.pid)
}

pub fn java_idle(java_home: &Path, what: &str) -> Result<(), String> {
    match java_in_use(java_home) {
        Some(pid) => Err(refuse(&format!("{what} {}", java_home.display()), pid, JAVA_BUSY)),
        None => Ok(()),
    }
}

pub fn game_running() -> bool {
    games_running() > 0
}

pub fn games_running() -> usize {
    RUNNING.lock().map(|g| g.len()).unwrap_or(0)
}

pub fn running_places() -> Vec<(String, PathBuf)> {
    RUNNING.lock().map(|g| g.iter().map(|r| (r.row_id.clone(), r.game_dir.clone())).collect()).unwrap_or_default()
}

pub fn running_pids() -> Vec<u32> {
    RUNNING.lock().map(|g| g.iter().map(|r| r.pid).collect()).unwrap_or_default()
}

pub fn is_running(pid: u32) -> bool {
    RUNNING.lock().is_ok_and(|g| g.iter().any(|r| r.pid == pid))
}

pub fn running_in(dir: &Path) -> bool {
    RUNNING.lock().is_ok_and(|g| g.iter().any(|r| r.game_dir == dir))
}

fn shares_dir_with_others(pid: u32, dir: &Path) -> bool {
    RUNNING.lock().is_ok_and(|g| g.iter().any(|r| r.pid != pid && r.game_dir == dir))
}

pub fn needs_launcher() -> bool {
    RUNNING.lock().map_or(true, |g| g.iter().any(|r| r.needs_launcher))
}

pub fn adopt(game: &LeftGame) {
    if let Ok(mut g) = RUNNING.lock() {
        g.push(Running {
            pid: game.pid,
            row_id: game.row_id.clone(),
            version_id: game.version_id.clone(),
            game_dir: game.game_dir.clone(),
            java: game.java.clone(),
            started: game.started,
            count_time: game.count_time,
            needs_launcher: false,
        });
    }
}

pub fn leave_games() -> Result<(), String> {
    let g = RUNNING.lock().map_err(|e| e.to_string())?;
    if g.is_empty() {
        return Err("игра уже закрыта".into());
    }
    let mut left = Vec::new();
    for r in g.iter() {
        left.push(LeftGame {
            pid: r.pid,
            born: left_games::born(r.pid).ok_or("не вижу процесс игры")?,
            row_id: r.row_id.clone(),
            version_id: r.version_id.clone(),
            game_dir: r.game_dir.clone(),
            java: r.java.clone(),
            started: r.started,
            count_time: r.count_time,
        });
    }
    left_games::remember(&left)
}

pub fn forget(pid: u32) {
    if let Ok(mut g) = RUNNING.lock() {
        g.retain(|r| r.pid != pid);
    }
}

pub fn cancel_requested() -> bool {
    crate::launcher::jobs::cancelled()
}

pub fn spawn_game_wait_thread(
    app: AppHandle,
    mut child: crate::launcher::sandbox::GameChild,
    watch: CrashWatch,
    version_id: &str,
    player: &str,
    hooks: crate::launcher::instance_launch::GameHooks,
) {
    let stat_key = watch.row_id.clone();
    let (game_dir, version) = (watch.game_dir.clone(), version_id.to_string());
    let whole = !crate::launcher::kid_guard::watches(child.id());
    let pid = child.id();
    play_stats::mark_started(&stat_key);
    pulse::step(pulse::Step::Run);
    let _ = app.emit("play-stats-changed", &stat_key);
    let started = Instant::now();
    WindowKeeper::on_game_started();
    if hooks.while_gaming == Retreat::AtOnce {
        WindowKeeper::step_aside(&app, false);
    }
    crate::launcher::game_focus::watch(&app, pid, hooks.focus_game, hooks.while_gaming);
    if let Ok(mut g) = RUNNING.lock() {
        g.push(Running {
            pid,
            row_id: watch.row_id.clone(),
            version_id: version_id.to_string(),
            game_dir: watch.game_dir.clone(),
            java: watch.java_path.clone(),
            started: left_games::seconds(std::time::SystemTime::now()),
            count_time: hooks.count_time,
            needs_launcher: hooks.post_exit.is_some() || crate::launcher::kid_guard::watches(pid),
        });
    }
    crate::launcher::tray::games_changed(&app);
    let presence_hidden = crate::launcher::instance_prefs::InstancePrefsStore::get(&watch.row_id).discord_hidden;
    crate::launcher::discord::set_playing_minecraft(pid, version_id, player, presence_hidden);
    thread::spawn(move || {
        let status = child.wait();
        let kid = crate::launcher::kid_guard::finish(&app, pid);
        let shared_dir = shares_dir_with_others(pid, &watch.game_dir);
        forget(pid);
        crate::launcher::tray::games_changed(&app);
        if hooks.count_time {
            play_stats::add_session(&stat_key, started.elapsed().as_secs());
        } else {
            play_stats::mark_started(&stat_key);
        }
        let _ = app.emit("play-stats-changed", &stat_key);
        let code = if kid.stopped_by_us { Some(0) } else { status };
        let left = games_running();
        let msg = match code {
            Some(0) => format!("Minecraft «{stat_key}» (PID {pid}) закрыт, ещё запущено игр: {left}."),
            Some(c) => format!("Minecraft «{stat_key}» (PID {pid}) завершился с кодом {c}, ещё запущено игр: {left}."),
            None => format!("Minecraft «{stat_key}» (PID {pid}) остановлен, ещё запущено игр: {left}."),
        };
        crate::launcher::game_log::finish(&stat_key, pid, &msg);
        console_bus::push(&app, msg);
        crate::launcher::discord::finish_playing(pid);
        WindowKeeper::never_lost(&app);
        if let Some(post) = &hooks.post_exit {
            if let Err(e) = post.run(Some(&app)) {
                console_bus::push(&app, e);
            }
        }
        let reported = crash_doctor::inspect(&app, watch, code, shared_dir);
        if reported {
            pulse::step(pulse::Step::Crash);
        }
        if !shared_dir {
            if whole {
                crate::launcher::sync::after_game(&stat_key, &game_dir, &version);
            }
            let closing = hooks.quit_when_game_closed || WindowKeeper::quits_when_idle();
            crate::launcher::world_cloud::game_closed(&app, &stat_key, closing);
        }
        if kid.notice_open && crate::launcher::kid_guard::cold_quiet() && !reported {
            WindowKeeper::on_quiet_game_finished();
            return;
        }
        WindowKeeper::on_game_finished(&app, hooks.quit_when_game_closed, code != Some(0) || reported, reported);
    });
}
