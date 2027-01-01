use std::io::{BufRead, BufReader, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::Duration;

use base64::Engine;
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter};

use crate::launcher::deep_link;
use crate::launcher::kid_guard::{self, KidRules};
use crate::launcher::{farewell, launcher_log, paths, WindowKeeper};

const APP_ICO: &[u8] = include_bytes!("../../icons/icon.ico");
const DRAGON_ICO: &[u8] = include_bytes!("../../icons/dragon/icon.ico");
const DRAGON_PNG: &[u8] = include_bytes!("../../icons/dragon/icon.png");
const APP_PNG: &[u8] = include_bytes!("../../icons/256x256.png");
const APP_ICNS: &[u8] = include_bytes!("../../icons/icon.icns");

const ARG_ROW: &str = "--shortcut-row";
const ARG_ACCOUNT: &str = "--shortcut-account";
const ARG_SERVER: &str = "--shortcut-server";
const ARG_WORLD: &str = "--shortcut-world";
const ARG_KID: &str = "--shortcut-kid";
const ARG_MINUTES: &str = "--shortcut-minutes";

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ShortcutSpec {
    pub name: String,
    pub row_id: String,
    #[serde(default)]
    pub account: Option<String>,
    #[serde(default)]
    pub server: Option<String>,
    #[serde(default)]
    pub world: Option<String>,
    #[serde(default)]
    pub icon_png: Option<String>,
    #[serde(default)]
    pub folder: Option<String>,
    #[serde(default)]
    pub kid: Option<KidRules>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ShortcutCreated {
    pub path: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LaunchRequest {
    pub row_id: String,
    pub account: Option<String>,
    pub server: Option<String>,
    #[serde(default)]
    pub world: Option<String>,
    #[serde(default)]
    pub kid: Option<KidRules>,
}

static PENDING: Mutex<Option<LaunchRequest>> = Mutex::new(None);

fn value_after(args: &[String], flag: &str) -> Option<String> {
    let at = args.iter().position(|a| a == flag)?;
    let value = args.get(at + 1)?.trim();
    (!value.is_empty()).then(|| value.to_string())
}

pub fn parse_launch_args(args: &[String]) -> Option<LaunchRequest> {
    let row_id = value_after(args, ARG_ROW)?;
    Some(LaunchRequest {
        row_id,
        account: value_after(args, ARG_ACCOUNT),
        server: value_after(args, ARG_SERVER),
        world: value_after(args, ARG_WORLD),
        kid: KidRules::parse(value_after(args, ARG_KID).as_deref(), value_after(args, ARG_MINUTES).as_deref()),
    })
}

pub fn remember_from_process_args() {
    let args: Vec<String> = std::env::args().collect();
    if super::startup::login() {
        if hand_off(&Handoff { probe: true, ..Handoff::default() }) {
            std::process::exit(0);
        }
        return;
    }
    if let Some(url) = deep_link::url_from_args(&args) {
        if hand_off(&Handoff::link(&url)) {
            std::process::exit(0);
        }
        deep_link::remember(&url);
        return;
    }
    let Some(req) = parse_launch_args(&args) else {
        if !cfg!(debug_assertions) && args.len() < 2 && hand_off(&Handoff::show()) {
            launcher_log::append_line("Запуск: лаунчер уже открыт, показываю его окно");
            std::process::exit(0);
        }
        return;
    };
    if hand_off(&Handoff::game(&req)) {
        std::process::exit(0);
    }
    launcher_log::append_line(&format!("Ярлык: запущен с параметрами, сборка {}", req.row_id));
    if req.kid.as_ref().is_some_and(|k| k.quiet) {
        kid_guard::mark_cold_quiet();
    }
    set_pending(req);
}

fn set_pending(req: LaunchRequest) {
    if let Ok(mut slot) = PENDING.lock() {
        *slot = Some(req);
    }
}

#[derive(Serialize, Deserialize)]
struct Listener {
    port: u16,
    token: String,
}

#[derive(Default, Serialize, Deserialize)]
struct Handoff {
    token: String,
    #[serde(default)]
    request: Option<LaunchRequest>,
    #[serde(default)]
    deep_link: Option<String>,
    #[serde(default)]
    show: bool,
    #[serde(default)]
    probe: bool,
}

impl Handoff {
    fn link(url: &str) -> Self {
        Self { deep_link: Some(url.to_string()), ..Self::default() }
    }

    fn game(request: &LaunchRequest) -> Self {
        Self { request: Some(request.clone()), ..Self::default() }
    }

    fn show() -> Self {
        Self { show: true, ..Self::default() }
    }
}

const ALIVE: Duration = Duration::from_secs(2);
const LISTENER_FILE: &str = "shortcut-listener.json";

fn listener_file() -> Result<PathBuf, String> {
    Ok(paths::launcher_settings_dir()?.join(LISTENER_FILE))
}

fn drop_old_listener_file() {
    if let Ok(root) = paths::app_dir() {
        let _ = std::fs::remove_file(root.join(LISTENER_FILE));
    }
}

fn hand_off(what: &Handoff) -> bool {
    let Ok(raw) = listener_file().and_then(|p| std::fs::read_to_string(p).map_err(|e| e.to_string())) else {
        return false;
    };
    let Ok(listener) = serde_json::from_str::<Listener>(&raw) else {
        return false;
    };
    let addr = SocketAddr::from(([127, 0, 0, 1], listener.port));
    let Ok(mut stream) = TcpStream::connect_timeout(&addr, Duration::from_millis(700)) else {
        return false;
    };
    let _ = stream.set_read_timeout(Some(Duration::from_secs(3)));
    let msg = Handoff {
        token: listener.token,
        request: what.request.clone(),
        deep_link: what.deep_link.clone(),
        show: what.show,
        probe: what.probe,
    };
    let Ok(line) = serde_json::to_string(&msg) else {
        return false;
    };
    if stream.write_all(format!("{line}\n").as_bytes()).is_err() {
        return false;
    }
    let mut answer = String::new();
    BufReader::new(stream).read_line(&mut answer).is_ok() && answer.trim() == "ok"
}

pub fn start_listener(app: AppHandle) {
    drop_old_listener_file();
    let listener = match TcpListener::bind(("127.0.0.1", 0)) {
        Ok(l) => l,
        Err(e) => {
            launcher_log::append_line(&format!("Ярлык: не смог открыть приёмник для ярлыков — {e}"));
            return;
        }
    };
    let Ok(port) = listener.local_addr().map(|a| a.port()) else {
        return;
    };
    let token = format!("{:032x}", rand::random::<u128>());
    let info = Listener { port, token: token.clone() };
    let saved = listener_file().and_then(|p| {
        std::fs::write(p, serde_json::to_string(&info).map_err(|e| e.to_string())?).map_err(|e| e.to_string())
    });
    if let Err(e) = saved {
        launcher_log::append_line(&format!("Ярлык: не смог записать порт приёмника — {e}"));
        return;
    }
    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            accept(&app, stream, &token);
        }
    });
}

