use std::sync::atomic::{AtomicBool, AtomicI64, AtomicU64, Ordering};
use std::sync::{Condvar, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use discord_rich_presence::{activity, DiscordIpc, DiscordIpcClient};
use serde::Deserialize;
use serde_json::{json, Value};

use crate::launcher::hidden_accounts;
use crate::launcher::discord::config;
use crate::launcher::discord::server::Place;
use crate::launcher::home::{self, HomePersist};
use crate::launcher::window_keeper::WindowKeeper;
use crate::launcher::{account_store, install_control, launcher_log};

const TICK: Duration = Duration::from_secs(5);
const RECONNECT_EVERY: Duration = Duration::from_secs(10);
const RESEND_EVERY: Duration = Duration::from_secs(60);
const MIN_SEND_GAP: Duration = Duration::from_millis(1500);
const COALESCE: Duration = Duration::from_millis(250);
const WAIT_FOR_TEXTS: Duration = Duration::from_secs(4);
const STUCK_AFTER: Duration = Duration::from_secs(20);
const GOODBYE: Duration = Duration::from_millis(1500);
const MAX_TEXT: usize = 128;
const MAX_BUTTON: usize = 32;

#[derive(Debug, Clone, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct PresenceTexts {
    pub in_launcher: String,
    pub playing: String,
    pub version: String,
    pub nick: String,
    pub server: String,
    pub private_server: String,
    pub download: String,
}

impl Default for PresenceTexts {
    fn default() -> Self {
        Self {
            in_launcher: "В лаунчере".into(),
            playing: "Играет в Minecraft".into(),
            version: "Версия: {version}".into(),
            nick: "Ник: {nick}".into(),
            server: "Играет на {server}".into(),
            private_server: "Играет на сервере".into(),
            download: "Скачать BM Launcher".into(),
        }
    }
}

#[derive(Clone)]
struct PlaySession {
    pid: u32,
    version_id: String,
    player: String,
    hidden: bool,
    started_ms: i64,
    visit: u64,
    place: Option<Place>,
}

struct Shared {
    sessions: Vec<PlaySession>,
    texts: PresenceTexts,
    texts_ready: bool,
    dirty: bool,
}

static SHARED: Mutex<Shared> = Mutex::new(Shared {
    sessions: Vec::new(),
    texts: PresenceTexts {
        in_launcher: String::new(),
        playing: String::new(),
        version: String::new(),
        nick: String::new(),
        server: String::new(),
        private_server: String::new(),
        download: String::new(),
    },
    texts_ready: false,
    dirty: true,
});
static WAKE: Condvar = Condvar::new();
static STARTED: AtomicBool = AtomicBool::new(false);
static GENERATION: AtomicU64 = AtomicU64::new(0);
static BUSY_SINCE_MS: AtomicI64 = AtomicI64::new(0);
static LEAVING: AtomicBool = AtomicBool::new(false);
static CONNECTED: AtomicBool = AtomicBool::new(false);
static LAUNCHER_SINCE_MS: AtomicI64 = AtomicI64::new(0);
static LAST_ACCEPTED: Mutex<Option<Value>> = Mutex::new(None);

fn now_ms() -> i64 {
    chrono::Utc::now().timestamp_millis()
}

fn log(line: &str) {
    launcher_log::append_line(&format!("Discord: {line}"));
}

pub fn start() {
    if STARTED.swap(true, Ordering::SeqCst) {
        return;
    }
    LAUNCHER_SINCE_MS.store(now_ms(), Ordering::SeqCst);
    spawn_worker(GENERATION.load(Ordering::SeqCst));
    thread::Builder::new()
        .name("discord-watchdog".into())
        .spawn(watchdog)
        .ok();
}

fn spawn_worker(generation: u64) {
    let spawned = thread::Builder::new()
        .name("discord-presence".into())
        .spawn(move || worker(generation));
    if let Err(e) = spawned {
        log(&format!("не удалось запустить поток статуса: {e}"));
    }
}

