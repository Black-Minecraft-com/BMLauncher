use std::sync::atomic::{AtomicBool, Ordering};

pub const LOGIN: &str = "--login-tray";
const DISCORD: &str = "--login-discord";
static SLEEPING: AtomicBool = AtomicBool::new(false);

pub fn login() -> bool {
    std::env::args_os().nth(1).as_deref() == Some(std::ffi::OsStr::new(LOGIN))
}

pub fn sleep() {
    SLEEPING.store(true, Ordering::Release);
    if std::env::args().nth(2).as_deref() == Some(DISCORD) {
        super::start_discord_presence();
    }
}

pub fn sleeping() -> bool {
    SLEEPING.load(Ordering::Acquire)
}

pub fn wake(app: &tauri::AppHandle, quiet: bool) -> bool {
    if !SLEEPING.swap(false, Ordering::AcqRel) {
        return false;
    }
    let handle = app.clone();
    #[cfg(target_os = "macos")]
    let _ = handle.set_activation_policy(tauri::ActivationPolicy::Regular);
    tauri::async_runtime::spawn_blocking(move || {
        super::solo::need_webview();
        super::pulse::start();
        if let Err(error) = crate::open_launcher(&handle, quiet) {
            super::launcher_log::append_line(&format!("Автозапуск: {error}"));
            handle.exit(1);
        }
    });
    true
}

#[derive(serde::Serialize)]
pub struct Options {
    pub(super) enabled: bool,
    discord: bool,
}

#[cfg(any(windows, test))]
fn command(exe: &str, discord: bool) -> String {
    let extra = if discord { DISCORD } else { "" };
    format!("\"{exe}\" {LOGIN} {extra}").trim_end().to_owned()
}

#[cfg(any(target_os = "linux", target_os = "macos", test))]
mod files;

#[cfg(any(target_os = "linux", target_os = "macos"))]
use files as platform;

#[tauri::command]
pub fn login_options() -> Result<Option<Options>, String> {
    if super::paths::DataLayout::current().is_portable() {
        return Ok(None);
    }
    platform::options().map(Some)
}

#[tauri::command]
pub fn login_set(enabled: bool, discord: bool) -> Result<(), String> {
    if !super::paths::DataLayout::current().is_portable() {
        platform::set(enabled, discord)?;
        super::tray::cache_login(enabled);
    }
    Ok(())
}

#[cfg(windows)]
mod platform {
    use super::{command, Options};
    use windows_sys::Win32::Foundation::{ERROR_FILE_NOT_FOUND, ERROR_SUCCESS};
    use windows_sys::Win32::System::Registry::{
        RegDeleteKeyValueW, RegGetValueW, RegSetKeyValueW, HKEY_CURRENT_USER, REG_SZ, RRF_RT_REG_SZ,
    };

    const KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
    const NAME: &str = "BM Launcher";

    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain([0]).collect()
    }

    fn exe() -> Result<String, String> {
        std::env::current_exe()
            .map_err(|e| e.to_string())?
            .into_os_string()
            .into_string()
            .map_err(|_| "Invalid executable path".to_owned())
    }

    pub fn options() -> Result<Options, String> {
        let mut buffer = [0u16; 1024];
        let mut size = std::mem::size_of_val(&buffer) as u32;
        let result = unsafe {
            RegGetValueW(
                HKEY_CURRENT_USER,
                wide(KEY).as_ptr(),
                wide(NAME).as_ptr(),
                RRF_RT_REG_SZ,
                std::ptr::null_mut(),
                buffer.as_mut_ptr().cast(),
                &mut size,
            )
        };
        if !matches!(result, ERROR_SUCCESS | ERROR_FILE_NOT_FOUND) {
            return Err(std::io::Error::from_raw_os_error(result as i32).to_string());
        }
        let saved = String::from_utf16_lossy(&buffer)
            .trim_end_matches('\0')
            .to_owned();
        let path = exe()?;
        let discord = saved == command(&path, true);
        Ok(Options {
            enabled: discord || saved == command(&path, false),
            discord,
        })
    }

    pub fn set(enabled: bool, discord: bool) -> Result<(), String> {
        let key = wide(KEY);
        let name = wide(NAME);
        let result = if enabled {
            let data = wide(&command(&exe()?, discord));
            if data.len() > 260 {
                return Err(std::io::Error::from_raw_os_error(206).to_string());
            }
            unsafe {
                RegSetKeyValueW(
                    HKEY_CURRENT_USER,
                    key.as_ptr(),
                    name.as_ptr(),
                    REG_SZ,
                    data.as_ptr().cast(),
                    (data.len() * 2) as u32,
                )
            }
        } else {
            if !options()?.enabled {
                return Ok(());
            }
            unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, key.as_ptr(), name.as_ptr()) }
        };
        if result == ERROR_SUCCESS || (!enabled && result == ERROR_FILE_NOT_FOUND) {
            Ok(())
        } else {
            Err(std::io::Error::from_raw_os_error(result as i32).to_string())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn login_quotes_the_executable_and_discord_is_optional() {
        let path = r"C:\Игры\BM Launcher.exe";
        assert_eq!(
            command(path, false),
            r#""C:\Игры\BM Launcher.exe" --login-tray"#
        );
        assert_eq!(
            command(path, true),
            r#""C:\Игры\BM Launcher.exe" --login-tray --login-discord"#
        );
    }
}