fn answers(app: &AppHandle) -> bool {
    let (told, heard) = std::sync::mpsc::channel();
    let asked = app.run_on_main_thread(move || {
        let _ = told.send(());
    });
    if asked.is_err() || heard.recv_timeout(ALIVE).is_err() {
        launcher_log::append_line("Запуск: просили показать окно, но лаунчер занят — пусть откроется новый");
        return false;
    }
    WindowKeeper::reveal(app);
    true
}

fn accept(app: &AppHandle, stream: TcpStream, token: &str) {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(3)));
    let mut line = String::new();
    let mut reader = BufReader::new(&stream);
    if reader.read_line(&mut line).is_err() || line.len() > 16 * 1024 {
        return;
    }
    let Ok(msg) = serde_json::from_str::<Handoff>(line.trim()) else {
        return;
    };
    if msg.token != token {
        launcher_log::append_line("Ярлык: пришёл запрос с неверным паролем — пропускаю");
        return;
    }
    if msg.probe {
        let _ = (&stream).write_all(b"ok\n");
        return;
    }
    if let Some(url) = msg.deep_link {
        deep_link::remember(&url);
        let _ = (&stream).write_all(b"ok\n");
        WindowKeeper::reveal(app);
        let _ = app.emit(deep_link::EVENT, ());
        return;
    }
    if msg.show {
        if !cfg!(debug_assertions) && !farewell::leaving() && answers(app) {
            let _ = (&stream).write_all(b"ok\n");
        }
        return;
    }
    let Some(req) = msg.request else {
        return;
    };
    launcher_log::append_line(&format!("Ярлык: лаунчер уже открыт, запускаю сборку {}", req.row_id));
    let quiet = req.kid.as_ref().is_some_and(|k| k.quiet);
    set_pending(req);
    let _ = (&stream).write_all(b"ok\n");
    if quiet {
        super::startup::wake(app, true);
    } else {
        WindowKeeper::reveal(app);
    }
    let _ = app.emit("shortcut-launch", ());
}

