use std::path::{Path, PathBuf};
use std::time::Duration;

use serde::{Deserialize, Serialize};
use tauri::AppHandle;

use crate::launcher::{farewell, install_control, jobs, launcher_log, paths, storage};

pub const UPDATE_TARGET: &str = "windows-x86_64-portable";
const UNINSTALLER: &str = "uninstall.exe";
const PREFS_FILE: &str = "solo.json";
const SWEEP_TRIES: usize = 20;
const SWEEP_PAUSE: Duration = Duration::from_millis(500);

pub const NOT_WRITABLE: &str = "Не могу заменить файл лаунчера: в эту папку нельзя записывать. Переложи его в другую папку, например на рабочий стол";
const BROKEN: &str = "Файл обновления повреждён, ставить его не буду";
const NOT_SOLO: &str = "Переносной режим включается только в версии без установки";
const BUSY: &str = "Сначала закрой игру и дождись, пока лаунчер всё докачает";

#[derive(Default, Serialize, Deserialize)]
struct Prefs {
    #[serde(default)]
    links: Option<bool>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Links {
    Ask,
    On,
    Off,
    Taken,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SoloState {
    pub solo: bool,
    pub portable: bool,
    pub blocked: bool,
    pub in_downloads: bool,
    pub in_cloud: bool,
    pub links: Links,
}

fn exe() -> Option<PathBuf> {
    std::env::current_exe().ok()
}

fn stands_alone(exe: &Path) -> bool {
    exe.parent().is_some_and(|dir| !dir.join(UNINSTALLER).exists())
}

pub fn is_solo() -> bool {
    cfg!(all(windows, not(debug_assertions))) && exe().is_some_and(|e| stands_alone(&e))
}

fn lives_in(exe: &Path, places: &[Option<PathBuf>]) -> bool {
    let real = |p: &Path| std::fs::canonicalize(p).unwrap_or_else(|_| p.to_path_buf());
    let exe = real(exe);
    places.iter().flatten().any(|place| exe.starts_with(real(place)))
}

fn place_is_temporary(exe: &Path) -> bool {
    lives_in(exe, &[Some(std::env::temp_dir())])
}

fn beside(exe: &Path, tail: &str) -> PathBuf {
    let mut name = exe.file_name().unwrap_or_default().to_os_string();
    name.push(tail);
    exe.with_file_name(name)
}

fn swap(exe: &Path, bytes: &[u8]) -> Result<(), String> {
    if !bytes.starts_with(b"MZ") {
        return Err(BROKEN.into());
    }
    let fresh = beside(exe, ".new");
    let old = beside(exe, ".old");
    let blocked = |what: &str, e: std::io::Error| {
        launcher_log::append_line(&format!("Обновление лаунчера: {what} — {e}"));
        let _ = std::fs::remove_file(&fresh);
        NOT_WRITABLE.to_string()
    };
    if old.exists() {
        std::fs::remove_file(&old).map_err(|e| blocked("прошлый файл не убрался", e))?;
    }
    write_whole(&fresh, bytes).map_err(|e| blocked("новый файл не записался", e))?;
    std::fs::rename(exe, &old).map_err(|e| blocked("старый файл не отодвинулся", e))?;
    if let Err(e) = std::fs::rename(&fresh, exe) {
        let back = std::fs::rename(&old, exe);
        launcher_log::append_line(&format!("Обновление лаунчера: вернул прежний файл — {}", back.is_ok()));
        return Err(blocked("новый файл не встал на место", e));
    }
    Ok(())
}

fn write_whole(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    use std::io::Write;
    let mut file = std::fs::File::create(path)?;
    file.write_all(bytes)?;
    file.sync_all()
}

pub fn update(app: &AppHandle, bytes: &[u8]) -> Result<(), String> {
    let exe = exe().ok_or(NOT_WRITABLE)?;
    swap(&exe, bytes)?;
    launcher_log::append_line("Обновление лаунчера: файл заменён, перезапускаюсь");
    relaunch(app, &exe)
}

fn relaunch(app: &AppHandle, exe: &Path) -> Result<(), String> {
    farewell::restarting();
    if let Err(e) = std::process::Command::new(exe).spawn() {
        farewell::staying();
        return Err(e.to_string());
    }
    app.exit(0);
    Ok(())
}

pub fn start() {
    if !is_solo() {
        return;
    }
    if let Some(exe) = exe() {
        std::thread::spawn(move || sweep(&beside(&exe, ".old")));
    }
    if load_prefs().links == Some(true) && links_state(Some(true)) != Links::Taken {
        links::claim();
    }
}

fn sweep(old: &Path) {
    for _ in 0..SWEEP_TRIES {
        if !old.exists() || std::fs::remove_file(old).is_ok() {
            return;
        }
        std::thread::sleep(SWEEP_PAUSE);
    }
}

fn prefs_path() -> Result<PathBuf, String> {
    Ok(paths::launcher_settings_dir()?.join(PREFS_FILE))
}

fn load_prefs() -> Prefs {
    prefs_path()
        .ok()
        .and_then(|p| std::fs::read_to_string(p).ok())
        .and_then(|raw| serde_json::from_str(&raw).ok())
        .unwrap_or_default()
}

fn save_prefs(prefs: &Prefs) -> Result<(), String> {
    let path = prefs_path()?;
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    std::fs::write(path, serde_json::to_vec_pretty(prefs).map_err(|e| e.to_string())?).map_err(|e| e.to_string())
}

fn exe_of_command(command: &str) -> Option<PathBuf> {
    let rest = command.trim().strip_prefix('"')?;
    let end = rest.find('"')?;
    Some(PathBuf::from(&rest[..end]))
}

fn someone_else_answers(command: Option<&str>, own: &Path) -> bool {
    command.and_then(exe_of_command).is_some_and(|other| other != own && other.is_file())
}

fn links_state(wish: Option<bool>) -> Links {
    let Some(own) = exe() else { return Links::Taken };
    if someone_else_answers(links::command().as_deref(), &own) {
        return Links::Taken;
    }
    match wish {
        None => Links::Ask,
        Some(true) => Links::On,
        Some(false) => Links::Off,
    }
}

fn state() -> SoloState {
    let solo = is_solo();
    let layout = paths::DataLayout::current();
    let here = |places: &[Option<PathBuf>]| solo && layout.is_portable() && exe().is_some_and(|e| lives_in(&e, places));
    SoloState {
        solo,
        portable: layout.is_portable(),
        blocked: solo && layout.portable_blocked(),
        in_downloads: here(&[dirs::download_dir()]),
        in_cloud: here(&[std::env::var_os("OneDrive").filter(|v| !v.is_empty()).map(PathBuf::from)]),
        links: if solo { links_state(load_prefs().links) } else { Links::Taken },
    }
}

#[tauri::command]
pub fn solo_state() -> SoloState {
    state()
}

#[tauri::command]
pub fn solo_links_set(on: bool) -> Result<SoloState, String> {
    if !is_solo() || links_state(Some(on)) == Links::Taken {
        return Ok(state());
    }
    save_prefs(&Prefs { links: Some(on) })?;
    if on {
        links::claim();
    } else {
        links::release();
    }
    Ok(state())
}

#[tauri::command]
pub fn solo_portable_set(app: AppHandle, on: bool) -> Result<(), String> {
    if !is_solo() {
        return Err(NOT_SOLO.into());
    }
    if install_control::game_running() || storage::is_moving() || jobs::unfinished() {
        return Err(BUSY.into());
    }
    let exe = exe().ok_or(NOT_WRITABLE)?;
    let dir = exe.parent().ok_or(NOT_WRITABLE)?;
    if on && place_is_temporary(&exe) {
        return Err(NOT_WRITABLE.into());
    }
    paths::set_portable(dir, true, on).map_err(|e| {
        launcher_log::append_line(&format!("Переносной режим: не переключился — {e}"));
        NOT_WRITABLE.to_string()
    })?;
    launcher_log::append_line(&format!("Переносной режим: {}", if on { "включён" } else { "выключен" }));
    relaunch(&app, &exe)
}

#[cfg(windows)]
mod links {
    use windows_sys::Win32::Foundation::ERROR_SUCCESS;
    use windows_sys::Win32::System::Registry::{
        RegDeleteTreeW, RegGetValueW, RegSetKeyValueW, HKEY_CURRENT_USER, REG_SZ, RRF_RT_REG_SZ,
    };

    use super::{exe, exe_of_command};

    const ROOT: &str = "Software\\Classes\\bmlauncher";

    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }

    fn set(key: &str, name: &str, data: &str) {
        let (key, name, data) = (wide(key), wide(name), wide(data));
        unsafe {
            RegSetKeyValueW(
                HKEY_CURRENT_USER,
                key.as_ptr(),
                name.as_ptr(),
                REG_SZ,
                data.as_ptr().cast(),
                (data.len() * 2) as u32,
            );
        }
    }

    pub fn command() -> Option<String> {
        let key = wide(&format!("{ROOT}\\shell\\open\\command"));
        let mut buf = vec![0u16; 2048];
        let mut size = (buf.len() * 2) as u32;
        let rc = unsafe {
            RegGetValueW(
                HKEY_CURRENT_USER,
                key.as_ptr(),
                std::ptr::null(),
                RRF_RT_REG_SZ,
                std::ptr::null_mut(),
                buf.as_mut_ptr().cast(),
                &mut size,
            )
        };
        if rc != ERROR_SUCCESS {
            return None;
        }
        let len = (size as usize / 2).min(buf.len());
        Some(String::from_utf16_lossy(&buf[..len]).trim_end_matches('\0').to_string())
    }

    pub fn claim() {
        let Some(exe) = exe() else { return };
        let exe = exe.display();
        set(ROOT, "", "URL:bmlauncher protocol");
        set(ROOT, "URL Protocol", "");
        set(&format!("{ROOT}\\DefaultIcon"), "", &format!("\"{exe}\",0"));
        set(&format!("{ROOT}\\shell\\open\\command"), "", &format!("\"{exe}\" \"%1\""));
    }

    pub fn release() {
        if command().and_then(|c| exe_of_command(&c)) != exe() {
            return;
        }
        let key = wide(ROOT);
        unsafe {
            RegDeleteTreeW(HKEY_CURRENT_USER, key.as_ptr());
        }
    }
}

#[cfg(not(windows))]
mod links {
    pub fn command() -> Option<String> {
        None
    }
    pub fn claim() {}
    pub fn release() {}
}

#[cfg(windows)]
pub fn need_webview() {
    use webview2_com::Microsoft::Web::WebView2::Win32::GetAvailableCoreWebView2BrowserVersionString;
    use windows_sys::Win32::Globalization::GetUserDefaultUILanguage;
    use windows_sys::Win32::UI::Shell::ShellExecuteW;
    use windows_sys::Win32::UI::WindowsAndMessaging::{MessageBoxW, IDYES, MB_ICONINFORMATION, MB_YESNO, SW_SHOWNORMAL};

    const PAGE: &str = "https://go.microsoft.com/fwlink/p/?LinkId=2124703";
    const RUSSIAN_READERS: [u16; 4] = [0x19, 0x22, 0x23, 0x3f];

    let mut version = windows_core::PWSTR::null();
    let found = unsafe { GetAvailableCoreWebView2BrowserVersionString(windows_core::PCWSTR::null(), &mut version) };
    if found.is_ok() && !version.is_null() {
        return;
    }
    let language = unsafe { GetUserDefaultUILanguage() } & 0x3ff;
    let text = if RUSSIAN_READERS.contains(&language) {
        "Мне не хватает WebView2. Это бесплатная часть Windows от Microsoft, без неё моё окно не откроется.\n\nСкачать её с сайта Microsoft? Поставь и запусти меня ещё раз."
    } else {
        "I need WebView2. It is a free part of Windows made by Microsoft, and my window cannot open without it.\n\nDownload it from the Microsoft site? Install it and start me again."
    };
    let wide = |s: &str| s.encode_utf16().chain(std::iter::once(0)).collect::<Vec<u16>>();
    let (text, title, open, page) = (wide(text), wide("BM Launcher"), wide("open"), wide(PAGE));
    unsafe {
        let answer = MessageBoxW(std::ptr::null_mut(), text.as_ptr(), title.as_ptr(), MB_YESNO | MB_ICONINFORMATION);
        if answer == IDYES {
            ShellExecuteW(std::ptr::null_mut(), open.as_ptr(), page.as_ptr(), std::ptr::null(), std::ptr::null(), SW_SHOWNORMAL);
        }
    }
    std::process::exit(0);
}

#[cfg(not(windows))]
pub fn need_webview() {}

#[cfg(test)]
mod tests {
    use super::*;

