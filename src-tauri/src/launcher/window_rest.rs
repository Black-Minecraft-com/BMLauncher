use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use tauri::{AppHandle, Emitter, Manager, WebviewWindow};

use crate::launcher::launcher_log;

const MAIN_WINDOW: &str = "main";
const SETTLE: Duration = Duration::from_millis(1500);

static AWAY: AtomicBool = AtomicBool::new(false);
static LOOKING: AtomicBool = AtomicBool::new(false);

fn out_of_sight(w: &WebviewWindow) -> bool {
    !w.is_visible().unwrap_or(true) || w.is_minimized().unwrap_or(false)
}

pub fn look(app: &AppHandle) {
    if LOOKING.swap(true, Ordering::SeqCst) {
        return;
    }
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        if !AWAY.load(Ordering::SeqCst) {
            tokio::time::sleep(SETTLE).await;
        }
        LOOKING.store(false, Ordering::SeqCst);
        let Some(w) = app.get_webview_window(MAIN_WINDOW) else { return };
        let away = out_of_sight(&w);
        if AWAY.swap(away, Ordering::SeqCst) == away {
            return;
        }
        let _ = w.emit("window-away", away);
        spare_memory(&w, away);
        launcher_log::append_line(if away { "Окно: спрятано, отдаю память" } else { "Окно: снова на виду, память как обычно" });
    });
}

#[cfg(windows)]
fn spare_memory(w: &WebviewWindow, away: bool) {
    let _ = w.with_webview(move |wv| unsafe {
        use webview2_com::Microsoft::Web::WebView2::Win32::{
            ICoreWebView2_19, COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW, COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL,
        };
        use windows_core::Interface;
        let Ok(core) = wv.controller().CoreWebView2() else { return };
        let Ok(core) = core.cast::<ICoreWebView2_19>() else { return };
        let level = if away { COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW } else { COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL };
        let _ = core.SetMemoryUsageTargetLevel(level);
    });
}

#[cfg(not(windows))]
fn spare_memory(_w: &WebviewWindow, _away: bool) {}