#[tauri::command]
pub fn shortcut_take_launch() -> Option<LaunchRequest> {
    PENDING.lock().ok().and_then(|mut slot| slot.take())
}

#[tauri::command]
pub async fn shortcut_pick_folder(app: tauri::AppHandle) -> Result<Option<String>, String> {
    let picked = crate::launcher::folder_pick::pick_folder(&app, "Куда положить ярлык").await?;
    Ok(picked.map(|p| p.to_string_lossy().to_string()))
}

#[tauri::command]
pub async fn shortcut_create(spec: ShortcutSpec) -> Result<ShortcutCreated, String> {
    tokio::task::spawn_blocking(move || create(spec))
        .await
        .map_err(|e| e.to_string())?
}

fn create(spec: ShortcutSpec) -> Result<ShortcutCreated, String> {
    let row_id = spec.row_id.trim().to_string();
    if row_id.is_empty() {
        return Err("Не выбрана сборка для ярлыка".into());
    }
    let dir = match spec.folder.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        Some(folder) => PathBuf::from(folder),
        None => dirs::desktop_dir().ok_or("Не нашёл папку рабочего стола")?,
    };
    if !dir.is_dir() {
        return Err(format!("Папки {} нет", dir.display()));
    }

    let exe = launch_exe()?;
    let icons = icon_dir()?;
    let stem = safe_file_stem(&spec.name);
    let args = shortcut_args(&spec);

    let icon_path = match spec.icon_png.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        Some(b64) => {
            let png = base64::engine::general_purpose::STANDARD
                .decode(b64)
                .map_err(|_| "Картинка для ярлыка испорчена, выбери её ещё раз".to_string())?;
            if !png.starts_with(b"\x89PNG") {
                return Err("Для иконки нужна картинка, которую можно сохранить как PNG".into());
            }
            let stamp = chrono::Utc::now().format("%Y%m%d%H%M%S%3f");
            let path = icons.join(format!("{stem}-{stamp}.{}", icon_ext()));
            std::fs::write(&path, icon_bytes(&png)).map_err(|e| e.to_string())?;
            path
        }
        None => {
            let path = icons.join(format!("app.{}", icon_ext()));
            put_if_changed(&path, app_icon()).map_err(|e| e.to_string())?;
            path
        }
    };

    let target = dir.join(format!("{stem}.{}", link_ext()));
    write_link(&target, &exe, &args, &icon_path, &spec.name)?;
    launcher_log::append_line(&format!("Ярлык «{}» создан: {}", spec.name.trim(), target.display()));
    Ok(ShortcutCreated {
        path: target.to_string_lossy().to_string(),
    })
}

fn shortcut_args(spec: &ShortcutSpec) -> Vec<String> {
    let mut args = vec![ARG_ROW.to_string(), spec.row_id.trim().to_string()];
    if let Some(a) = spec.account.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        args.push(ARG_ACCOUNT.into());
        args.push(a.to_string());
    }
    if let Some(s) = spec.server.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        args.push(ARG_SERVER.into());
        args.push(s.to_string());
    } else if let Some(w) = spec.world.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        args.push(ARG_WORLD.into());
        args.push(w.to_string());
    }
    if let Some(kid) = spec.kid.as_ref().filter(|k| k.any()) {
        let flags = kid.flags();
        if !flags.is_empty() {
            args.push(ARG_KID.into());
            args.push(flags);
        }
        if kid.minutes > 0 {
            args.push(ARG_MINUTES.into());
            args.push(kid.minutes.to_string());
        }
    }
    args
}