fn watchdog() {
    loop {
        thread::sleep(TICK);
        let since = BUSY_SINCE_MS.load(Ordering::SeqCst);
        if since != 0 && now_ms() - since > STUCK_AFTER.as_millis() as i64 {
            BUSY_SINCE_MS.store(0, Ordering::SeqCst);
            let generation = GENERATION.fetch_add(1, Ordering::SeqCst) + 1;
            log("Discord не отвечает, переподключаюсь");
            mark_dirty();
            spawn_worker(generation);
        }
    }
}

fn mark_dirty() {
    if let Ok(mut s) = SHARED.lock() {
        s.dirty = true;
    }
    WAKE.notify_all();
}

pub fn refresh() {
    mark_dirty();
}

pub fn leave() {
    LEAVING.store(true, Ordering::SeqCst);
    mark_dirty();
    let since = Instant::now();
    while CONNECTED.load(Ordering::SeqCst) && since.elapsed() < GOODBYE {
        thread::sleep(Duration::from_millis(20));
    }
}

pub fn sync_launcher_presence() -> Result<(), String> {
    start();
    refresh();
    Ok(())
}

pub fn set_texts(texts: PresenceTexts) {
    if let Ok(mut s) = SHARED.lock() {
        if s.texts_ready && s.texts == texts {
            return;
        }
        s.texts = texts;
        s.texts_ready = true;
        s.dirty = true;
    }
    WAKE.notify_all();
}

pub fn set_playing_minecraft(pid: u32, version_id: &str, player: &str, hidden: bool) {
    if let Ok(mut s) = SHARED.lock() {
        s.sessions.retain(|x| x.pid != pid);
        s.sessions.push(PlaySession {
            pid,
            version_id: version_id.trim().to_string(),
            player: player.trim().to_string(),
            hidden,
            started_ms: now_ms(),
            visit: 0,
            place: None,
        });
        s.dirty = true;
    }
    WAKE.notify_all();
}

pub fn joined(pid: u32, place: Place) -> Option<u64> {
    let mut s = SHARED.lock().ok()?;
    let session = s.sessions.iter_mut().find(|x| x.pid == pid)?;
    session.visit += 1;
    session.place = Some(place);
    let visit = session.visit;
    s.dirty = true;
    drop(s);
    WAKE.notify_all();
    Some(visit)
}

pub fn left(pid: u32, visit: Option<u64>) {
    if let Ok(mut s) = SHARED.lock() {
        let Some(session) = s.sessions.iter_mut().find(|x| x.pid == pid && visit.is_none_or(|v| v == x.visit)) else { return };
        if session.place.take().is_none() {
            return;
        }
        s.dirty = true;
    }
    WAKE.notify_all();
}

pub fn still_there(pid: u32, visit: u64) -> bool {
    SHARED.lock().is_ok_and(|s| s.sessions.iter().any(|x| x.pid == pid && x.visit == visit && x.place.is_some()))
}

pub fn finish_playing(pid: u32) {
    if let Ok(mut s) = SHARED.lock() {
        s.sessions.retain(|x| x.pid != pid);
        s.dirty = true;
    }
    WAKE.notify_all();
}

fn game_alive(pid: u32) -> bool {
    install_control::is_running(pid) || (cfg!(test) && pid == std::process::id())
}

struct Snapshot {
    session: Option<PlaySession>,
    texts: PresenceTexts,
}

fn wait_for_work(started: Instant, force: bool) -> Option<Snapshot> {
    let mut s = SHARED.lock().ok()?;
    if !s.texts_ready {
        if let Some(left) = WAIT_FOR_TEXTS.checked_sub(started.elapsed()).filter(|d| !d.is_zero()) {
            let _ = WAKE.wait_timeout(s, left.min(TICK));
            return None;
        }
    }
    if !s.dirty && !force {
        s = WAKE.wait_timeout(s, TICK).ok()?.0;
    }
    let before = s.sessions.len();
    s.sessions.retain(|x| game_alive(x.pid));
    if s.sessions.len() != before {
        s.dirty = true;
    }
    let dirty = std::mem::take(&mut s.dirty);
    if !dirty && !force {
        return None;
    }
    let texts = if s.texts_ready { s.texts.clone() } else { PresenceTexts::default() };
    Some(Snapshot { session: s.sessions.last().cloned(), texts })
}

