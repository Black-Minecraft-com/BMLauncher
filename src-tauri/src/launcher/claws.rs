use tauri::image::Image;

macro_rules! art {
    ($($size:literal),*) => { [$(($size, include_bytes!(concat!("../../icons/claws/", $size, ".rgba")) as &[u8])),*] };
}

const ART: [(u32, &[u8]); 14] = art![16, 20, 24, 28, 30, 32, 36, 40, 42, 48, 60, 64, 72, 96];

const TRAY: f64 = 16.0;
#[cfg(any(windows, test))]
const TASKBAR: f64 = 24.0;

fn nearest(px: u32) -> (u32, &'static [u8]) {
    ART.into_iter().find(|(size, _)| *size >= px).unwrap_or(ART[ART.len() - 1])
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
pub fn set_default<R: tauri::Runtime>(context: &mut tauri::Context<R>) {
    context.set_default_window_icon(Some(image(scaled(TASKBAR, screen_scale()))));
}

#[cfg(not(windows))]
pub fn set_default<R: tauri::Runtime>(_context: &mut tauri::Context<R>) {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_picture_is_whole() {
        for (size, rgba) in ART {
            assert_eq!(rgba.len(), (size * size * 4) as usize, "{size}");
        }
    }

    #[test]
    fn common_screen_scales_get_an_exact_picture() {
        for scale in [1.0, 1.25, 1.5, 1.75, 2.0, 2.5, 3.0] {
            for base in [TRAY, TASKBAR] {
                assert_eq!(nearest(scaled(base, scale)).0, scaled(base, scale), "{base} x{scale}");
            }
        }
    }
}