fn launch_exe() -> Result<PathBuf, String> {
    if let Some(appimage) = std::env::var_os("APPIMAGE").filter(|v| !v.is_empty()) {
        return Ok(PathBuf::from(appimage));
    }
    std::env::current_exe().map_err(|e| e.to_string())
}

fn icon_dir() -> Result<PathBuf, String> {
    let dir = paths::app_dir()?.join("shortcut-icons");
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    Ok(dir)
}

fn app_icon() -> &'static [u8] {
    let dragon = !cfg!(target_os = "macos") && super::claws::is_dragon();
    if dragon {
        if cfg!(windows) { DRAGON_ICO } else { DRAGON_PNG }
    } else if cfg!(windows) {
        APP_ICO
    } else if cfg!(target_os = "macos") {
        APP_ICNS
    } else {
        APP_PNG
    }
}

fn put_if_changed(path: &Path, bytes: &[u8]) -> std::io::Result<bool> {
    if std::fs::read(path).is_ok_and(|old| old == bytes) {
        return Ok(false);
    }
    std::fs::write(path, bytes)?;
    Ok(true)
}

fn renew_icons_in(dir: &Path) -> std::io::Result<bool> {
    let used = dir.join(format!("app.{}", icon_ext()));
    if used.is_file() {
        put_if_changed(&used, app_icon())?;
    }
    let seen = print_of(app_icon());
    put_if_changed(&dir.join("shown.txt"), seen.as_bytes())
}

fn print_of(bytes: &[u8]) -> String {
    use sha1::{Digest, Sha1};
    Sha1::digest(bytes).iter().map(|b| format!("{b:02x}")).collect()
}

pub fn renew_icons() {
    match icon_dir().map(|dir| renew_icons_in(&dir)) {
        Ok(Ok(true)) => {
            tell_desktop();
            launcher_log::append_line("Значок лаунчера новый: обновил его на ярлыках");
        }
        Ok(Ok(false)) => {}
        Ok(Err(e)) => launcher_log::append_line(&format!("Значок на ярлыках не обновился: {e}")),
        Err(e) => launcher_log::append_line(&format!("Значок на ярлыках не обновился: {e}")),
    }
}

pub fn follow_icon(dragon: bool) {
    renew_icons();
    if let Err(e) = repaint_own_links(dragon) {
        launcher_log::append_line(&format!("Ярлык лаунчера остался с прежним значком: {e}"));
    }
}

#[cfg(windows)]
fn repaint_own_links(dragon: bool) -> Result<(), String> {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let icon = if dragon {
        let path = icon_dir()?.join("launcher-dragon.ico");
        put_if_changed(&path, DRAGON_ICO).map_err(|e| e.to_string())?;
        path
    } else {
        exe.clone()
    };
    let script = "$ws = New-Object -ComObject WScript.Shell; \
        $places = @([Environment]::GetFolderPath('Desktop'), [Environment]::GetFolderPath('Programs')); \
        Get-ChildItem -LiteralPath $places -Filter '*.lnk' -ErrorAction SilentlyContinue | ForEach-Object { \
        $s = $ws.CreateShortcut($_.FullName); \
        if ($s.TargetPath -eq $env:BM_SC_TARGET -and -not $s.Arguments) { $s.IconLocation = $env:BM_SC_ICON; $s.Save() } }";
    let out = std::process::Command::new("powershell.exe")
        .args(["-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-Command", script])
        .env("BM_SC_TARGET", &exe)
        .env("BM_SC_ICON", format!("{},0", icon.display()))
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map_err(|e| e.to_string())?;
    if !out.status.success() {
        return Err(String::from_utf8_lossy(&out.stderr).trim().to_string());
    }
    tell_desktop();
    Ok(())
}