struct Connection {
    client: DiscordIpcClient,
}

impl Connection {
    fn open() -> Result<Self, String> {
        let mut client = DiscordIpcClient::new(config::APPLICATION_ID);
        busy(|| client.connect()).map_err(|e| e.to_string())?;
        CONNECTED.store(true, Ordering::SeqCst);
        Ok(Self { client })
    }

    fn set_activity(&mut self, activity: &Value) -> Result<(), String> {
        let reply = self.exchange(activity)?;
        if reply["evt"].as_str() == Some("ERROR") {
            log(&format!("Discord отклонил статус: {}", reply["data"]["message"].as_str().unwrap_or("?")));
        } else if let Ok(mut last) = LAST_ACCEPTED.lock() {
            *last = Some(activity.clone());
        }
        Ok(())
    }

    fn exchange(&mut self, activity: &Value) -> Result<Value, String> {
        let nonce = format!("bm-{}", now_ms());
        let payload = json!({
            "cmd": "SET_ACTIVITY",
            "args": { "pid": std::process::id(), "activity": activity },
            "nonce": nonce,
        });
        let client = &mut self.client;
        busy(|| -> Result<Value, String> {
            client.send(payload, 1).map_err(|e| e.to_string())?;
            for _ in 0..8 {
                let (op, reply) = client.recv().map_err(|e| e.to_string())?;
                if op == 2 {
                    return Err(format!("Discord закрыл соединение: {reply}"));
                }
                if reply["nonce"].as_str() == Some(nonce.as_str()) {
                    return Ok(reply);
                }
            }
            Err("Discord не ответил на запрос".into())
        })
    }
}

impl Drop for Connection {
    fn drop(&mut self) {
        let _ = self.client.close();
        CONNECTED.store(false, Ordering::SeqCst);
    }
}

fn busy<T>(f: impl FnOnce() -> T) -> T {
    BUSY_SINCE_MS.store(now_ms(), Ordering::SeqCst);
    let out = f();
    BUSY_SINCE_MS.store(0, Ordering::SeqCst);
    out
}

