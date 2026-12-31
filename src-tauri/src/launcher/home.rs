use std::collections::{BTreeMap, HashMap};
use std::path::Path;

use crate::launcher::hidden_accounts;
use crate::launcher::haul::gate;
use crate::launcher::nick_gen;
use crate::launcher::paths;
use crate::launcher::retreat::Retreat;
use serde::{Deserialize, Serialize};

const JAVA_FOR: &str = "javaFor.";

#[inline]
fn default_true() -> bool {
    true
}

fn parse_bool_prop_default_true(map: &HashMap<String, String>, key: &str) -> bool {
    match map.get(key).map(|s| s.trim()) {
        None => true,
        Some(v)
            if v.eq_ignore_ascii_case("false") || v == "0" || v.eq_ignore_ascii_case("no") =>
        {
            false
        }
        Some(_) => true,
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HomePersist {
    pub nicks: Vec<String>,
    pub selected_nick: Option<String>,
    pub selected_version_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub minecraft_directory: Option<String>,
    #[serde(default)]
    pub use_custom_java: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub custom_java_executable: Option<String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub java_by_major: BTreeMap<u32, String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub java_vendor: Option<String>,
    #[serde(default)]
    pub discord_rich_presence_disabled: bool,
    #[serde(default)]
    pub discord_ask: bool,
    #[serde(default = "default_true")]
    pub discord_show_launcher_version: bool,
    #[serde(default = "default_true")]
    pub discord_show_launcher_nick: bool,
    #[serde(default = "default_true")]
    pub discord_show_playing_version: bool,
    #[serde(default = "default_true")]
    pub discord_show_playing_nick: bool,
    #[serde(default)]
    pub discord_show_server: bool,
    #[serde(default = "default_true")]
    pub discord_show_modloader_icons: bool,
    #[serde(default)]
    pub versions_show_releases_only: bool,
    #[serde(default)]
    pub versions_hide_mod_loaders: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub memory_mb: Option<u32>,
    #[serde(default)]
    pub selected_account: Option<String>,
    #[serde(default)]
    pub close_to_tray: bool,
    #[serde(default)]
    pub close_chosen: bool,
    #[serde(default)]
    pub while_gaming: Retreat,
    #[serde(default = "default_true")]
    pub focus_game: bool,
    #[serde(default = "default_true")]
    pub gpu_high_performance: bool,
    #[serde(default = "default_true")]
    pub java_auto_update: bool,
    #[serde(default)]
    pub quit_when_game_closed: bool,
    #[serde(default = "default_true")]
    pub instance_accounts: bool,
    #[serde(default = "default_true")]
    pub launch_after_install: bool,
    #[serde(default = "default_true")]
    pub delete_wait: bool,
    #[serde(default)]
    pub streamer_mode: bool,
    #[serde(default)]
    pub hidden_accounts: Vec<String>,
    #[serde(default)]
    pub hide_bm_badge: bool,
    #[serde(default)]
    pub proxy: crate::launcher::net::ProxyPrefs,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub user_agent: Option<String>,
    #[serde(default)]
    pub user_agent_off: Vec<String>,
    #[serde(default)]
    pub open_logs_on_launch: bool,
    #[serde(default = "default_downloads")]
    pub download_limit: u32,
    #[serde(default = "default_writes")]
    pub write_limit: u32,
    #[serde(default)]
    pub speed_limit: u32,
}

fn default_downloads() -> u32 {
    gate::DOWNLOADS
}

fn default_writes() -> u32 {
    gate::WRITES
}

fn number(map: &HashMap<String, String>, key: &str, usual: u32, from: u32, to: u32) -> u32 {
    map.get(key).and_then(|s| s.trim().parse::<u32>().ok()).map_or(usual, |n| n.clamp(from, to))
}

impl Default for HomePersist {
    fn default() -> Self {
        Self {
            nicks: Vec::new(),
            selected_nick: None,
            selected_version_id: None,
            minecraft_directory: None,
            use_custom_java: false,
            custom_java_executable: None,
            java_by_major: BTreeMap::new(),
            java_vendor: None,
            discord_rich_presence_disabled: false,
            discord_ask: false,
            discord_show_launcher_version: true,
            discord_show_launcher_nick: true,
            discord_show_playing_version: true,
            discord_show_playing_nick: true,
            discord_show_server: false,
            discord_show_modloader_icons: true,
            versions_show_releases_only: false,
            versions_hide_mod_loaders: false,
            memory_mb: None,
            selected_account: None,
            close_to_tray: false,
            close_chosen: false,
            while_gaming: Retreat::default(),
            focus_game: true,
            gpu_high_performance: true,
            java_auto_update: true,
            quit_when_game_closed: false,
            instance_accounts: true,
            launch_after_install: true,
            delete_wait: true,
            streamer_mode: false,
            hidden_accounts: Vec::new(),
            hide_bm_badge: false,
            proxy: crate::launcher::net::ProxyPrefs::default(),
            user_agent: None,
            user_agent_off: Vec::new(),
            open_logs_on_launch: false,
            download_limit: gate::DOWNLOADS,
            write_limit: gate::WRITES,
            speed_limit: 0,
        }
    }
}

fn escape_prop_value(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '=' => out.push_str("\\="),
            _ => out.push(ch),
        }
    }
    out
}