#[cfg(not(windows))]
fn repaint_own_links(_dragon: bool) -> Result<(), String> {
    Ok(())
}

#[cfg(windows)]
fn tell_desktop() {
    use windows_sys::Win32::UI::Shell::{SHCNE_ASSOCCHANGED, SHCNF_IDLIST, SHChangeNotify};
    unsafe { SHChangeNotify(SHCNE_ASSOCCHANGED as i32, SHCNF_IDLIST, std::ptr::null(), std::ptr::null()) };
}

#[cfg(not(windows))]
fn tell_desktop() {}

fn icon_ext() -> &'static str {
    if cfg!(windows) {
        "ico"
    } else if cfg!(target_os = "macos") {
        "icns"
    } else {
        "png"
    }
}

fn link_ext() -> &'static str {
    if cfg!(windows) {
        "lnk"
    } else if cfg!(target_os = "macos") {
        "app"
    } else {
        "desktop"
    }
}

fn icon_bytes(png: &[u8]) -> Vec<u8> {
    if cfg!(target_os = "macos") {
        return icns_from_png(png);
    }
    if !cfg!(windows) {
        return png.to_vec();
    }
    let mut out = Vec::with_capacity(22 + png.len());
    out.extend_from_slice(&[0, 0, 1, 0, 1, 0]);
    out.extend_from_slice(&[0, 0, 0, 0]);
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&32u16.to_le_bytes());
    out.extend_from_slice(&(png.len() as u32).to_le_bytes());
    out.extend_from_slice(&22u32.to_le_bytes());
    out.extend_from_slice(png);
    out
}

fn safe_file_stem(name: &str) -> String {
    let cleaned: String = name
        .chars()
        .map(|c| if c.is_control() || "<>:\"/\\|?*".contains(c) { '_' } else { c })
        .collect();
    let trimmed = cleaned.trim().trim_matches('.').trim();
    let short: String = trimmed.chars().take(80).collect();
    if short.is_empty() {
        "BM Launcher".into()
    } else {
        short
    }
}

#[cfg_attr(not(windows), allow(dead_code))]
fn windows_quote(arg: &str) -> String {
    let mut out = String::from("\"");
    let mut slashes = 0usize;
    for ch in arg.chars() {
        match ch {
            '\\' => slashes += 1,
            '"' => {
                out.push_str(&"\\".repeat(slashes * 2 + 1));
                out.push('"');
                slashes = 0;
            }
            _ => {
                out.push_str(&"\\".repeat(slashes));
                slashes = 0;
                out.push(ch);
            }
        }
    }
    out.push_str(&"\\".repeat(slashes * 2));
    out.push('"');
    out
}

fn icns_from_png(png: &[u8]) -> Vec<u8> {
    let chunk = 8 + png.len() as u32;
    let mut out = Vec::with_capacity(8 + chunk as usize);
    out.extend_from_slice(b"icns");
    out.extend_from_slice(&(8 + chunk).to_be_bytes());
    out.extend_from_slice(b"ic08");
    out.extend_from_slice(&chunk.to_be_bytes());
    out.extend_from_slice(png);
    out
}

#[cfg(all(not(windows), not(target_os = "macos")))]
fn desktop_quote(arg: &str) -> String {
    let mut out = String::from("\"");
    for ch in arg.chars() {
        if "\"`$\\".contains(ch) {
            out.push('\\');
        }
        out.push(ch);
    }
    out.push('"');
    out
}

