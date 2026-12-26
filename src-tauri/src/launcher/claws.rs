use std::path::PathBuf;
use std::sync::atomic::{AtomicU8, Ordering};

use tauri::image::Image;

use super::paths;
use super::{shortcuts, tray};

const CHOICE_FILE: &str = "app-icon.txt";
const DRAGON: &str = "dragon";
const UNREAD: u8 = 0;
const BLOCK_ON: u8 = 1;
const DRAGON_ON: u8 = 2;
static CHOICE: AtomicU8 = AtomicU8::new(UNREAD);

macro_rules! art {
    ($folder:literal: $($size:literal),*) => { [$(($size, include_bytes!(concat!("../../icons/", $folder, "/", $size, ".rgba")) as &[u8])),*] };
}

type Art = [(u32, &'static [u8]); 14];
const ART: Art = art!["claws": 16, 20, 24, 28, 30, 32, 36, 40, 42, 48, 60, 64, 72, 96];
const DRAGON_ART: Art = art!["dragon": 16, 20, 24, 28, 30, 32, 36, 40, 42, 48, 60, 64, 72, 96];

const TRAY: f64 = 16.0;
#[cfg(any(windows, test))]
const TASKBAR: f64 = 24.0;

fn choice_file() -> Result<PathBuf, String> {
    Ok(paths::app_dir()?.join(CHOICE_FILE))
}

pub fn is_dragon() -> bool {
    if CHOICE.load(Ordering::Relaxed) == UNREAD {
        let dragon = choice_file().ok().and_then(|f| std::fs::read_to_string(f).ok()).is_some_and(|s| s.trim() == DRAGON);
        CHOICE.store(if dragon { DRAGON_ON } else { BLOCK_ON }, Ordering::Relaxed);
    }
    CHOICE.load(Ordering::Relaxed) == DRAGON_ON
}

#[tauri::command]
pub fn app_icon_state() -> bool {
    is_dragon()
}

#[tauri::command]
pub async fn app_icon_choose(app: tauri::AppHandle, dragon: bool) -> Result<(), String> {
    use tauri::Manager;
    let file = choice_file()?;
    if dragon {
        std::fs::write(&file, DRAGON).map_err(|e| format!("Выбор иконки не сохранился: {e}"))?;
    } else if file.exists() {
        std::fs::remove_file(&file).map_err(|e| format!("Выбор иконки не сохранился: {e}"))?;
    }
    CHOICE.store(if dragon { DRAGON_ON } else { BLOCK_ON }, Ordering::Relaxed);
    #[cfg(not(target_os = "macos"))]
    for window in app.webview_windows().values() {
        window.set_icon(for_window()).map_err(|e| e.to_string())?;
    }
    tray::redraw(&app)?;
    tokio::task::spawn_blocking(move || shortcuts::follow_icon(dragon)).await.map_err(|e| e.to_string())
}

fn nearest(px: u32) -> (u32, &'static [u8]) {
    nearest_in(if is_dragon() { DRAGON_ART } else { ART }, px)
}

fn nearest_in(art: Art, px: u32) -> (u32, &'static [u8]) {
    art.into_iter().find(|(size, _)| *size >= px).unwrap_or(art[art.len() - 1])
}

fn image(px: u32) -> Image<'static> {
    let (size, rgba) = nearest(px);
    Image::new(rgba, size, size)
}

fn scaled(base: f64, scale: f64) -> u32 {
    (base * scale).round() as u32
}

#[cfg(windows)]
fn screen_scale() -> f64 {
    use windows_sys::Win32::UI::WindowsAndMessaging::{GetSystemMetrics, SM_CXSMICON};
    let small = unsafe { GetSystemMetrics(SM_CXSMICON) };
    if small > 0 { f64::from(small) / TRAY } else { 1.0 }
}

pub fn for_tray() -> Image<'static> {
    #[cfg(windows)]
    let px = scaled(TRAY, screen_scale());
    #[cfg(not(windows))]
    let px = scaled(TRAY, 3.0);
    image(px)
}

#[cfg(windows)]
fn for_window() -> Image<'static> {
    image(scaled(TASKBAR, screen_scale()))
}

#[cfg(all(not(windows), not(target_os = "macos")))]
fn for_window() -> Image<'static> {
    image(ART[ART.len() - 1].0)
}

#[cfg(windows)]
pub fn set_default<R: tauri::Runtime>(context: &mut tauri::Context<R>) {
    context.set_default_window_icon(Some(for_window()));
}

#[cfg(all(not(windows), not(target_os = "macos")))]
pub fn set_default<R: tauri::Runtime>(context: &mut tauri::Context<R>) {
    if is_dragon() {
        context.set_default_window_icon(Some(for_window()));
    }
}

#[cfg(target_os = "macos")]
pub fn set_default<R: tauri::Runtime>(_context: &mut tauri::Context<R>) {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_picture_is_whole() {
        for (size, rgba) in ART.into_iter().chain(DRAGON_ART) {
            assert_eq!(rgba.len(), (size * size * 4) as usize, "{size}");
        }
    }

    #[test]
    fn common_screen_scales_get_an_exact_picture() {
        for scale in [1.0, 1.25, 1.5, 1.75, 2.0, 2.5, 3.0] {
            for base in [TRAY, TASKBAR] {
                for art in [ART, DRAGON_ART] {
                    assert_eq!(nearest_in(art, scaled(base, scale)).0, scaled(base, scale), "{base} x{scale}");
                }
            }
        }
    }
}