fn worker(generation: u64) {
    let started = Instant::now();
    let mut conn: Option<Connection> = None;
    let mut wanted: Option<Value> = None;
    let mut enabled = false;
    let mut sent: Option<Value> = None;
    let mut sent_at: Option<Instant> = None;
    let mut next_connect = Instant::now();
    let mut said_waiting = false;

    loop {
        let resend_due = sent_at.is_some_and(|t| t.elapsed() >= RESEND_EVERY);
        let reconnect_due = enabled && conn.is_none() && Instant::now() >= next_connect;
        let work = wait_for_work(started, resend_due || reconnect_due);
        if LEAVING.load(Ordering::SeqCst) {
            if let Some(c) = conn.as_mut() {
                match c.exchange(&Value::Null) {
                    Ok(_) => log("статус убран перед выходом"),
                    Err(e) => log(&format!("статус перед выходом не убрался: {e}")),
                }
            }
            return;
        }
        if let Some(snap) = work {
            thread::sleep(COALESCE);
            if let Ok(mut s) = SHARED.lock() {
                s.dirty = false;
            }
            let snap = wait_latest(snap);
            match home::load_home() {
                Ok(home) => {
                    enabled = !home.discord_rich_presence_disabled;
                    wanted = enabled.then(|| build_activity(&home, &snap));
                }
                Err(e) => log(&format!("не прочитал настройки: {e}")),
            }
        }
        if GENERATION.load(Ordering::SeqCst) != generation {
            return;
        }

        if !enabled {
            if conn.take().is_some() {
                log("статус выключен в настройках");
            }
            sent = None;
            sent_at = None;
            continue;
        }

        if conn.is_none() {
            if Instant::now() < next_connect {
                continue;
            }
            match Connection::open() {
                Ok(c) => {
                    log("подключился");
                    said_waiting = false;
                    conn = Some(c);
                    sent = None;
                }
                Err(e) => {
                    if !said_waiting {
                        log(&format!("Discord не запущен или недоступен ({e}), буду пробовать каждые {} с", RECONNECT_EVERY.as_secs()));
                        said_waiting = true;
                    }
                    next_connect = Instant::now() + RECONNECT_EVERY;
                    continue;
                }
            }
            if GENERATION.load(Ordering::SeqCst) != generation {
                return;
            }
        }

        let Some(want) = wanted.clone() else { continue };
        let changed = sent.as_ref() != Some(&want);
        if !changed && !sent_at.is_some_and(|t| t.elapsed() >= RESEND_EVERY) {
            continue;
        }
        if let Some(gap) = sent_at.and_then(|t| MIN_SEND_GAP.checked_sub(t.elapsed())) {
            thread::sleep(gap);
        }
        let Some(c) = conn.as_mut() else { continue };
        let result = c.set_activity(&want);
        if GENERATION.load(Ordering::SeqCst) != generation {
            return;
        }
        match result {
            Ok(()) => {
                sent = Some(want);
                sent_at = Some(Instant::now());
            }
            Err(e) => {
                log(&format!("связь с Discord потеряна ({e}), переподключаюсь"));
                conn = None;
                sent = None;
                sent_at = None;
                next_connect = Instant::now();
                mark_dirty();
            }
        }
    }
}

fn wait_latest(snap: Snapshot) -> Snapshot {
    match SHARED.lock() {
        Ok(s) => Snapshot {
            session: s.sessions.last().cloned(),
            texts: if s.texts_ready { s.texts.clone() } else { snap.texts },
        },
        Err(_) => snap,
    }
}

fn modloader_from_version_id(version_id: &str) -> Option<&'static str> {
    let lower = version_id.to_lowercase();
    if lower.contains("fabric") {
        return Some("Fabric");
    }
    if lower.contains("neoforge") {
        return Some("NeoForge");
    }
    if lower.contains("forge") {
        return Some("Forge");
    }
    if lower.contains("quilt") {
        return Some("Quilt");
    }
    None
}

fn large_for_modloader(ml: &str) -> &'static str {
    match ml {
        "Fabric" => config::LARGE_IMAGE_FABRIC,
        "Forge" => config::LARGE_IMAGE_FORGE,
        "NeoForge" => config::LARGE_IMAGE_NEOFORGE,
        "Quilt" => config::LARGE_IMAGE_QUILT,
        _ => config::LARGE_IMAGE_MINECRAFT,
    }
}

fn small_for_modloader(ml: &str) -> &'static str {
    match ml {
        "Fabric" => config::SMALL_IMAGE_FABRIC,
        "Forge" => config::SMALL_IMAGE_FORGE,
        "NeoForge" => config::SMALL_IMAGE_NEOFORGE,
        "Quilt" => config::SMALL_IMAGE_QUILT,
        _ => config::SMALL_IMAGE_VANILLA,
    }
}

fn clip(s: &str, max: usize) -> Option<String> {
    let s = s.trim();
    if s.chars().count() < 2 {
        return None;
    }
    if s.chars().count() <= max {
        return Some(s.to_string());
    }
    let mut out: String = s.chars().take(max - 1).collect();
    out.push('…');
    Some(out)
}

fn fill(template: &str, key: &str, value: &str) -> String {
    template.replace(&format!("{{{key}}}"), value)
}

fn non_empty(s: Option<&str>) -> Option<&str> {
    s.map(str::trim).filter(|s| !s.is_empty())
}

