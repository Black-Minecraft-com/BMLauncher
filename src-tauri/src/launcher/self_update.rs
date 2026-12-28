use std::sync::Mutex;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use serde_json::Value;
use tauri::{AppHandle, Emitter};
use tauri_plugin_updater::{Update, UpdaterExt};

use crate::launcher::{install_control, launcher_log, paths, solo};

const MANIFEST: &str = "https://b0b0b0.dev/launcher/manifest.json";
const TEST_MANIFEST_FILE: &str = "update-manifest.txt";
const PREFS_FILE: &str = "launcher-updates.json";
const PROGRESS_EVERY: Duration = Duration::from_millis(100);

pub const GAME_RUNNING: &str = "Сначала закрой игру — пока она запущена, лаунчер обновлять нельзя";
const UNSIGNED: &str = "Файл обновления не прошёл проверку подписи — ставить его не буду";
const NETWORK: &str = "Не получилось скачать обновление — проверь интернет";
const FAILED: &str = "Не получилось установить обновление";

const SYSTEM_BUSY: &str = "Сейчас система сама ставит обновления — дождись, пока закончит, и нажми «Установить» ещё раз";

#[cfg(target_os = "linux")]
fn package_manager_busy() -> Option<String> {
    use tauri::utils::{config::BundleType, platform::bundle_type};
    const DEB: &[&str] = &["apt", "apt-get", "dpkg", "aptd", "unattended-upgr"];
    const RPM: &[&str] = &["rpm", "dnf", "dnf5", "yum", "zypper"];
    let busy = match bundle_type() {
        Some(BundleType::Deb) => DEB,
        Some(BundleType::Rpm) => RPM,
        _ => return None,
    };
    std::fs::read_dir("/proc").ok()?.flatten().find_map(|e| {
        let name = e.file_name();
        if !name.to_str()?.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        let comm = std::fs::read_to_string(e.path().join("comm")).ok()?;
        let comm = comm.trim();
        let cmd = std::fs::read(e.path().join("cmdline")).unwrap_or_default();
        if busy.contains(&comm) && !String::from_utf8_lossy(&cmd).contains("unattended-upgrade-shutdown") {
            Some(comm.to_string())
        } else {
            None
        }
    })
}

#[cfg(not(target_os = "linux"))]
fn package_manager_busy() -> Option<String> {
    None
}