fn unescape_prop_value(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut it = s.chars().peekable();
    while let Some(ch) = it.next() {
        if ch != '\\' {
            out.push(ch);
            continue;
        }
        match it.next() {
            Some('n') => out.push('\n'),
            Some('r') => out.push('\r'),
            Some('=') => out.push('='),
            Some('\\') => out.push('\\'),
            Some(x) => {
                out.push('\\');
                out.push(x);
            }
            None => out.push('\\'),
        }
    }
    out
}

fn parse_properties(raw: &str) -> HashMap<String, String> {
    let mut map = HashMap::new();
    for line in raw.lines() {
        let line = line.trim_end();
        let trim_start = line.trim_start();
        if trim_start.is_empty() || trim_start.starts_with('#') || trim_start.starts_with('!') {
            continue;
        }
        let Some((k, v)) = trim_start.split_once('=') else {
            continue;
        };
        map.insert(k.trim().to_string(), unescape_prop_value(v.trim_start()));
    }
    map
}

fn persist_from_map(map: HashMap<String, String>) -> HomePersist {
    let nicks_raw = map.get("nicks").map(|s| s.as_str()).unwrap_or("");
    let nicks: Vec<String> = if nicks_raw.is_empty() {
        Vec::new()
    } else {
        nicks_raw
            .split(',')
            .map(|s| s.trim())
            .filter(|s| !s.is_empty())
            .map(|s| s.to_string())
            .collect()
    };

    let minecraft_directory = map
        .get("minecraftDirectory")
        .filter(|s| !s.trim().is_empty())
        .map(|s| s.trim().to_string());

    let use_custom_java = map
        .get("useCustomJava")
        .map(|s| s.trim().eq_ignore_ascii_case("true"))
        .unwrap_or(false);

    let custom_java_executable = map
        .get("customJavaExecutable")
        .filter(|s| !s.trim().is_empty())
        .map(|s| paths::normalize_path_str(s.trim()));

    let java_by_major = map
        .iter()
        .filter_map(|(key, path)| Some((key.strip_prefix(JAVA_FOR)?.parse().ok()?, path.trim())))
        .filter(|(_, path)| !path.is_empty())
        .map(|(major, path)| (major, paths::normalize_path_str(path)))
        .collect();

    let java_vendor = map
        .get("javaVendor")
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());

    let selected_nick = map
        .get("selectedNick")
        .filter(|s| !s.trim().is_empty())
        .map(|s| s.trim().to_string());

    let selected_account = map
        .get("selectedAccount")
        .filter(|s| !s.trim().is_empty())
        .map(|s| s.trim().to_string());

    let selected_version_id = map
        .get("selectedVersionId")
        .filter(|s| !s.trim().is_empty())
        .map(|s| s.trim().to_string());

    let discord_rich_presence_disabled = map
        .get("discordRichPresenceDisabled")
        .map(|s| s.trim().eq_ignore_ascii_case("true"))
        .unwrap_or(false);

    let close_chosen = ["closeChosen", "closeToTray"]
        .iter()
        .any(|key| map.get(*key).is_some_and(|s| s.trim().eq_ignore_ascii_case("true")));

    let discord_ask = map.get("discordAsk").is_some_and(|s| s.trim().eq_ignore_ascii_case("true"));

    let discord_show_launcher_version =
        parse_bool_prop_default_true(&map, "discordShowLauncherVersion");
    let discord_show_launcher_nick = parse_bool_prop_default_true(&map, "discordShowLauncherNick");
    let discord_show_playing_version =
        parse_bool_prop_default_true(&map, "discordShowPlayingVersion");
    let discord_show_playing_nick = parse_bool_prop_default_true(&map, "discordShowPlayingNick");
    let discord_show_server = map.get("discordShowServer").is_some_and(|s| s.trim().eq_ignore_ascii_case("true"));
    let discord_show_modloader_icons =
        parse_bool_prop_default_true(&map, "discordShowModloaderIcons");

    let versions_show_releases_only = map
        .get("versionsShowReleasesOnly")
        .map(|s| s.trim().eq_ignore_ascii_case("true"))
        .unwrap_or(false);

    let versions_hide_mod_loaders = map
        .get("versionsHideModLoaders")
        .map(|s| s.trim().eq_ignore_ascii_case("true"))
        .unwrap_or(false);

    let memory_mb = map
        .get("memoryMb")
        .and_then(|s| s.trim().parse::<u32>().ok())
        .filter(|mb| *mb >= 512);

    let close_to_tray = map
        .get("closeToTray")
        .map(|s| s.trim().eq_ignore_ascii_case("true"))
        .unwrap_or(false);

    let while_gaming = Retreat::saved(map.get("whileGaming").map(String::as_str), map.get("hideWhileGaming").map(String::as_str));

    let focus_game = parse_bool_prop_default_true(&map, "focusGame");
    let gpu_high_performance = parse_bool_prop_default_true(&map, "gpuHighPerformance");
    let java_auto_update = parse_bool_prop_default_true(&map, "javaAutoUpdate");
    let quit_when_game_closed = map
        .get("quitWhenGameClosed")
        .map(|s| s.trim().eq_ignore_ascii_case("true"))
        .unwrap_or(false);
    let instance_accounts = parse_bool_prop_default_true(&map, "instanceAccounts");
    let delete_wait = parse_bool_prop_default_true(&map, "deleteWait");
    let launch_after_install = parse_bool_prop_default_true(&map, "launchAfterInstall");
    let streamer_mode = map
        .get("streamerMode")
        .map(|s| s.trim().eq_ignore_ascii_case("true"))
        .unwrap_or(false);
    let hidden_accounts = map
        .get("hiddenAccounts")
        .map(|s| s.split(',').map(str::trim).filter(|k| hidden_accounts::known_key(k)).map(str::to_string).collect())
        .unwrap_or_default();
    let hide_bm_badge = map
        .get("hideBmBadge")
        .map(|s| s.trim().eq_ignore_ascii_case("true"))
        .unwrap_or(false);
    let proxy = crate::launcher::net::ProxyPrefs {
        enabled: map.get("proxyEnabled").map(|s| s.trim().eq_ignore_ascii_case("true")).unwrap_or(false),
        kind: map.get("proxyKind").map(|s| s.trim().to_string()).unwrap_or_default(),
        host: map.get("proxyHost").map(|s| s.trim().to_string()).unwrap_or_default(),
        port: map.get("proxyPort").and_then(|s| s.trim().parse::<u16>().ok()).unwrap_or(0),
        user: map.get("proxyUser").map(|s| s.to_string()).unwrap_or_default(),
        password: map.get("proxyPassword").map(|s| s.to_string()).unwrap_or_default(),
        off: off_list(map.get("proxyOff")),
    };
    let user_agent = map.get("userAgent").map(|s| s.trim().to_string()).filter(|s| !s.is_empty());
    let user_agent_off = off_list(map.get("userAgentOff"));
    let open_logs_on_launch = map
        .get("openLogsOnLaunch")
        .map(|s| s.trim().eq_ignore_ascii_case("true"))
        .unwrap_or(false);

    let download_limit = number(&map, "downloadLimit", gate::DOWNLOADS, 1, gate::DOWNLOADS_MOST);
    let write_limit = number(&map, "writeLimit", gate::WRITES, 1, gate::WRITES_MOST);
    let speed_limit = number(&map, "speedLimit", 0, 0, gate::SPEED_MOST);

    HomePersist {
        nicks,
        selected_nick,
        selected_version_id,
        minecraft_directory,
        use_custom_java,
        custom_java_executable,
        java_by_major,
        java_vendor,
        discord_rich_presence_disabled,
        discord_ask,
        discord_show_launcher_version,
        discord_show_launcher_nick,
        discord_show_playing_version,
        discord_show_playing_nick,
        discord_show_server,
        discord_show_modloader_icons,
        versions_show_releases_only,
        versions_hide_mod_loaders,
        memory_mb,
        selected_account,
        close_to_tray,
        close_chosen,
        while_gaming,
        focus_game,
        gpu_high_performance,
        java_auto_update,
        quit_when_game_closed,
        instance_accounts,
        launch_after_install,
        delete_wait,
        streamer_mode,
        hidden_accounts,
        hide_bm_badge,
        proxy,
        user_agent,
        user_agent_off,
        open_logs_on_launch,
        download_limit,
        write_limit,
        speed_limit,
    }
}