fn current_nick(home: &HomePersist) -> Option<String> {
    if home.streamer_mode {
        return None;
    }
    if let Some(uuid) = non_empty(home.selected_account.as_deref()) {
        if let Some(acc) = account_store::get(uuid) {
            return non_empty(Some(&acc.name)).map(str::to_string);
        }
    }
    non_empty(home.selected_nick.as_deref()).map(str::to_string)
}

fn guarded(home: &HomePersist, snap: &Snapshot) -> HomePersist {
    let playing = snap.session.as_ref().and_then(|s| non_empty(Some(&s.player)).map(str::to_string));
    let secret = playing.or_else(|| current_nick(home)).is_some_and(|name| hidden_accounts::secret(home, &name));
    HomePersist { streamer_mode: home.streamer_mode || secret, ..home.clone() }
}

fn build_activity(home: &HomePersist, snap: &Snapshot) -> Value {
    let home = &guarded(home, snap);
    match &snap.session {
        Some(s) if s.hidden => Value::Null,
        Some(s) => {
            let nick = non_empty(Some(&s.player))
                .filter(|_| !home.streamer_mode)
                .map(str::to_string)
                .or_else(|| current_nick(home));
            playing_activity(home, &snap.texts, s, nick.as_deref())
        }
        None if WindowKeeper::quits_when_idle() => Value::Null,
        None => launcher_activity(home, &snap.texts, current_nick(home).as_deref()),
    }
}

fn state_line(texts: &PresenceTexts, version: Option<&str>, nick: Option<&str>) -> Option<String> {
    let mut parts = Vec::new();
    if let Some(v) = version {
        parts.push(fill(&texts.version, "version", v));
    }
    if let Some(n) = nick {
        parts.push(fill(&texts.nick, "nick", n));
    }
    clip(&parts.join(" · "), MAX_TEXT)
}

fn finish(
    details: &str,
    state: Option<String>,
    assets: activity::Assets<'_>,
    since_ms: i64,
    texts: &PresenceTexts,
) -> Value {
    let mut act = activity::Activity::new()
        .assets(assets)
        .timestamps(activity::Timestamps::new().start(since_ms));
    let details = clip(details, MAX_TEXT);
    if let Some(d) = details.as_deref() {
        act = act.details(d);
    }
    if let Some(s) = state.as_deref() {
        act = act.state(s);
    }
    let label = clip(&texts.download, MAX_BUTTON).unwrap_or_else(|| PresenceTexts::default().download);
    act = act.buttons(vec![activity::Button::new(label.as_str(), config::DOWNLOAD_URL)]);
    serde_json::to_value(&act).unwrap_or(Value::Null)
}

fn launcher_activity(home: &HomePersist, texts: &PresenceTexts, nick: Option<&str>) -> Value {
    let selected = non_empty(home.selected_version_id.as_deref()).and_then(|row| {
        let prefs = crate::launcher::instance_prefs::InstancePrefsStore::get(row);
        if prefs.discord_hidden {
            return None;
        }
        let copy = crate::launcher::instances::copy_info(row).ok().flatten();
        resolve_selection(row, copy, prefs.custom_name)
    });
    selected_activity(home, texts, nick, selected)
}

fn resolve_selection(row: &str, copy: Option<(String, String)>, custom: Option<String>) -> Option<(String, String)> {
    let internal = |id: &str| id.len() == 17 && id.starts_with('c') && id[1..].bytes().all(|c| c.is_ascii_hexdigit());
    let (source, label) = match copy {
        Some(pair) => pair,
        None if internal(row) => return None,
        None => (row.to_string(), custom.unwrap_or_default()),
    };
    if internal(source.trim()) || source.trim().is_empty() {
        return None;
    }
    let name = if label.trim() == row || label.trim() == source || internal(label.trim()) { String::new() } else { label };
    Some((source, name))
}

