use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager, PhysicalPosition, PhysicalSize, WebviewWindow};

use crate::launcher::{launcher_log, paths};

const MAIN_WINDOW: &str = "main";
const SEAT_FILE: &str = "window.json";
const SETTLE: Duration = Duration::from_millis(700);
const SLACK: i32 = 16;

static WAITING: AtomicBool = AtomicBool::new(false);

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
struct Seat {
    x: i32,
    y: i32,
    width: u32,
    height: u32,
    #[serde(default)]
    maximized: bool,
}

#[derive(Debug, Clone, Copy)]
struct Area {
    x: i32,
    y: i32,
    width: u32,
    height: u32,
}

impl Seat {
    fn shared_with(&self, area: &Area) -> i64 {
        let along = |a: i32, a_len: u32, b: i32, b_len: u32| (a as i64 + a_len as i64).min(b as i64 + b_len as i64) - (a.max(b) as i64);
        along(self.x, self.width, area.x, area.width).max(0) * along(self.y, self.height, area.y, area.height).max(0)
    }

    fn fit(self, areas: &[Area]) -> Option<Self> {
        let area = areas.iter().filter(|a| self.shared_with(a) > 0).max_by_key(|a| self.shared_with(a))?;
        let keep = |at: i32, len: u32, from: i32, room: u32| {
            let last = (from + room as i32 - len as i32).max(from);
            if at < from - SLACK { from } else if at > last + SLACK { last } else { at }
        };
        let (width, height) = (self.width.min(area.width), self.height.min(area.height));
        Some(Self { x: keep(self.x, width, area.x, area.width), y: keep(self.y, height, area.y, area.height), width, height, ..self })
    }
}

fn seat_file() -> Result<PathBuf, String> {
    Ok(paths::launcher_settings_dir()?.join(SEAT_FILE))
}

fn load() -> Option<Seat> {
    let raw = std::fs::read_to_string(seat_file().ok()?).ok()?;
    serde_json::from_str::<Seat>(&raw).ok().filter(|s| s.width > 0 && s.height > 0)
}

fn save(seat: &Seat) -> Result<(), String> {
    let path = seat_file()?;
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    std::fs::write(path, serde_json::to_vec(seat).map_err(|e| e.to_string())?).map_err(|e| e.to_string())
}

fn seen(w: &WebviewWindow) -> Option<Seat> {
    if !w.is_visible().ok()? || w.is_minimized().ok()? || w.is_fullscreen().ok()? {
        return None;
    }
    if w.is_maximized().ok()? {
        return load().map(|s| Seat { maximized: true, ..s });
    }
    let (at, size) = (w.outer_position().ok()?, w.inner_size().ok()?);
    Some(Seat { x: at.x, y: at.y, width: size.width, height: size.height, maximized: false })
}

pub fn note(app: &AppHandle) {
    if WAITING.swap(true, Ordering::SeqCst) {
        return;
    }
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(SETTLE).await;
        WAITING.store(false, Ordering::SeqCst);
        let Some(seat) = app.get_webview_window(MAIN_WINDOW).and_then(|w| seen(&w)) else { return };
        if load() == Some(seat) {
            return;
        }
        if let Err(e) = save(&seat) {
            launcher_log::append_line(&format!("Окно: не запомнил место — {e}"));
        }
    });
}

pub fn restore(w: &WebviewWindow) -> bool {
    let areas: Vec<Area> = w
        .available_monitors()
        .unwrap_or_default()
        .iter()
        .map(|m| m.work_area())
        .map(|a| Area { x: a.position.x, y: a.position.y, width: a.size.width, height: a.size.height })
        .collect();
    let Some(seat) = load().and_then(|s| s.fit(&areas)) else { return false };
    let _ = w.set_size(PhysicalSize::new(seat.width, seat.height));
    let _ = w.set_position(PhysicalPosition::new(seat.x, seat.y));
    if seat.maximized {
        let _ = w.maximize();
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    const LAPTOP: Area = Area { x: 62, y: 32, width: 1858, height: 1048 };
    const SEAT: Seat = Seat { x: 187, y: 62, width: 1598, height: 922, maximized: false };

    #[test]
    fn window_comes_back_exactly_where_it_was() {
        assert_eq!(SEAT.fit(&[LAPTOP]), Some(SEAT));
        let snapped = Seat { x: 55, y: 32, width: 936, ..SEAT };
        assert_eq!(snapped.fit(&[LAPTOP]), Some(snapped));
    }

    #[test]
    fn window_never_hangs_off_the_screen() {
        let low = Seat { x: 900, y: 700, ..SEAT };
        assert_eq!(low.fit(&[LAPTOP]), Some(Seat { x: 322, y: 158, ..SEAT }));
        let small = Area { x: 0, y: 0, width: 1366, height: 728 };
        assert_eq!(SEAT.fit(&[small]), Some(Seat { x: 0, y: 0, width: 1366, height: 728, maximized: false }));
    }

    #[test]
    fn unplugged_monitor_means_a_fresh_place() {
        assert_eq!(Seat { x: 2500, ..SEAT }.fit(&[LAPTOP]), None);
        assert_eq!(SEAT.fit(&[]), None);
    }
}
