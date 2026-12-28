use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindowBuilder};

use crate::launcher::{install_control, launcher_log, paths};

pub const NOTICE_LABEL: &str = "kid-notice";
const GRACE: Duration = Duration::from_secs(30);
const SAVE_SETTLE: Duration = Duration::from_secs(2);
const MOD_MARGIN: Duration = Duration::from_secs(60);

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct KidRules {
    pub no_network: bool,
    pub only_world: bool,
    pub quiet: bool,
    pub backup: bool,
    pub minutes: u32,
}

impl KidRules {
    pub fn any(&self) -> bool {
        self.no_network || self.only_world || self.quiet || self.backup || self.minutes > 0
    }

    pub fn flags(&self) -> String {
        let mut out = Vec::new();
        if self.no_network {
            out.push("net");
        }
        if self.only_world {
            out.push("world");
        }
        if self.quiet {
            out.push("quiet");
        }
        if self.backup {
            out.push("backup");
        }
        out.join(",")
    }

    pub fn parse(flags: Option<&str>, minutes: Option<&str>) -> Option<Self> {
        let mut rules = Self::default();
        for f in flags.unwrap_or_default().split(',').map(str::trim) {
            match f {
                "net" => rules.no_network = true,
                "world" => rules.only_world = true,
                "quiet" => rules.quiet = true,
                "backup" => rules.backup = true,
                _ => {}
            }
        }
        rules.minutes = minutes.and_then(|m| m.trim().parse().ok()).unwrap_or(0).min(24 * 60);
        rules.any().then_some(rules)
    }

    fn describe(&self) -> String {
        let mut parts = Vec::new();
        if self.no_network {
            parts.push("без сетевой игры".to_string());
        }
        if self.only_world {
            parts.push("только этот мир".to_string());
        }
        if self.quiet {
            parts.push("без лаунчера".to_string());
        }
        if self.backup {
            parts.push("копия мира".to_string());
        }
        if self.minutes > 0 {
            parts.push(format!("{} мин в день", self.minutes));
        }
        parts.join(", ")
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Stop {
    Network,
    WorldLeft,
    TimeUp,
}

impl Stop {
    fn notice(self) -> Option<&'static str> {
        match self {
            Stop::Network => Some("net"),
            Stop::TimeUp => Some("time"),
            Stop::WorldLeft => None,
        }
    }
}

struct Watch {
    pid: u32,
    row_id: String,
    rules: KidRules,
    modded: bool,
    started: Instant,
    leaving_world: AtomicBool,
    stop: Mutex<Option<Stop>>,
    done: AtomicBool,
}

struct Armed {
    row_id: String,
    rules: KidRules,
    world: Option<String>,
    modded: bool,
}

static ARMED: Mutex<Vec<Armed>> = Mutex::new(Vec::new());
static WATCHES: Mutex<Vec<Arc<Watch>>> = Mutex::new(Vec::new());
static COLD_QUIET: AtomicBool = AtomicBool::new(false);

pub fn mark_cold_quiet() {
    COLD_QUIET.store(true, Ordering::SeqCst);
}

pub fn cold_quiet() -> bool {
    COLD_QUIET.load(Ordering::SeqCst)
}

pub fn arm(row_id: &str, rules: &KidRules, world: Option<&str>) {
    if let Ok(mut armed) = ARMED.lock() {
        armed.retain(|a| a.row_id != row_id);
        armed.push(Armed {
            row_id: row_id.to_string(),
            rules: rules.clone(),
            world: world.map(str::trim).filter(|w| !w.is_empty()).map(str::to_string),
            modded: false,
        });
    }
    launcher_log::append_line(&format!("Детский ярлык {row_id}: {}", rules.describe()));
}

pub fn disarm(row_id: &str) {
    if let Ok(mut armed) = ARMED.lock() {
        armed.retain(|a| a.row_id != row_id);
    }
}

fn mod_flags(rules: &KidRules, world: Option<&str>, left: Duration) -> Vec<String> {
    let mut flags = Vec::new();
    if rules.no_network {
        flags.push("net");
    }
    if rules.only_world {
        flags.push("world");
    }
    let mut args = Vec::new();
    if !flags.is_empty() {
        args.push(format!("-Dblau.kid.flags={}", flags.join(",")));
    }
    if let Some(w) = world.filter(|_| rules.only_world) {
        if !w.contains(['\n', '\r']) {
            args.push(format!("-Dblau.kid.world={w}"));
        }
    }
    if rules.minutes > 0 {
        args.push(format!("-Dblau.kid.seconds={}", left.as_secs().max(1)));
    }
    args
}

pub fn mod_args(row_id: &str) -> Vec<String> {
    let Ok(mut armed) = ARMED.lock() else { return Vec::new() };
    let Some(entry) = armed.iter_mut().find(|a| a.row_id == row_id) else { return Vec::new() };
    let left = minutes_left(row_id, entry.rules.minutes);
    let args = mod_flags(&entry.rules, entry.world.as_deref(), left);
    if args.is_empty() {
        return args;
    }
    entry.modded = true;
    launcher_log::append_line(&format!("Детский ярлык {row_id}: правила переданы моду косметики, игра сама объяснит ребёнку"));
    args
}

pub struct LineGuard(Option<Arc<Watch>>);

impl LineGuard {
    pub fn is_kid(&self) -> bool {
        self.0.is_some()
    }