fn selected_activity(home: &HomePersist, texts: &PresenceTexts, nick: Option<&str>, selected: Option<(String, String)>) -> Value {
    let version = selected.as_ref().map(|(source, _)| source.trim());
    let game = version.map(|id| crate::launcher::cosmetics_mod::split_version(id).map_or(id, |(base, _)| base));
    let display = game.zip(version).map(|(base, source)| match modloader_from_version_id(source) {
        Some(loader) if base != source => format!("{base} · {loader}"),
        _ => source.to_owned(),
    });
    let details = selected.as_ref().zip(game)
        .filter(|_| home.discord_show_launcher_version && !home.streamer_mode)
        .and_then(|((_, name), base)| {
            let name = name.trim();
            let title = name.strip_suffix(&format!(" ({base})")).unwrap_or(name).trim();
            if title.is_empty() || title == base {
                return None;
            }
            clip(&format!("{} · {title}", texts.in_launcher), MAX_TEXT)
        });
    let state = state_line(
        texts,
        display.as_deref().filter(|_| home.discord_show_launcher_version),
        nick.filter(|_| home.discord_show_launcher_nick),
    );
    let mut assets = activity::Assets::new()
        .large_image(config::LARGE_IMAGE_LAUNCHER)
        .large_text("BM Launcher");
    if home.discord_show_modloader_icons {
        if let Some(ml) = version.and_then(modloader_from_version_id) {
            assets = assets.small_image(small_for_modloader(ml)).small_text(ml);
        }
    }
    let since = LAUNCHER_SINCE_MS.load(Ordering::SeqCst);
    finish(details.as_deref().unwrap_or(&texts.in_launcher), state, assets, if since > 0 { since } else { now_ms() }, texts)
}

fn playing_activity(home: &HomePersist, texts: &PresenceTexts, s: &PlaySession, nick: Option<&str>) -> Value {
    let vid = s.version_id.as_str();
    let state = state_line(
        texts,
        non_empty(Some(vid)).filter(|_| home.discord_show_playing_version),
        nick.filter(|_| home.discord_show_playing_nick),
    );
    let large_text = clip(&format!("Minecraft {vid}"), MAX_TEXT).unwrap_or_else(|| "Minecraft".into());
    let (large, small, small_text) = match modloader_from_version_id(vid).filter(|_| home.discord_show_modloader_icons) {
        Some(ml) => (large_for_modloader(ml), small_for_modloader(ml), ml),
        None => (config::LARGE_IMAGE_MINECRAFT, config::SMALL_IMAGE_VANILLA, "Vanilla"),
    };
    let assets = activity::Assets::new()
        .large_image(large)
        .large_text(large_text.as_str())
        .small_image(small)
        .small_text(small_text);
    let details = match s.place.as_ref().filter(|_| home.discord_show_server && !home.streamer_mode) {
        Some(Place::Named(server)) => fill(&texts.server, "server", server),
        Some(Place::Unnamed) => texts.private_server.clone(),
        None => texts.playing.clone(),
    };
    finish(&details, state, assets, s.started_ms, texts)
}

#[cfg(test)]
mod discord_presence_tests {
    use super::*;

    fn snap(session: Option<PlaySession>) -> Snapshot {
        Snapshot { session, texts: PresenceTexts::default() }
    }

    fn game(version: &str, player: &str) -> PlaySession {
        PlaySession { pid: 1, version_id: version.into(), player: player.into(), hidden: false, started_ms: 1_700_000_000_000, visit: 0, place: None }
    }