fn off_list(raw: Option<&String>) -> Vec<String> {
    let list: Vec<String> = raw.map(|s| s.split(',').map(str::to_string).collect()).unwrap_or_default();
    crate::launcher::net::clean_off(&list)
}

fn persist_to_properties_lines(h: &HomePersist) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    if let Some(ref p) = h.custom_java_executable {
        if !p.is_empty() {
            lines.push(format!("customJavaExecutable={}", escape_prop_value(p)));
        }
    }
    for (major, path) in h.java_by_major.iter().filter(|(_, path)| !path.trim().is_empty()) {
        lines.push(format!("{JAVA_FOR}{major}={}", escape_prop_value(path)));
    }
    if let Some(ref v) = h.java_vendor {
        if !v.is_empty() {
            lines.push(format!("javaVendor={}", escape_prop_value(v)));
        }
    }
    if let Some(ref m) = h.minecraft_directory {
        if !m.is_empty() {
            lines.push(format!("minecraftDirectory={}", escape_prop_value(m)));
        }
    }
    if let Some(ref s) = h.selected_nick {
        if !s.is_empty() {
            lines.push(format!("selectedNick={}", escape_prop_value(s)));
        }
    }
    if let Some(ref s) = h.selected_account {
        if !s.is_empty() {
            lines.push(format!("selectedAccount={}", escape_prop_value(s)));
        }
    }
    if let Some(ref s) = h.selected_version_id {
        if !s.is_empty() {
            lines.push(format!("selectedVersionId={}", escape_prop_value(s)));
        }
    }
    if h.use_custom_java {
        lines.push("useCustomJava=true".into());
    }
    if h.discord_rich_presence_disabled {
        lines.push("discordRichPresenceDisabled=true".into());
    }
    if h.discord_ask {
        lines.push("discordAsk=true".into());
    }
    if !h.discord_show_launcher_version {
        lines.push("discordShowLauncherVersion=false".into());
    }
    if !h.discord_show_launcher_nick {
        lines.push("discordShowLauncherNick=false".into());
    }
    if !h.discord_show_playing_version {
        lines.push("discordShowPlayingVersion=false".into());
    }
    if !h.discord_show_playing_nick {
        lines.push("discordShowPlayingNick=false".into());
    }
    if h.discord_show_server {
        lines.push("discordShowServer=true".into());
    }
    if !h.discord_show_modloader_icons {
        lines.push("discordShowModloaderIcons=false".into());
    }
    if h.versions_show_releases_only {
        lines.push("versionsShowReleasesOnly=true".into());
    }
    if h.versions_hide_mod_loaders {
        lines.push("versionsHideModLoaders=true".into());
    }
    if h.close_to_tray {
        lines.push("closeToTray=true".into());
    }
    if h.close_chosen {
        lines.push("closeChosen=true".into());
    }
    if h.while_gaming != Retreat::default() {
        lines.push(format!("whileGaming={}", h.while_gaming.name()));
    }
    if !h.focus_game {
        lines.push("focusGame=false".into());
    }
    if !h.gpu_high_performance {
        lines.push("gpuHighPerformance=false".into());
    }
    if !h.java_auto_update {
        lines.push("javaAutoUpdate=false".into());
    }
    if h.quit_when_game_closed {
        lines.push("quitWhenGameClosed=true".into());
    }
    if !h.instance_accounts {
        lines.push("instanceAccounts=false".into());
    }
    if !h.launch_after_install {
        lines.push("launchAfterInstall=false".into());
    }
    if !h.delete_wait {
        lines.push("deleteWait=false".into());
    }
    if h.streamer_mode {
        lines.push("streamerMode=true".into());
    }
    if !h.hidden_accounts.is_empty() {
        lines.push(format!("hiddenAccounts={}", h.hidden_accounts.join(",")));
    }
    if h.hide_bm_badge {
        lines.push("hideBmBadge=true".into());
    }
    if h.proxy.enabled {
        lines.push("proxyEnabled=true".into());
    }
    if !h.proxy.kind.is_empty() {
        lines.push(format!("proxyKind={}", escape_prop_value(&h.proxy.kind)));
    }
    if !h.proxy.host.is_empty() {
        lines.push(format!("proxyHost={}", escape_prop_value(&h.proxy.host)));
    }
    if h.proxy.port > 0 {
        lines.push(format!("proxyPort={}", h.proxy.port));
    }
    if !h.proxy.user.is_empty() {
        lines.push(format!("proxyUser={}", escape_prop_value(&h.proxy.user)));
    }
    if !h.proxy.password.is_empty() {
        lines.push(format!("proxyPassword={}", escape_prop_value(&h.proxy.password)));
    }
    let proxy_off = crate::launcher::net::clean_off(&h.proxy.off);
    if !proxy_off.is_empty() {
        lines.push(format!("proxyOff={}", proxy_off.join(",")));
    }
    let agent_off = crate::launcher::net::clean_off(&h.user_agent_off);
    if !agent_off.is_empty() {
        lines.push(format!("userAgentOff={}", agent_off.join(",")));
    }
    for (key, value, usual) in [("downloadLimit", h.download_limit, gate::DOWNLOADS), ("writeLimit", h.write_limit, gate::WRITES), ("speedLimit", h.speed_limit, 0)] {
        if value != usual {
            lines.push(format!("{key}={value}"));
        }
    }
    if h.open_logs_on_launch {
        lines.push("openLogsOnLaunch=true".into());
    }
    if let Some(ua) = h.user_agent.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        lines.push(format!("userAgent={}", escape_prop_value(ua)));
    }
    if let Some(mb) = h.memory_mb.filter(|mb| *mb >= 512) {
        lines.push(format!("memoryMb={}", mb));
    }
    if !h.nicks.is_empty() {
        let joined = h
            .nicks
            .iter()
            .map(|n| escape_prop_value(n))
            .collect::<Vec<_>>()
            .join(",");
        lines.push(format!("nicks={}", joined));
    }
    lines.sort();
    lines
}