    fn dir(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("bm-solo-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn new_file_takes_the_place_and_the_name_of_the_old_one() {
        let d = dir("swap");
        let exe = d.join("BM-Launcher (1).exe");
        std::fs::write(&exe, b"MZ old").unwrap();
        std::fs::write(beside(&exe, ".old"), b"MZ older").unwrap();
        swap(&exe, b"MZ new").unwrap();
        assert_eq!(std::fs::read(&exe).unwrap(), b"MZ new");
        assert_eq!(std::fs::read(beside(&exe, ".old")).unwrap(), b"MZ old");
        assert!(!beside(&exe, ".new").exists());
        sweep(&beside(&exe, ".old"));
        assert_eq!(std::fs::read_dir(&d).unwrap().count(), 1);
        let _ = std::fs::remove_dir_all(d);
    }

    #[test]
    fn a_file_that_is_not_a_program_changes_nothing() {
        let d = dir("broken");
        let exe = d.join("BM-Launcher.exe");
        std::fs::write(&exe, b"MZ old").unwrap();
        assert_eq!(swap(&exe, b"<html>").unwrap_err(), BROKEN);
        assert_eq!(std::fs::read(&exe).unwrap(), b"MZ old");
        assert_eq!(std::fs::read_dir(&d).unwrap().count(), 1);
        let _ = std::fs::remove_dir_all(d);
    }

    #[test]
    fn failed_swap_leaves_the_old_launcher_working() {
        let d = dir("missing");
        let exe = d.join("BM-Launcher.exe");
        assert_eq!(swap(&exe, b"MZ new").unwrap_err(), NOT_WRITABLE);
        assert_eq!(std::fs::read_dir(&d).unwrap().count(), 0);
        let _ = std::fs::remove_dir_all(d);
    }

    #[test]
    fn installed_launcher_is_told_by_its_uninstaller() {
        let d = dir("installed");
        let exe = d.join("BMLauncher.exe");
        assert!(stands_alone(&exe));
        std::fs::write(d.join(UNINSTALLER), b"MZ").unwrap();
        assert!(!stands_alone(&exe));
        let _ = std::fs::remove_dir_all(d);
    }

    #[test]
    fn launcher_knows_which_folder_it_lies_in() {
        let d = dir("place");
        let inside = d.join("downloads").join("BM-Launcher.exe");
        let outside = d.join("games").join("BM-Launcher.exe");
        for exe in [&inside, &outside] {
            std::fs::create_dir_all(exe.parent().unwrap()).unwrap();
            std::fs::write(exe, b"MZ").unwrap();
        }
        let places = [None, Some(d.join("downloads"))];
        assert!(lives_in(&inside, &places));
        assert!(!lives_in(&outside, &places));
        assert!(!lives_in(&outside, &[None]));
        let _ = std::fs::remove_dir_all(d);
    }

    #[test]
    fn links_of_a_living_neighbour_are_not_taken_away() {
        let d = dir("links");
        let own = d.join("own.exe");
        let other = d.join("other.exe");
        let command = format!("\"{}\" \"%1\"", other.display());
        assert!(!someone_else_answers(Some(&command), &own));
        std::fs::write(&other, b"MZ").unwrap();
        assert!(someone_else_answers(Some(&command), &own));
        assert!(!someone_else_answers(Some(&command), &other));
        assert!(!someone_else_answers(None, &own));
        let _ = std::fs::remove_dir_all(d);
    }
}