    pub fn on_line(&self, line: &str) {
        let Some(w) = &self.0 else { return };
        if w.done.load(Ordering::SeqCst) {
            return;
        }
        if w.rules.no_network && is_connect_line(line) {
            launcher_log::append_line(&format!("Детский ярлык: игра {} полезла на сервер — закрываю", w.pid));
            stop(w, Stop::Network, false);
            return;
        }
        if w.rules.only_world && !w.modded {
            if line.contains("Stopping server") {
                w.leaving_world.store(true, Ordering::SeqCst);
            } else if w.leaving_world.load(Ordering::SeqCst) && line.contains("All dimensions are saved") {
                launcher_log::append_line(&format!("Детский ярлык: из мира вышли, мир сохранён — закрываю игру {}", w.pid));
                let w = w.clone();
                std::thread::spawn(move || {
                    std::thread::sleep(SAVE_SETTLE);
                    stop(&w, Stop::WorldLeft, true);
                });
            }
        }
    }
}

impl Clone for LineGuard {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}

fn is_connect_line(line: &str) -> bool {
    let Some(at) = line.find("Connecting to ") else {
        return false;
    };
    let rest = line[at + "Connecting to ".len()..].trim_end();
    let Some((host, port)) = rest.rsplit_once(", ") else {
        return false;
    };
    !host.trim().is_empty() && !port.is_empty() && port.bytes().all(|b| b.is_ascii_digit())
}

pub fn attach(row_id: &str, pid: u32) -> LineGuard {
    let armed = ARMED.lock().ok().and_then(|mut armed| {
        let at = armed.iter().position(|a| a.row_id == row_id)?;
        Some(armed.remove(at))
    });
    let Some(Armed { rules, modded, .. }) = armed else {
        return LineGuard(None);
    };
    let watch = Arc::new(Watch {
        pid,
        row_id: row_id.to_string(),
        rules,
        modded,
        started: Instant::now(),
        leaving_world: AtomicBool::new(false),
        stop: Mutex::new(None),
        done: AtomicBool::new(false),
    });
    if let Ok(mut all) = WATCHES.lock() {
        all.push(watch.clone());
    }
    if watch.rules.minutes > 0 {
        let left = minutes_left(row_id, watch.rules.minutes) + if modded { MOD_MARGIN } else { Duration::ZERO };
        launcher_log::append_line(&format!("Детский ярлык: на сегодня осталось {} с игры", left.as_secs()));
        let w = watch.clone();
        std::thread::spawn(move || {
            let until = Instant::now() + left;
            while Instant::now() < until {
                if w.done.load(Ordering::SeqCst) {
                    return;
                }
                std::thread::sleep(Duration::from_secs(1));
            }
            if !w.done.load(Ordering::SeqCst) {
                launcher_log::append_line(&format!("Детский ярлык: время на сегодня вышло — закрываю игру {}", w.pid));
                stop(&w, Stop::TimeUp, true);
            }
        });
    }
    LineGuard(Some(watch))
}

fn stop(w: &Arc<Watch>, why: Stop, graceful: bool) {
    {
        let Ok(mut slot) = w.stop.lock() else { return };
        if slot.is_some() {
            return;
        }
        *slot = Some(why);
    }
    let pid = w.pid;
    if !graceful {
        force_kill(pid);
        return;
    }
    let w = w.clone();
    std::thread::spawn(move || {
        if !ask_to_close(pid) {
            force_kill(pid);
            return;
        }
        let until = Instant::now() + GRACE;
        while Instant::now() < until {
            if w.done.load(Ordering::SeqCst) {
                return;
            }
            std::thread::sleep(Duration::from_millis(500));
        }
        launcher_log::append_line(&format!("Детский ярлык: игра {pid} не закрылась сама — закрываю силой"));
        force_kill(pid);
    });
}

pub struct Finished {
    pub stopped_by_us: bool,
    pub notice_open: bool,
}

pub fn watches(pid: u32) -> bool {
    WATCHES.lock().map_or(true, |all| all.iter().any(|w| w.pid == pid))
}

pub fn finish(app: &AppHandle, pid: u32) -> Finished {
    let watch = WATCHES.lock().ok().and_then(|mut all| {
        let at = all.iter().position(|w| w.pid == pid)?;
        Some(all.remove(at))
    });
    let Some(w) = watch else {
        return Finished { stopped_by_us: false, notice_open: false };
    };
    w.done.store(true, Ordering::SeqCst);
    if w.rules.minutes > 0 {
        add_played(&w.row_id, w.started.elapsed());
    }
    let why = w.stop.lock().ok().and_then(|s| *s);
    let notice_open = why.and_then(Stop::notice).map(|kind| open_notice(app, kind)).unwrap_or(false);
    Finished { stopped_by_us: why.is_some(), notice_open }
}

pub fn time_over(row_id: &str, rules: &KidRules) -> bool {
    rules.minutes > 0 && minutes_left(row_id, rules.minutes).is_zero()
}

pub fn reveal_if_idle(app: &AppHandle) {
    if install_control::games_running() > 0 || app.get_webview_window(NOTICE_LABEL).is_some() {
        return;
    }
    launcher_log::append_line("Детский ярлык: игра не запустилась — показываю лаунчер, пусть взрослый посмотрит");
    crate::launcher::WindowKeeper::reveal(app);
}

pub fn notice_time_over(app: &AppHandle) {
    if !open_notice(app, "over") && cold_quiet() {
        app.exit(0);
    }
}

fn open_notice(app: &AppHandle, kind: &str) -> bool {
    if let Some(w) = app.get_webview_window(NOTICE_LABEL) {
        let _ = w.close();
    }
    let built = WebviewWindowBuilder::new(app, NOTICE_LABEL, WebviewUrl::App(format!("kidnotice?why={kind}").into()))
        .title("BM Launcher")
        .inner_size(460.0, 470.0)
        .resizable(false)
        .decorations(false)
        .always_on_top(true)
        .center()
        .focused(true)
        .disable_drag_drop_handler()
        .background_color(tauri::window::Color(0x16, 0x18, 0x1c, 0xff))
        .data_directory(crate::launcher::webview_dir())
        .build();
    match built {
        Ok(w) => {
            let _ = w.set_zoom(1.2);
            crate::launcher::hide_browser_keys(&w);
            let handle = app.clone();
            w.on_window_event(move |e| {
                if matches!(e, tauri::WindowEvent::Destroyed) && cold_quiet() && install_control::games_running() == 0 {
                    launcher_log::append_line("Детский ярлык: Пиксель попрощался — закрываю лаунчер");
                    handle.exit(0);
                }
            });
            true
        }
        Err(e) => {
            launcher_log::append_line(&format!("Детский ярлык: окно с Пикселем не открылось — {e}"));
            false
        }
    }
}

#[derive(Default, Serialize, Deserialize)]
struct Gate {
    on: bool,
}

fn gate_file() -> Result<PathBuf, String> {
    Ok(paths::launcher_settings_dir()?.join("parent-gate.json"))
}

pub(crate) fn transfer_allowed() -> bool {
    let Ok(path) = gate_file() else { return false };
    let unlocked = match std::fs::read(path) {
        Ok(raw) => serde_json::from_slice::<Gate>(&raw).is_ok_and(|gate| !gate.on),
        Err(error) => error.kind() == std::io::ErrorKind::NotFound,
    };
    unlocked && !cold_quiet()
        && ARMED.lock().is_ok_and(|rows| rows.is_empty())
        && WATCHES.lock().is_ok_and(|rows| rows.is_empty())
}

pub fn gate_on() -> bool {
    gate_file()
        .ok()
        .and_then(|p| std::fs::read_to_string(p).ok())
        .and_then(|raw| serde_json::from_str::<Gate>(&raw).ok())
        .is_some_and(|g| g.on)
}

pub fn set_gate(on: bool) -> Result<(), String> {
    let body = serde_json::to_vec_pretty(&Gate { on }).map_err(|e| e.to_string())?;
    std::fs::write(gate_file()?, body).map_err(|e| e.to_string())?;
    launcher_log::append_line(if on { "Пример на вход в лаунчер: включён" } else { "Пример на вход в лаунчер: выключен" });
    Ok(())
}

#[derive(Default, Serialize, Deserialize)]
struct PlayedToday {
    date: String,
    rows: HashMap<String, u64>,
}

fn played_file() -> Result<PathBuf, String> {
    Ok(paths::launcher_settings_dir()?.join("kid-time.json"))
}

fn today() -> String {
    chrono::Local::now().format("%Y-%m-%d").to_string()
}

fn load_played() -> PlayedToday {
    let loaded: PlayedToday = played_file()
        .ok()
        .and_then(|p| std::fs::read_to_string(p).ok())
        .and_then(|raw| serde_json::from_str(&raw).ok())
        .unwrap_or_default();
    if loaded.date == today() {
        loaded
    } else {
        PlayedToday { date: today(), rows: HashMap::new() }
    }
}

fn minutes_left(row_id: &str, minutes: u32) -> Duration {
    let used = load_played().rows.get(row_id).copied().unwrap_or(0);
    Duration::from_secs((u64::from(minutes) * 60).saturating_sub(used))
}

fn add_played(row_id: &str, spent: Duration) {
    let mut played = load_played();
    *played.rows.entry(row_id.to_string()).or_insert(0) += spent.as_secs();
    let saved = played_file().and_then(|p| {
        std::fs::write(p, serde_json::to_vec_pretty(&played).map_err(|e| e.to_string())?).map_err(|e| e.to_string())
    });
    if let Err(e) = saved {
        launcher_log::append_line(&format!("Детский ярлык: не записал, сколько сыграно — {e}"));
    }
}

#[cfg(windows)]
fn ask_to_close(pid: u32) -> bool {
    use windows_sys::core::BOOL;
    use windows_sys::Win32::Foundation::{HWND, LPARAM};
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        EnumWindows, GetWindowThreadProcessId, IsWindowVisible, PostMessageW, WM_CLOSE,
    };