fn config_properties_path() -> Result<std::path::PathBuf, String> {
    paths::launcher_config_properties_path()
}

fn legacy_home_json_path() -> Result<std::path::PathBuf, String> {
    Ok(paths::app_dir()?.join("home.json"))
}

fn load_from_properties(path: &Path) -> Result<HomePersist, String> {
    let raw = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    let mut h = persist_from_map(parse_properties(&raw));
    normalize_minecraft_directory(&mut h);
    Ok(h)
}

fn try_load_legacy_json() -> Result<Option<HomePersist>, String> {
    let p = legacy_home_json_path()?;
    if !p.exists() {
        return Ok(None);
    }
    let raw = std::fs::read_to_string(&p).map_err(|e| e.to_string())?;
    let mut h: HomePersist = serde_json::from_str(&raw).map_err(|e| e.to_string())?;
    normalize_minecraft_directory(&mut h);
    Ok(Some(h))
}

fn write_properties(path: &Path, h: &HomePersist) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let lines = persist_to_properties_lines(h);
    let body = lines.join("\n") + "\n";
    std::fs::write(path, body.as_bytes()).map_err(|e| e.to_string())
}

pub fn normalize_minecraft_directory(state: &mut HomePersist) {
    if let Some(s) = state.minecraft_directory.take() {
        let t = s.trim();
        if !t.is_empty() {
            state.minecraft_directory = Some(t.to_string());
        }
    }
}