fn player_text(e: &tauri_plugin_updater::Error) -> String {
    use tauri_plugin_updater::Error as E;
    match e {
        E::SignedVersionMismatch { .. } | E::MissingSignedVersion | E::Minisign(_) | E::Base64(_) | E::SignatureUtf8(_) => {
            UNSIGNED.into()
        }
        E::Reqwest(_) | E::Network(_) | E::Io(_) => NETWORK.into(),
        _ => FAILED.into(),
    }
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateInfo {
    pub version: String,
    pub required: bool,
    pub notes: Option<String>,
    pub changes: Value,
    pub date: Option<String>,
    pub downloaded: bool,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateState {
    pub current: String,
    pub checked_at: Option<u64>,
    pub checking: bool,
    pub downloading: bool,
    pub error: Option<String>,
    pub update: Option<UpdateInfo>,
    pub games_running: usize,
    pub auto_check: bool,
    pub watch: bool,
    pub every_min: u32,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Prefs {
    auto_check: bool,
    #[serde(default = "yes")]
    watch: bool,
    #[serde(default = "every_default")]
    every_min: u32,
}

const EVERY_DEFAULT: u32 = 10;
const EVERY_MIN: u32 = 5;
const EVERY_MAX: u32 = 24 * 60;

fn yes() -> bool {
    true
}

fn every_default() -> u32 {
    EVERY_DEFAULT
}

impl Default for Prefs {
    fn default() -> Self {
        Self { auto_check: true, watch: true, every_min: EVERY_DEFAULT }
    }
}

fn load_prefs() -> Prefs {
    paths::launcher_settings_dir()
        .ok()
        .and_then(|d| std::fs::read(d.join(PREFS_FILE)).ok())
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or_default()
}

fn save_prefs(p: &Prefs) -> Result<(), String> {
    let path = paths::launcher_settings_dir()?.join(PREFS_FILE);
    let bytes = serde_json::to_vec_pretty(p).map_err(|e| e.to_string())?;
    std::fs::write(path, bytes).map_err(|e| e.to_string())
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct Progress {
    downloaded: u64,
    total: Option<u64>,
}

struct Slot {
    checked_at: Option<u64>,
    checking: bool,
    downloading: bool,
    error: Option<String>,
    info: Option<UpdateInfo>,
    update: Option<Update>,
    bytes: Option<Vec<u8>>,
}

static SLOT: Mutex<Slot> = Mutex::new(Slot {
    checked_at: None,
    checking: false,
    downloading: false,
    error: None,
    info: None,
    update: None,
    bytes: None,
});

fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

fn current(app: &AppHandle) -> String {
    app.package_info().version.to_string()
}

fn snapshot(app: &AppHandle) -> UpdateState {
    let prefs = load_prefs();
    let g = SLOT.lock().unwrap_or_else(|e| e.into_inner());
    UpdateState {
        current: current(app),
        checked_at: g.checked_at,
        checking: g.checking,
        downloading: g.downloading,
        error: g.error.clone(),
        update: g.info.clone(),
        games_running: install_control::games_running(),
        auto_check: prefs.auto_check,
        watch: prefs.watch,
        every_min: prefs.every_min,
    }
}

fn publish(app: &AppHandle) -> UpdateState {
    let s = snapshot(app);
    let _ = app.emit("launcher-update-state", &s);
    s
}

fn endpoint() -> String {
    let custom = paths::launcher_settings_dir()
        .ok()
        .and_then(|d| std::fs::read_to_string(d.join(TEST_MANIFEST_FILE)).ok())
        .map(|s| s.trim().to_string())
        .filter(|s| s.starts_with("https://"));
    match custom {
        Some(url) => {
            launcher_log::append_line(&format!("Обновление лаунчера: беру тестовый манифест {url}"));
            url
        }
        None => MANIFEST.to_string(),
    }
}

fn is_required(current: &str, raw: &Value) -> bool {
    let Some(min) = raw.get("minimum").and_then(|m| m.as_str()) else {
        return false;
    };
    match (semver::Version::parse(current), semver::Version::parse(min.trim())) {
        (Ok(cur), Ok(min)) => cur < min,
        _ => false,
    }
}

async fn fetch(app: &AppHandle) -> Result<Option<Update>, String> {
    let url = endpoint().parse().map_err(|e| format!("Странный адрес манифеста: {e}"))?;
    let mut builder = app.updater_builder().endpoints(vec![url]).map_err(|e| e.to_string())?;
    if solo::is_solo() {
        builder = builder.target(solo::UPDATE_TARGET);
    }
    let updater = builder.build().map_err(|e| e.to_string())?;
    match updater.check().await {
        Err(tauri_plugin_updater::Error::TargetNotFound(target)) => {
            launcher_log::append_line(&format!("Обновление лаунчера: в манифесте пока нет сборки для {target}"));
            Ok(None)
        }
        Err(tauri_plugin_updater::Error::TargetsNotFound(targets)) => {
            launcher_log::append_line(&format!("Обновление лаунчера: в манифесте пока нет сборки для {}", targets.join(" / ")));
            Ok(None)
        }
        r => r.map_err(|e| e.to_string()),
    }
}

pub async fn check(app: &AppHandle, why: &str) -> UpdateState {
    {
        let mut g = SLOT.lock().unwrap_or_else(|e| e.into_inner());
        if g.checking || g.downloading {
            drop(g);
            return snapshot(app);
        }
        g.checking = true;
    }
    publish(app);
    let cur = current(app);
    launcher_log::append_line(&format!("Обновление лаунчера ({why}): проверяю, у нас {cur}"));
    let found = fetch(app).await;
    {
        let mut g = SLOT.lock().unwrap_or_else(|e| e.into_inner());
        g.checking = false;
        g.checked_at = Some(now());
        match found {
            Ok(Some(u)) => {
                let required = is_required(&cur, &u.raw_json);
                launcher_log::append_line(&format!(
                    "Обновление лаунчера: есть {} (у нас {cur}), {}",
                    u.version,
                    if required { "обязательное" } else { "можно отложить" }
                ));
                let same = g.info.as_ref().is_some_and(|i| i.version == u.version);
                if !same {
                    g.bytes = None;
                }
                g.info = Some(UpdateInfo {
                    version: u.version.clone(),
                    required,
                    notes: u.body.clone(),
                    changes: u.raw_json.get("changes").cloned().unwrap_or(Value::Null),
                    date: u.raw_json.get("pub_date").and_then(|d| d.as_str()).map(str::to_string),
                    downloaded: same && g.bytes.is_some(),
                });
                g.update = Some(u);
                g.error = None;
            }
            Ok(None) => {
                launcher_log::append_line(&format!("Обновление лаунчера: {cur} — свежая"));
                g.info = None;
                g.update = None;
                g.bytes = None;
                g.error = None;
            }
            Err(e) => {
                launcher_log::append_line(&format!("Обновление лаунчера: не смог проверить — {e}"));
                g.error = Some(e);
            }
        }
    }
    publish(app)
}

fn due(prefs: &Prefs, checked_at: Option<u64>, at: u64) -> bool {
    prefs.auto_check && prefs.watch && checked_at.is_none_or(|c| at.saturating_sub(c) >= u64::from(prefs.every_min) * 60)
}

pub fn start(app: AppHandle) {
    let on_start = load_prefs().auto_check;
    if !on_start {
        launcher_log::append_line("Обновление лаунчера: игрок выключил проверку при запуске — не проверяю");
    }
    tauri::async_runtime::spawn(async move {
        if on_start {
            check(&app, "запуск лаунчера").await;
        }
        loop {
            tokio::time::sleep(Duration::from_secs(60)).await;
            let checked_at = SLOT.lock().unwrap_or_else(|e| e.into_inner()).checked_at;
            if due(&load_prefs(), checked_at, now()) {
                check(&app, "пока лаунчер открыт").await;
            }
        }
    });
}

async fn download(app: &AppHandle) -> Result<(), String> {
    let update = {
        let mut g = SLOT.lock().unwrap_or_else(|e| e.into_inner());
        if g.bytes.is_some() {
            return Ok(());
        }
        if g.downloading {
            return Err("Обновление уже скачивается".into());
        }
        let Some(u) = g.update.clone() else {
            return Err("Обновлений нет".into());
        };
        g.downloading = true;
        g.error = None;
        u
    };
    publish(app);
    launcher_log::append_line(&format!("Обновление лаунчера: качаю {}", update.version));
    let mut got: u64 = 0;
    let mut last: Option<Instant> = None;
    let app_p = app.clone();
    let result = update
        .download(
            move |chunk, total| {
                got += chunk as u64;
                if last.is_none_or(|t| t.elapsed() >= PROGRESS_EVERY) || total.is_some_and(|t| got >= t) {
                    last = Some(Instant::now());
                    let _ = app_p.emit("launcher-update-progress", Progress { downloaded: got, total });
                }
            },
            || {},
        )
        .await;
    {
        let mut g = SLOT.lock().unwrap_or_else(|e| e.into_inner());
        g.downloading = false;
        match result {
            Ok(bytes) => {
                launcher_log::append_line(&format!("Обновление лаунчера: скачано {} байт", bytes.len()));
                g.bytes = Some(bytes);
                if let Some(i) = g.info.as_mut() {
                    i.downloaded = true;
                }
            }
            Err(err) => {
                launcher_log::append_line(&format!("Обновление лаунчера: не скачалось — {err}"));
                let e = player_text(&err);
                g.error = Some(e.clone());
                drop(g);
                publish(app);
                return Err(e);
            }
        }
    }
    publish(app);
    Ok(())
}

#[tauri::command]
pub fn launcher_update_state(app: AppHandle) -> UpdateState {
    snapshot(&app)
}

#[tauri::command]
pub fn launcher_update_set_auto(app: AppHandle, on: bool) -> Result<UpdateState, String> {
    save_prefs(&Prefs { auto_check: on, ..load_prefs() })?;
    launcher_log::append_line(&format!(
        "Обновление лаунчера: проверка при запуске {}",
        if on { "включена" } else { "выключена" }
    ));
    Ok(publish(&app))
}

#[tauri::command]
pub fn launcher_update_set_watch(app: AppHandle, on: bool, every_min: u32) -> Result<UpdateState, String> {
    let every_min = every_min.clamp(EVERY_MIN, EVERY_MAX);
    save_prefs(&Prefs { watch: on, every_min, ..load_prefs() })?;
    launcher_log::append_line(&format!(
        "Обновление лаунчера: проверка, пока лаунчер открыт, {}",
        if on { format!("каждые {every_min} мин") } else { "выключена".to_string() }
    ));
    Ok(publish(&app))
}

#[tauri::command]
pub async fn launcher_update_check(app: AppHandle) -> UpdateState {
    check(&app, "игрок нажал «Проверить»").await
}

#[tauri::command]
pub async fn launcher_update_download(app: AppHandle) -> Result<(), String> {
    download(&app).await
}

#[tauri::command]
pub async fn launcher_update_install(app: AppHandle) -> Result<(), String> {
    if install_control::game_running() {
        launcher_log::append_line("Обновление лаунчера: игрок нажал «Установить», но игра запущена — не ставлю");
        return Err(GAME_RUNNING.into());
    }
    download(&app).await?;
    if install_control::game_running() {
        return Err(GAME_RUNNING.into());
    }
    let (update, bytes) = {
        let g = SLOT.lock().unwrap_or_else(|e| e.into_inner());
        match (g.update.clone(), g.bytes.clone()) {
            (Some(u), Some(b)) => (u, b),
            _ => return Err("Обновлений нет".into()),
        }
    };
    if let Some(who) = package_manager_busy() {
        launcher_log::append_line(&format!("Обновление лаунчера: не ставлю — система сама ставит пакеты ({who})"));
        return Err(SYSTEM_BUSY.into());
    }
    launcher_log::append_line(&format!(
        "Обновление лаунчера: ставлю {} — лаунчер закроется и откроется уже новым",
        update.version
    ));
    if solo::is_solo() {
        return solo::update(&app, &bytes);
    }
    update.install(bytes).map_err(|e| {
        launcher_log::append_line(&format!("Обновление лаунчера: не поставилось — {e}"));
        player_text(&e)
    })?;
    if cfg!(not(target_os = "windows")) {
        launcher_log::append_line("Обновление лаунчера: поставилось, перезапускаюсь");
        crate::launcher::farewell::restarting();
        app.restart();
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn prefs(auto_check: bool, watch: bool, every_min: u32) -> Prefs {
        Prefs { auto_check, watch, every_min }
    }

    #[test]
    fn checks_only_when_both_switches_are_on() {
        assert!(due(&prefs(true, true, 10), Some(0), 600));
        assert!(!due(&prefs(false, true, 10), Some(0), 600));
        assert!(!due(&prefs(true, false, 10), Some(0), 600));
    }

    #[test]
    fn waits_for_the_chosen_interval() {
        assert!(!due(&prefs(true, true, 10), Some(1000), 1000 + 599));
        assert!(due(&prefs(true, true, 10), Some(1000), 1000 + 600));
        assert!(due(&prefs(true, true, 30), None, 5));
    }

    #[test]
    fn old_prefs_file_turns_watching_on() {
        let p: Prefs = serde_json::from_str(r#"{"autoCheck":false}"#).unwrap();
        assert!(!p.auto_check);
        assert!(p.watch);
        assert_eq!(p.every_min, EVERY_DEFAULT);
    }
}