    #[test]
    fn launcher_shows_the_pack_and_loader_instead_of_a_copy_id() {
        let row = "c0123456789abcdef";
        let copy = Some(("26.4.1-fabric".into(), "Fabulously Optimized (26.4.1)".into()));
        let selected = resolve_selection(row, copy, None);
        let texts = snap(None).texts;
        let mut home = HomePersist::default();
        let status = selected_activity(&home, &texts, None, selected.clone());
        assert_eq!(status["details"], "В лаунчере · Fabulously Optimized");
        assert_eq!(status["state"], "Версия: 26.4.1 · Fabric");
        assert_eq!(status["assets"]["small_text"], "Fabric");
        assert!(!status.to_string().contains(row));
        home.streamer_mode = true;
        assert_eq!(selected_activity(&home, &texts, None, selected.clone())["details"], "В лаунчере");
        home.streamer_mode = false;
        home.discord_show_launcher_version = false;
        let hidden = selected_activity(&home, &texts, None, selected);
        assert_eq!(hidden["details"], "В лаунчере");
        assert!(hidden["state"].is_null());
        assert!(resolve_selection(row, None, None).is_none());
    }

    #[test]
    fn launcher_status_has_button_and_time() {
        let home = HomePersist { selected_nick: Some("Steve".into()), selected_version_id: Some("1.21.1".into()), ..HomePersist::default() };
        let v = build_activity(&home, &snap(None));
        assert_eq!(v["details"], "В лаунчере");
        assert_eq!(v["state"], "Версия: 1.21.1 · Ник: Steve");
        assert_eq!(v["buttons"][0]["url"], config::DOWNLOAD_URL);
        assert!(v["buttons"][0]["label"].as_str().unwrap().chars().count() <= MAX_BUTTON);
        assert!(v["timestamps"]["start"].as_i64().is_some());
    }

    #[test]
    fn playing_status_uses_the_nick_the_game_was_started_with() {
        let home = HomePersist { selected_nick: Some("Other".into()), ..HomePersist::default() };
        let v = build_activity(&home, &snap(Some(game("1.20.1-fabric-0.15", "Alex"))));
        assert_eq!(v["details"], "Играет в Minecraft");
        assert_eq!(v["state"], "Версия: 1.20.1-fabric-0.15 · Ник: Alex");
        assert_eq!(v["assets"]["small_text"], "Fabric");
        assert_eq!(v["timestamps"]["start"], 1_700_000_000_000i64);
    }

    #[test]
    fn server_is_shown_only_when_asked() {
        let mut g = game("1.21", "Alex");
        g.place = Some(Place::Named("mc.example.org".into()));
        let quiet = HomePersist::default();
        assert!(!quiet.discord_show_server);
        assert_eq!(build_activity(&quiet, &snap(Some(g.clone())))["details"], "Играет в Minecraft");
        let home = HomePersist { discord_show_server: true, ..HomePersist::default() };
        assert_eq!(build_activity(&home, &snap(Some(g.clone())))["details"], "Играет на mc.example.org");
        g.place = Some(Place::Unnamed);
        assert_eq!(build_activity(&home, &snap(Some(g.clone())))["details"], "Играет на сервере");
        g.place = None;
        assert_eq!(build_activity(&home, &snap(Some(g)))["details"], "Играет в Minecraft");
    }

    #[test]
    fn hidden_game_clears_status() {
        let mut g = game("1.21", "Alex");
        g.hidden = true;
        assert!(build_activity(&HomePersist::default(), &snap(Some(g))).is_null());
    }

    #[test]
    fn switches_respect_settings_and_limits() {
        let home = HomePersist {
            selected_nick: Some("Steve".into()),
            selected_version_id: Some("1.21".into()),
            discord_show_launcher_version: false,
            discord_show_launcher_nick: false,
            ..HomePersist::default()
        };
        let v = build_activity(&home, &snap(None));
        assert!(v.get("state").is_none());
        let long = "x".repeat(300);
        assert_eq!(clip(&long, MAX_TEXT).unwrap().chars().count(), MAX_TEXT);
        assert!(clip("a", MAX_TEXT).is_none());
    }