pub fn apply_limits() {
    if let Ok(h) = load_home() {
        gate::set_limits(h.download_limit, h.write_limit, h.speed_limit);
    }
}

pub fn load_home() -> Result<HomePersist, String> {
    let new_path = config_properties_path()?;
    if new_path.exists() {
        let mut h = load_from_properties(&new_path)?;
        let empty_before = h.nicks.is_empty();
        ensure_default_nick(&mut h);
        if empty_before && !h.nicks.is_empty() {
            save_home(&h)?;
        }
        return Ok(h);
    }

    if let Some(mut h) = try_load_legacy_json()? {
        ensure_default_nick(&mut h);
        save_home(&h)?;
        let _ = std::fs::remove_file(legacy_home_json_path()?);
        return Ok(h);
    }

    let mut h = newcomer_home();
    ensure_default_nick(&mut h);
    save_home(&h)?;
    Ok(h)
}

fn newcomer_home() -> HomePersist {
    HomePersist { discord_rich_presence_disabled: true, discord_ask: true, ..HomePersist::default() }
}

pub fn save_home(state: &HomePersist) -> Result<(), String> {
    let mut s = state.clone();
    normalize_minecraft_directory(&mut s);
    if s.minecraft_directory.is_some() {
        paths::resolve_minecraft_data_root(s.minecraft_directory.as_deref())?;
    }
    write_properties(&config_properties_path()?, &s)?;
    gate::set_limits(s.download_limit, s.write_limit, s.speed_limit);
    crate::launcher::discord::refresh();
    Ok(())
}