#[cfg(windows)]
fn write_link(target: &Path, exe: &Path, args: &[String], icon: &Path, name: &str) -> Result<(), String> {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let script = "$ws = New-Object -ComObject WScript.Shell; \
        $s = $ws.CreateShortcut($env:BM_SC_LNK); \
        $s.TargetPath = $env:BM_SC_TARGET; \
        $s.Arguments = $env:BM_SC_ARGS; \
        $s.WorkingDirectory = $env:BM_SC_WD; \
        $s.IconLocation = $env:BM_SC_ICON; \
        $s.Description = $env:BM_SC_DESC; \
        $s.Save()";
    let arg_line = args.iter().map(|a| windows_quote(a)).collect::<Vec<_>>().join(" ");
    let wd = exe.parent().map(|p| p.to_path_buf()).unwrap_or_default();
    let out = std::process::Command::new("powershell.exe")
        .args(["-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-Command", script])
        .env("BM_SC_LNK", target)
        .env("BM_SC_TARGET", exe)
        .env("BM_SC_ARGS", arg_line)
        .env("BM_SC_WD", wd)
        .env("BM_SC_ICON", format!("{},0", icon.display()))
        .env("BM_SC_DESC", format!("BM Launcher: {}", name.trim()))
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map_err(|e| format!("Не смог запустить PowerShell для ярлыка: {e}"))?;
    if !out.status.success() || !target.exists() {
        let why = String::from_utf8_lossy(&out.stderr).trim().to_string();
        return Err(format!("Windows не создал ярлык. {why}"));
    }
    Ok(())
}

#[cfg(target_os = "macos")]
fn write_link(target: &Path, exe: &Path, args: &[String], icon: &Path, name: &str) -> Result<(), String> {
    use std::os::unix::fs::PermissionsExt;
    let title = name.replace(['\n', '\r'], " ");
    let id: String = title.chars().filter(|c| c.is_ascii_alphanumeric()).collect();
    let _ = std::fs::remove_dir_all(target);
    let macos = target.join("Contents").join("MacOS");
    let resources = target.join("Contents").join("Resources");
    std::fs::create_dir_all(&macos).map_err(|e| e.to_string())?;
    std::fs::create_dir_all(&resources).map_err(|e| e.to_string())?;
    let cmd = std::iter::once(exe.to_string_lossy().to_string())
        .chain(args.iter().cloned())
        .map(|a| format!("'{}'", a.replace('\'', "'\\''")))
        .collect::<Vec<_>>()
        .join(" ");
    let script = macos.join("launch");
    std::fs::write(&script, format!("#!/bin/sh\nexec {cmd}\n")).map_err(|e| e.to_string())?;
    std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).map_err(|e| e.to_string())?;
    std::fs::copy(icon, resources.join("app.icns")).map_err(|e| e.to_string())?;
    let xml = title.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;");
    let plist = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n<plist version=\"1.0\"><dict>\n<key>CFBundleName</key><string>{xml}</string>\n<key>CFBundleDisplayName</key><string>{xml}</string>\n<key>CFBundleIdentifier</key><string>ru.bmlauncher.shortcut.{id}</string>\n<key>CFBundleExecutable</key><string>launch</string>\n<key>CFBundleIconFile</key><string>app</string>\n<key>CFBundlePackageType</key><string>APPL</string>\n<key>CFBundleVersion</key><string>1</string>\n<key>CFBundleShortVersionString</key><string>1.0</string>\n<key>LSMinimumSystemVersion</key><string>11.0</string>\n</dict></plist>\n"
    );
    std::fs::write(target.join("Contents").join("Info.plist"), plist).map_err(|e| e.to_string())?;
    Ok(())
}

#[cfg(all(not(windows), not(target_os = "macos")))]
fn write_link(target: &Path, exe: &Path, args: &[String], icon: &Path, name: &str) -> Result<(), String> {
    use std::os::unix::fs::PermissionsExt;
    let exec = std::iter::once(exe.to_string_lossy().to_string())
        .chain(args.iter().cloned())
        .map(|a| desktop_quote(&a))
        .collect::<Vec<_>>()
        .join(" ");
    let title = name.replace(['\n', '\r'], " ");
    let body = format!(
        "[Desktop Entry]\nType=Application\nName={title}\nComment=BM Launcher\nExec={exec}\nIcon={}\nTerminal=false\nCategories=Game;\n",
        icon.display()
    );
    std::fs::write(target, &body).map_err(|e| e.to_string())?;
    std::fs::set_permissions(target, std::fs::Permissions::from_mode(0o755)).map_err(|e| e.to_string())?;
    let target = target.to_path_buf();
    std::thread::spawn(move || {
        for (kind, value) in trust_marks(body.as_bytes()) {
            let done = std::process::Command::new("gio")
                .args(["set", "-t", "string"])
                .arg(&target)
                .args([kind, value.as_str()])
                .env_remove("LD_LIBRARY_PATH")
                .env_remove("GIO_MODULE_DIR")
                .env_remove("GIO_EXTRA_MODULES")
                .output();
            let why = match done {
                Ok(out) if out.status.success() => continue,
                Ok(out) => String::from_utf8_lossy(&out.stderr).trim().to_string(),
                Err(e) => e.to_string(),
            };
            crate::launcher::launcher_log::append_line(&format!("Ярлык: не отметил {kind}, рабочий стол может спросить разрешение: {why}"));
        }
        let _ = std::fs::set_permissions(&target, std::fs::Permissions::from_mode(0o755));
    });
    Ok(())
}

