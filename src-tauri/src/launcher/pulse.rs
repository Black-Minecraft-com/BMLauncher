use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use chrono::{Datelike, Days, FixedOffset, NaiveDate, Utc};
use serde::{Deserialize, Serialize};

use crate::launcher::jobs;
use crate::launcher::net::{self, Service};
use crate::launcher::paths;

const URL: &str = "https://playbm.app/stats/ping";
const FIRST_WAIT: Duration = Duration::from_secs(60);
const EVERY: Duration = Duration::from_secs(3600);
const LIVE_EVERY: Duration = Duration::from_secs(300);
const TIMEOUT: Duration = Duration::from_secs(15);

static LOCK: Mutex<()> = Mutex::new(());
static PLAY_BUSY: AtomicBool = AtomicBool::new(false);
static STEP_BUSY: AtomicBool = AtomicBool::new(false);

fn yes() -> bool {
    true
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Step {
    Start,
    Account,
    Game,
    Press,
    Run,
    Fail,
    Crash,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Pulse {
    #[serde(default = "yes")]
    enabled: bool,
    #[serde(default)]
    fresh: bool,
    #[serde(default)]
    installed: Option<NaiveDate>,
    #[serde(default)]
    opened: Option<NaiveDate>,
    #[serde(default)]
    played: Option<NaiveDate>,
    #[serde(default)]
    back: bool,
    #[serde(default)]
    seen: Option<String>,
    #[serde(default)]
    newcomer: bool,
    #[serde(default)]
    steps: BTreeMap<Step, bool>,
}

impl Default for Pulse {
    fn default() -> Self {
        Self {
            enabled: true,
            fresh: false,
            installed: None,
            opened: None,
            played: None,
            back: false,
            seen: None,
            newcomer: false,
            steps: BTreeMap::new(),
        }
    }
}

#[derive(Debug, Default, PartialEq, Serialize)]
struct Mark {
    version: &'static str,
    os: &'static str,
    open: bool,
    fresh: bool,
    week: bool,
    play: bool,
    live: bool,
    updated: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    back: Option<NaiveDate>,
    #[serde(skip_serializing_if = "Option::is_none")]
    step: Option<Step>,
}

impl Mark {
    fn new() -> Self {
        Self { version: env!("CARGO_PKG_VERSION"), os: std::env::consts::OS, ..Self::default() }
    }
}

fn monday(day: NaiveDate) -> NaiveDate {
    day - Days::new(u64::from(day.weekday().num_days_from_monday()))
}

fn today() -> NaiveDate {
    let moscow = FixedOffset::east_opt(3 * 3600).expect("offset");
    Utc::now().with_timezone(&moscow).date_naive()
}

impl Pulse {
    fn path() -> Result<PathBuf, String> {
        Ok(paths::launcher_settings_dir()?.join("pulse.json"))
    }

    fn load() -> Self {
        Self::path()
            .ok()
            .and_then(|p| std::fs::read_to_string(p).ok())
            .and_then(|raw| serde_json::from_str(&raw).ok())
            .unwrap_or_default()
    }

    fn save(&self) -> Result<(), String> {
        let path = Self::path()?;
        let tmp = path.with_extension("tmp.json");
        let body = serde_json::to_vec_pretty(self).map_err(|e| e.to_string())?;
        std::fs::write(&tmp, body).map_err(|e| e.to_string())?;
        std::fs::rename(&tmp, &path).map_err(|e| e.to_string())
    }

    fn update(change: impl FnOnce(&mut Self)) -> Result<Self, String> {
        let _guard = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut pulse = Self::load();
        change(&mut pulse);
        pulse.save()?;
        Ok(pulse)
    }

    fn open_mark(&self, today: NaiveDate) -> Option<Mark> {
        if !self.enabled {
            return None;
        }
        let updated = !self.fresh && self.seen.as_deref() != Some(env!("CARGO_PKG_VERSION"));
        if self.opened.is_some_and(|d| d >= today) {
            return updated.then(|| Mark { updated, ..Mark::new() });
        }
        let age = self.installed.map(|d| (today - d).num_days()).unwrap_or(0);
        Some(Mark {
            open: true,
            fresh: self.fresh,
            week: self.opened.is_none_or(|d| monday(d) < monday(today)),
            back: self.installed.filter(|_| !self.back && (7..14).contains(&age)).map(monday),
            updated,
            ..Mark::new()
        })
    }

    fn play_mark(&self, today: NaiveDate) -> Option<Mark> {
        if !self.enabled || self.played.is_some_and(|d| d >= today) {
            return None;
        }
        Some(Mark { play: true, ..Mark::new() })
    }

    fn live_mark(&self, games: usize) -> Option<Mark> {
        (self.enabled && games > 0).then(|| Mark { live: true, ..Mark::new() })
    }

    fn reach(&mut self, step: Step) -> bool {
        if !self.newcomer || !self.enabled || self.steps.contains_key(&step) {
            return false;
        }
        self.steps.insert(step, false);
        true
    }

    fn step_mark(&self) -> Option<Mark> {
        if !self.enabled {
            return None;
        }
        let (step, _) = self.steps.iter().find(|(_, sent)| !**sent)?;
        Some(Mark { step: Some(*step), ..Mark::new() })
    }

    fn opened_on(&mut self, today: NaiveDate, mark: &Mark) {
        self.seen = Some(mark.version.to_string());
        if !mark.open {
            return;
        }
        self.opened = Some(today);
        if mark.fresh {
            self.fresh = false;
            self.installed = Some(today);
        }
        if mark.back.is_some() {
            self.back = true;
        }
    }
}

async fn send(mark: &Mark) -> bool {
    if cfg!(debug_assertions) {
        return false;
    }
    let client = net::client_builder_as(Service::Minecraft, concat!("bm-launcher/", env!("CARGO_PKG_VERSION")))
        .and_then(|b| b.timeout(TIMEOUT).build().map_err(|e| e.to_string()));
    let Ok(client) = client else { return false };
    matches!(client.post(URL).json(mark).send().await, Ok(r) if r.status().is_success())
}

async fn send_steps() {
    if STEP_BUSY.swap(true, Ordering::SeqCst) {
        return;
    }
    while let Some(mark) = Pulse::load().step_mark() {
        if !send(&mark).await {
            break;
        }
        let saved = Pulse::update(|p| {
            if let Some(step) = mark.step {
                p.steps.insert(step, true);
            }
        });
        if saved.is_err() {
            break;
        }
    }
    STEP_BUSY.store(false, Ordering::SeqCst);
}

pub fn step(step: Step) {
    if !Pulse::load().reach(step) {
        return;
    }
    if Pulse::update(|p| {
        p.reach(step);
    })
    .is_ok()
    {
        tauri::async_runtime::spawn(send_steps());
    }
}

pub fn built<T>(result: &Result<T, String>) {
    match result {
        Ok(_) => step(Step::Game),
        Err(e) => failed(e),
    }
}

pub fn failed(error: &str) {
    if !error.contains(jobs::CANCELLED) {
        step(Step::Fail);
    }
}

async fn tick() {
    send_steps().await;
    let day = today();
    let Some(mark) = Pulse::load().open_mark(day) else { return };
    if send(&mark).await {
        let _ = Pulse::update(|p| p.opened_on(day, &mark));
    }
}

async fn live_tick() {
    if let Some(mark) = Pulse::load().live_mark(crate::launcher::install_control::games_running()) {
        send(&mark).await;
    }
}

fn first_run() -> bool {
    let Ok(dir) = paths::launcher_settings_dir() else { return false };
    std::fs::read_dir(dir).is_ok_and(|mut files| files.next().is_none())
}

pub fn start() {
    if first_run() {
        let _ = Pulse::update(|p| {
            p.fresh = true;
            p.newcomer = true;
        });
        step(Step::Start);
    }
    std::thread::spawn(|| {
        std::thread::sleep(FIRST_WAIT);
        loop {
            tauri::async_runtime::block_on(tick());
            std::thread::sleep(EVERY);
        }
    });
    std::thread::spawn(|| {
        let mut next = Instant::now() + LIVE_EVERY;
        loop {
            std::thread::sleep(next.saturating_duration_since(Instant::now()));
            tauri::async_runtime::block_on(live_tick());
            next = (next + LIVE_EVERY).max(Instant::now());
        }
    });
}

pub fn played() {
    if PLAY_BUSY.swap(true, Ordering::SeqCst) {
        return;
    }
    tauri::async_runtime::spawn(async {
        let day = today();
        if let Some(mark) = Pulse::load().play_mark(day) {
            if send(&mark).await {
                let _ = Pulse::update(|p| p.played = Some(day));
            }
        }
        PLAY_BUSY.store(false, Ordering::SeqCst);
    });
}

#[tauri::command]
pub fn pulse_enabled() -> bool {
    Pulse::load().enabled
}

#[tauri::command]
pub fn pulse_set_enabled(enabled: bool) -> Result<bool, String> {
    Pulse::update(|p| p.enabled = enabled).map(|p| p.enabled)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn day(text: &str) -> NaiveDate {
        text.parse().unwrap()
    }

    #[test]
    fn live_is_sent_only_while_playing_and_allowed() {
        let on = Pulse::default();
        assert!(on.live_mark(0).is_none());
        assert_eq!(on.live_mark(2), Some(Mark { live: true, ..Mark::new() }));
        let off = Pulse { enabled: false, ..Pulse::default() };
        assert!(off.live_mark(1).is_none());
    }

    #[test]
    fn newcomer_steps_are_sent_once_each() {
        let mut p = Pulse { newcomer: true, ..Pulse::default() };
        assert!(p.reach(Step::Start) && !p.reach(Step::Start));
        assert!(p.reach(Step::Press));
        assert_eq!(p.step_mark().unwrap().step, Some(Step::Start));
        p.steps.insert(Step::Start, true);
        assert_eq!(p.step_mark().unwrap().step, Some(Step::Press));
        p.steps.insert(Step::Press, true);
        assert!(p.step_mark().is_none() && !p.reach(Step::Press));
        let back: Pulse = serde_json::from_str(&serde_json::to_string(&p).unwrap()).unwrap();
        assert_eq!(back.steps, p.steps);
        assert_eq!(serde_json::to_value(Step::Account).unwrap(), "account");
    }

    #[test]
    fn old_players_and_switched_off_send_no_steps() {
        assert!(!Pulse::default().reach(Step::Start));
        let mut off = Pulse { newcomer: true, enabled: false, ..Pulse::default() };
        assert!(!off.reach(Step::Start) && off.step_mark().is_none());
    }

    #[test]
    fn new_install_is_counted_once() {
        let mut p = Pulse { fresh: true, ..Pulse::default() };
        let mark = p.open_mark(day("2026-12-20")).unwrap();
        assert!(mark.open && mark.fresh && mark.week && mark.back.is_none());
        p.opened_on(day("2026-12-20"), &mark);
        assert!(p.open_mark(day("2026-12-20")).is_none());
        let next = p.open_mark(day("2026-12-21")).unwrap();
        assert!(!next.fresh && next.week);
        p.opened_on(day("2026-12-21"), &next);
        assert!(!p.open_mark(day("2026-12-22")).unwrap().week);
    }

    #[test]
    fn return_after_week_is_counted_once() {
        let mut p = Pulse { installed: Some(day("2026-12-09")), opened: Some(day("2026-12-09")), ..Pulse::default() };
        assert!(p.open_mark(day("2026-12-15")).unwrap().back.is_none());
        let mark = p.open_mark(day("2026-12-16")).unwrap();
        assert_eq!(mark.back, Some(day("2026-12-07")));
        assert!(p.open_mark(day("2026-12-23")).unwrap().back.is_none());
        p.opened_on(day("2026-12-16"), &mark);
        assert!(p.open_mark(day("2026-12-17")).unwrap().back.is_none());
    }

    #[test]
    fn old_player_is_not_a_new_install() {
        let mark = Pulse::default().open_mark(day("2026-12-20")).unwrap();
        assert!(!mark.fresh && mark.back.is_none());
    }

    #[test]
    fn switched_off_sends_nothing() {
        let p = Pulse { enabled: false, fresh: true, ..Pulse::default() };
        assert!(p.open_mark(day("2026-12-20")).is_none());
        assert!(p.play_mark(day("2026-12-20")).is_none());
    }

    #[test]
    fn mark_has_nothing_personal() {
        let json = serde_json::to_value(Mark::new()).unwrap();
        let mut keys: Vec<_> = json.as_object().unwrap().keys().cloned().collect();
        keys.sort();
        assert_eq!(keys, ["fresh", "live", "open", "os", "play", "updated", "version", "week"]);
    }

    #[test]
    fn update_is_counted_once_per_version() {
        let mut p = Pulse { opened: Some(day("2026-12-19")), seen: Some("0.0.1".into()), ..Pulse::default() };
        let mark = p.open_mark(day("2026-12-20")).unwrap();
        assert!(mark.open && mark.updated && !mark.fresh);
        p.opened_on(day("2026-12-20"), &mark);
        assert!(!p.open_mark(day("2026-12-21")).unwrap().updated);
    }

    #[test]
    fn update_on_a_day_already_counted_is_not_a_second_open() {
        let mut p = Pulse { opened: Some(day("2026-12-20")), seen: Some("0.0.1".into()), ..Pulse::default() };
        let mark = p.open_mark(day("2026-12-20")).unwrap();
        assert!(mark.updated && !mark.open && !mark.week);
        p.opened_on(day("2026-12-20"), &mark);
        assert!(p.open_mark(day("2026-12-20")).is_none());
        assert_eq!(p.opened, Some(day("2026-12-20")));
    }

    #[test]
    fn new_install_is_not_an_update() {
        let mut p = Pulse { fresh: true, ..Pulse::default() };
        let mark = p.open_mark(day("2026-12-20")).unwrap();
        assert!(mark.fresh && !mark.updated);
        p.opened_on(day("2026-12-20"), &mark);
        assert!(!p.open_mark(day("2026-12-21")).unwrap().updated);
    }
}