pub fn save_home_keeping_storage(state: &HomePersist) -> Result<(), String> {
    let mut s = state.clone();
    let disk = load_home()?;
    s.minecraft_directory = disk.minecraft_directory.clone();
    s.streamer_mode = disk.streamer_mode;
    s.hidden_accounts = disk.hidden_accounts.clone();
    keep_answers(&mut s, &disk);
    save_home(&s)
}

fn keep_answers(next: &mut HomePersist, disk: &HomePersist) {
    if disk.close_chosen && !next.close_chosen {
        next.close_chosen = true;
        next.close_to_tray = disk.close_to_tray;
    }
    if next.discord_ask && !disk.discord_ask {
        next.discord_ask = false;
        next.discord_rich_presence_disabled = disk.discord_rich_presence_disabled;
    }
}

pub fn remember_closing(tray: bool) -> Result<(), String> {
    let mut h = load_home()?;
    h.close_to_tray = tray;
    h.close_chosen = true;
    save_home(&h)
}

pub fn set_account_hidden(key: &str, on: bool) -> Result<(), String> {
    let mut h = load_home()?;
    h.hidden_accounts.retain(|k| k != key);
    if on {
        h.hidden_accounts.push(key.to_string());
    }
    save_home(&h)
}

pub fn set_streamer_mode(on: bool) -> Result<(), String> {
    let mut h = load_home()?;
    if h.streamer_mode == on {
        return Ok(());
    }
    h.streamer_mode = on;
    save_home(&h)
}