#[cfg(any(test, all(not(windows), not(target_os = "macos"))))]
fn trust_marks(body: &[u8]) -> [(&'static str, String); 2] {
    use sha2::{Digest, Sha256};
    let sum = Sha256::digest(body).iter().map(|b| format!("{b:02x}")).collect();
    [("metadata::trusted", "true".to_string()), ("metadata::xfce-exe-checksum", sum)]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(v: &[&str]) -> Vec<String> {
        v.iter().map(|x| x.to_string()).collect()
    }

    #[test]
    fn parses_row_account_and_server() {
        let req = parse_launch_args(&s(&["blau.exe", "--shortcut-row", "1.21.1", "--shortcut-account", "nick:Teal_Otter", "--shortcut-server", "mc.example.net"])).unwrap();
        assert_eq!(req.row_id, "1.21.1");
        assert_eq!(req.account.as_deref(), Some("nick:Teal_Otter"));
        assert_eq!(req.server.as_deref(), Some("mc.example.net"));
    }

    #[test]
    fn an_older_launcher_ignores_a_plain_start() {
        let sent = serde_json::to_value(Handoff::show()).unwrap();
        assert!(sent["request"].is_null() && sent["deep_link"].is_null());
        let old: Handoff = serde_json::from_str("{\"token\":\"t\",\"deep_link\":\"bmlauncher://x\"}").unwrap();
        assert!(!old.show && !old.probe && old.deep_link.is_some());
    }

    #[test]
    fn plain_start_is_not_a_shortcut() {
        assert!(parse_launch_args(&s(&["blau.exe"])).is_none());
        assert!(parse_launch_args(&s(&["blau.exe", "--shortcut-row", "  "])).is_none());
    }

    #[test]
    fn quotes_windows_args() {
        assert_eq!(windows_quote("a b"), "\"a b\"");
        assert_eq!(windows_quote("say \"hi\""), "\"say \\\"hi\\\"\"");
        assert_eq!(windows_quote("C:\\dir\\"), "\"C:\\dir\\\\\"");
    }

    #[test]
    fn a_new_launcher_icon_reaches_old_shortcuts_once() {
        let dir = std::env::temp_dir().join(format!("bm-icons-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let app = dir.join(format!("app.{}", icon_ext()));
        let own = dir.join(format!("own-1.{}", icon_ext()));
        std::fs::write(&app, b"old").unwrap();
        std::fs::write(&own, b"mine").unwrap();
        assert!(renew_icons_in(&dir).unwrap());
        assert_eq!(std::fs::read(&app).unwrap(), app_icon());
        assert_eq!(std::fs::read(&own).unwrap(), b"mine");
        assert!(!renew_icons_in(&dir).unwrap());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn linux_desktops_get_a_trust_mark_for_this_very_file() {
        let marks = trust_marks(b"abc");
        assert_eq!(marks[0], ("metadata::trusted", "true".to_string()));
        assert_eq!(marks[1], ("metadata::xfce-exe-checksum", "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad".to_string()));
    }

    #[test]
    fn file_names_are_safe() {
        assert_eq!(safe_file_stem("Лаунчер: <тест>"), "Лаунчер_ _тест_");
        assert_eq!(safe_file_stem("   "), "BM Launcher");
    }
}