    struct Search {
        pid: u32,
        hits: u32,
    }

    unsafe extern "system" fn each(hwnd: HWND, lparam: LPARAM) -> BOOL {
        let search = unsafe { &mut *(lparam as *mut Search) };
        let mut owner = 0u32;
        unsafe { GetWindowThreadProcessId(hwnd, &mut owner) };
        if owner == search.pid && unsafe { IsWindowVisible(hwnd) } != 0 {
            unsafe { PostMessageW(hwnd, WM_CLOSE, 0, 0) };
            search.hits += 1;
        }
        1
    }

    let mut search = Search { pid, hits: 0 };
    unsafe { EnumWindows(Some(each), &mut search as *mut Search as LPARAM) };
    search.hits > 0
}

#[cfg(not(windows))]
fn ask_to_close(pid: u32) -> bool {
    std::process::Command::new("kill")
        .args(["-TERM", &pid.to_string()])
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

pub(crate) fn force_kill(pid: u32) {
    #[cfg(windows)]
    let out = {
        use std::os::windows::process::CommandExt;
        std::process::Command::new("taskkill")
            .args(["/PID", &pid.to_string(), "/T", "/F"])
            .creation_flags(0x0800_0000)
            .status()
    };
    #[cfg(not(windows))]
    let out = std::process::Command::new("kill").args(["-KILL", &pid.to_string()]).status();
    if let Err(e) = out {
        launcher_log::append_line(&format!("Детский ярлык: не смог закрыть игру {pid} — {e}"));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn connect_lines() {
        assert!(is_connect_line("[12:00:01] [Render thread/INFO]: Connecting to mc.example.org, 25565"));
        assert!(is_connect_line("[12:00:01] [Server Connector #1/INFO]: Connecting to 127.0.0.1, 25565"));
        assert!(!is_connect_line("[12:00:01] [main/INFO]: Connecting to https://api.modrinth.com"));
        assert!(!is_connect_line("[12:00:01] [Render thread/INFO]: Connecting to Realms"));
    }

    #[test]
    fn mod_gets_rules() {
        let rules = KidRules { no_network: true, only_world: true, quiet: true, backup: true, minutes: 60 };
        let args = mod_flags(&rules, Some("Мой мир"), Duration::from_secs(1500));
        assert_eq!(args, vec!["-Dblau.kid.flags=net,world", "-Dblau.kid.world=Мой мир", "-Dblau.kid.seconds=1500"]);
        let quiet = KidRules { quiet: true, backup: true, ..Default::default() };
        assert!(mod_flags(&quiet, Some("w"), Duration::ZERO).is_empty());
        let timed = KidRules { minutes: 30, ..Default::default() };
        assert_eq!(mod_flags(&timed, Some("w"), Duration::ZERO), vec!["-Dblau.kid.seconds=1"]);
        let net = KidRules { no_network: true, ..Default::default() };
        assert_eq!(mod_flags(&net, Some("w"), Duration::ZERO), vec!["-Dblau.kid.flags=net"]);
    }

    #[test]
    fn flags_round_trip() {
        let rules = KidRules { no_network: true, only_world: true, quiet: false, backup: true, minutes: 60 };
        let back = KidRules::parse(Some(&rules.flags()), Some("60")).unwrap();
        assert_eq!(rules, back);
        assert!(KidRules::parse(Some(""), None).is_none());
    }
}