    #[test]
    fn streamer_mode_never_sends_the_nick() {
        let home = HomePersist {
            selected_nick: Some("Steve".into()),
            selected_version_id: Some("1.21".into()),
            streamer_mode: true,
            ..HomePersist::default()
        };
        let v = build_activity(&home, &snap(None));
        assert_eq!(v["state"], "Версия: 1.21");
        let home = HomePersist { discord_show_server: true, ..home };
        let mut g = game("1.21", "Alex");
        g.place = Some(Place::Named("mc.example.org".into()));
        let v = build_activity(&home, &snap(Some(g)));
        assert!(!v.to_string().contains("mc.example.org"));
        assert!(!v.to_string().contains("Alex"));
        assert!(!v.to_string().contains("Steve"));
    }

    #[test]
    fn hidden_account_never_reaches_discord() {
        let home = HomePersist {
            selected_nick: Some("Steve".into()),
            selected_version_id: Some("1.21".into()),
            discord_show_server: true,
            hidden_accounts: vec!["nick:Alex".into()],
            ..HomePersist::default()
        };
        assert!(build_activity(&home, &snap(None)).to_string().contains("Steve"));
        let mut g = game("1.21", "alex");
        g.place = Some(Place::Named("mc.example.org".into()));
        let v = build_activity(&home, &snap(Some(g))).to_string();
        assert!(!v.contains("alex") && !v.contains("Steve") && !v.contains("mc.example.org"));
        let home = HomePersist { hidden_accounts: vec!["nick:Steve".into()], ..home };
        assert!(!build_activity(&home, &snap(None)).to_string().contains("Steve"));
    }

    fn wait_for(what: &str, ok: impl Fn(&Value) -> bool) -> Value {
        let until = Instant::now() + Duration::from_secs(20);
        while Instant::now() < until {
            if let Some(v) = LAST_ACCEPTED.lock().unwrap().clone().filter(|v| ok(v)) {
                return v;
            }
            thread::sleep(Duration::from_millis(200));
        }
        panic!("Discord не принял статус: {what}");
    }

    #[test]
    #[ignore]
    fn discord_live_launcher_game_and_back() {
        let mut probe = Connection::open().expect("Discord не запущен");
        let home = home::load_home().unwrap_or_default();
        let reply = probe.exchange(&build_activity(&home, &snap(None))).expect("нет ответа");
        assert_ne!(reply["evt"], "ERROR", "Discord отклонил статус: {reply}");
        drop(probe);

        start();
        set_texts(PresenceTexts {
            in_launcher: "In the launcher".into(),
            playing: "Playing Minecraft".into(),
            version: "Version: {version}".into(),
            nick: "Nick: {nick}".into(),
            server: "Playing on {server}".into(),
            private_server: "Playing on a server".into(),
            download: "Get BM Launcher".into(),
        });
        let v = wait_for("в лаунчере", |v| v["details"] == "In the launcher");
        println!("в лаунчере: {v}");

        set_playing_minecraft(std::process::id(), "1.21.1-fabric-0.16", "LiveTest", false);
        let v = wait_for("игра", |v| v["details"] == "Playing Minecraft");
        println!("в игре: {v}");
        assert!(v["state"].as_str().unwrap_or_default().contains("LiveTest"));

        finish_playing(std::process::id());
        let v = wait_for("игра закрыта", |v| v["details"] == "In the launcher");
        println!("после игры: {v}");
    }

    #[test]
    fn translated_texts_fill_placeholders() {
        let texts = PresenceTexts {
            in_launcher: "In the launcher".into(),
            playing: "Playing Minecraft".into(),
            version: "Version: {version}".into(),
            nick: "Nick: {nick}".into(),
            server: "Playing on {server}".into(),
            private_server: "Playing on a server".into(),
            download: "Get BM Launcher".into(),
        };
        let home = HomePersist { selected_nick: Some("Steve".into()), selected_version_id: Some("1.21".into()), ..HomePersist::default() };
        let v = build_activity(&home, &Snapshot { session: None, texts });
        assert_eq!(v["details"], "In the launcher");
        assert_eq!(v["state"], "Version: 1.21 · Nick: Steve");
        assert_eq!(v["buttons"][0]["label"], "Get BM Launcher");
    }
}
