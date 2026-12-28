use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindowBuilder};

use crate::launcher::launcher_log;

pub const PREFIX: &str = "logs-";

fn label_for(row_id: &str) -> String {
    let mut out = String::from(PREFIX);
    for b in row_id.bytes() {
        if b.is_ascii_alphanumeric() {
            out.push(b as char);
        } else {
            out.push_str(&format!("_{b:02x}"));
        }
    }
    out
}

fn encode(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    for b in raw.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'.' | b'_' | b'~') {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

pub fn is_log_window(label: &str) -> bool {
    label.starts_with(PREFIX)
}

pub fn any_open(app: &AppHandle) -> bool {
    app.webview_windows().iter().any(|(label, w)| is_log_window(label) && w.is_visible().unwrap_or(false))
}

pub fn close_all(app: &AppHandle) {
    for (label, w) in app.webview_windows() {
        if is_log_window(&label) {
            let _ = w.close();
        }
    }
}

pub fn open(app: &AppHandle, row_id: &str) -> Result<(), String> {
    let row_id = row_id.trim();
    if row_id.is_empty() {
        return Err("Не понял, для какой сборки открыть логи".into());
    }
    let label = label_for(row_id);
    if let Some(w) = app.get_webview_window(&label) {
        let _ = w.unminimize();
        let _ = w.show();
        let _ = w.set_focus();
        return Ok(());
    }
    let url = format!("logwindow?row={}", encode(row_id));
    let w = WebviewWindowBuilder::new(app, &label, WebviewUrl::App(url.into()))
        .title("Логи — BM Launcher")
        .inner_size(1000.0, 660.0)
        .min_inner_size(640.0, 420.0)
        .decorations(false)
        .resizable(true)
        .disable_drag_drop_handler()
        .background_color(tauri::window::Color(0x16, 0x18, 0x1c, 0xff))
        .data_directory(crate::launcher::webview_dir());
    #[cfg(target_os = "macos")]
    let w = w
        .decorations(true)
        .title_bar_style(tauri::TitleBarStyle::Overlay)
        .hidden_title(true)
        .traffic_light_position(tauri::LogicalPosition::new(20.0, 23.0));
    let w = w
        .build()
        .map_err(|e| {
            launcher_log::append_line(&format!("Окно логов: не открылось — {e}"));
            format!("Не получилось открыть окно логов: {e}")
        })?;
    let _ = w.set_zoom(1.2);
    crate::launcher::hide_browser_keys(&w);
    launcher_log::append_line(&format!("Окно логов: открыл для {row_id}"));
    Ok(())
}

#[tauri::command]
pub async fn log_window_open(app: AppHandle, row_id: String) -> Result<(), String> {
    open(&app, &row_id)
}