fn ensure_default_nick(h: &mut HomePersist) {
    if !h.nicks.is_empty() || !crate::launcher::account_store::list().is_empty() {
        return;
    }
    let nick = nick_gen::generate_offline_nick();
    h.nicks.push(nick.clone());
    if h.selected_nick.is_none()
        || h.selected_nick
            .as_ref()
            .map(|s| s.is_empty())
            .unwrap_or(true)
    {
        h.selected_nick = Some(nick);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reload(h: &HomePersist) -> HomePersist {
        persist_from_map(parse_properties(&persist_to_properties_lines(h).join("\n")))
    }

    #[test]
    fn game_starts_after_install_until_the_player_turns_it_off() {
        let mut home = persist_from_map(HashMap::new());
        assert!(home.launch_after_install);
        assert!(reload(&home).launch_after_install);
        home.launch_after_install = false;
        assert!(!reload(&home).launch_after_install);
    }

    #[test]
    fn only_a_newcomer_is_asked_about_discord() {
        let old = persist_from_map(HashMap::new());
        assert!(!old.discord_ask && !old.discord_rich_presence_disabled);
        let mut fresh = reload(&newcomer_home());
        assert!(fresh.discord_ask && fresh.discord_rich_presence_disabled);
        fresh.discord_ask = false;
        fresh.discord_rich_presence_disabled = false;
        let answered = reload(&fresh);
        assert!(!answered.discord_ask && !answered.discord_rich_presence_disabled);
    }

    #[test]
    fn java_for_each_version_survives_a_restart() {
        let mut home = persist_from_map(HashMap::new());
        assert!(home.java_by_major.is_empty());
        let path = if cfg!(windows) { r"C:\Java=new\jdk-17\bin\java.exe" } else { "/opt/java=new/jdk-17/bin/java" };
        home.java_by_major.insert(17, path.into());
        home.java_by_major.insert(21, " ".into());
        let again = reload(&home);
        assert_eq!(again.java_by_major.len(), 1);
        assert_eq!(again.java_by_major[&17], paths::normalize_path_str(path));
        let sent: HomePersist = serde_json::from_value(serde_json::to_value(&again).unwrap()).unwrap();
        assert_eq!(sent.java_by_major, again.java_by_major);
    }

    #[test]
    fn closing_is_asked_until_the_player_chooses() {
        let mut home = persist_from_map(HashMap::new());
        assert!(!home.close_chosen);
        home.close_chosen = true;
        assert!(reload(&home).close_chosen && !reload(&home).close_to_tray);
        assert!(persist_from_map(HashMap::from([("closeToTray".into(), "true".into())])).close_chosen);
    }

    #[test]
    fn old_snapshot_does_not_undo_the_answers() {
        let mut disk = persist_from_map(HashMap::new());
        disk.close_chosen = true;
        disk.close_to_tray = true;
        let mut stale = newcomer_home();
        keep_answers(&mut stale, &disk);
        assert!(stale.close_chosen && stale.close_to_tray);
        assert!(!stale.discord_ask && !stale.discord_rich_presence_disabled);
        let mut changed = reload(&disk);
        changed.close_to_tray = false;
        keep_answers(&mut changed, &disk);
        assert!(!changed.close_to_tray);
    }

    #[test]
    fn hidden_accounts_survive_a_restart() {
        let mut home = persist_from_map(HashMap::new());
        assert!(home.hidden_accounts.is_empty());
        home.hidden_accounts = vec!["nick:Cool_Cat".into(), "acc:0f-aa".into()];
        assert_eq!(reload(&home).hidden_accounts, home.hidden_accounts);
    }

    #[test]
    fn deleting_waits_until_the_player_turns_it_off() {
        let mut home = persist_from_map(HashMap::new());
        assert!(home.delete_wait && reload(&home).delete_wait);
        home.delete_wait = false;
        assert!(!reload(&home).delete_wait);
    }

    #[test]
    fn launcher_place_during_the_game_is_remembered() {
        for place in [Retreat::Tray, Retreat::Minimize, Retreat::Stay, Retreat::Close] {
            let mut home = persist_from_map(HashMap::new());
            home.while_gaming = place;
            assert_eq!(reload(&home).while_gaming, place);
        }
    }
}
