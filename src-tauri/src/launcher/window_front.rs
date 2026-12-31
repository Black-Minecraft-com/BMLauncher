use tauri::{LogicalPosition, LogicalSize, WebviewWindow};

use crate::launcher::window_seat;

#[cfg_attr(not(any(test, target_os = "linux")), allow(dead_code))]
const CORNER: i32 = 14;

fn fitting(area: LogicalSize<f64>) -> LogicalSize<f64> {
    LogicalSize::new((area.width * 0.86).clamp(1000.0, 1720.0).min(area.width), (area.height * 0.88).clamp(640.0, 1080.0).min(area.height))
}

#[cfg_attr(not(any(test, target_os = "linux")), allow(dead_code))]
fn middle(corner: LogicalPosition<f64>, area: LogicalSize<f64>, size: LogicalSize<f64>) -> LogicalPosition<f64> {
    LogicalPosition::new(corner.x + ((area.width - size.width) / 2.0).max(0.0), corner.y + ((area.height - size.height) / 2.0).max(0.0))
}

pub fn place(w: &WebviewWindow) {
    if window_seat::restore(w) {
        return;
    }
    let Ok(Some(monitor)) = w.current_monitor() else { return };
    let scale = monitor.scale_factor();
    let area = monitor.work_area().size.to_logical::<f64>(scale);
    let size = fitting(area);
    let _ = w.set_size(size);
    #[cfg(target_os = "linux")]
    let _ = w.set_position(middle(monitor.work_area().position.to_logical::<f64>(scale), area, size));
    #[cfg(not(target_os = "linux"))]
    let _ = w.center();
}

#[cfg(not(target_os = "linux"))]
pub fn bring(w: &WebviewWindow) -> bool {
    let shown = w.show().is_ok();
    let _ = w.unminimize();
    let _ = w.set_focus();
    shown
}

#[cfg(target_os = "linux")]
pub fn bring(w: &WebviewWindow) -> bool {
    let target = w.clone();
    w.run_on_main_thread(move || {
        use gtk::prelude::*;
        let Ok(window) = target.gtk_window() else { return };
        let wayland = window.display().type_().name() == "GdkWaylandDisplay";
        if wayland && window.is_visible() && !window.is_active() {
            window.hide();
        }
        window.show_all();
        window.deiconify();
        window.present();
    })
    .is_ok()
}

#[cfg_attr(not(any(test, target_os = "linux")), allow(dead_code))]
fn cut(row: i32) -> i32 {
    let (r, up) = (CORNER as f64, CORNER as f64 - row as f64 - 0.5);
    (r - (r * r - up * up).sqrt()).round() as i32
}

#[cfg(not(target_os = "linux"))]
pub fn round_corners(_w: &WebviewWindow) {}

#[cfg(target_os = "linux")]
pub fn round_corners(w: &WebviewWindow) {
    let target = w.clone();
    let _ = w.run_on_main_thread(move || {
        use gtk::prelude::*;
        let Ok(window) = target.gtk_window() else { return };
        window.connect_size_allocate(|window, _| shape(window));
        window.connect_window_state_event(|window, _| {
            shape(window);
            gtk::glib::Propagation::Proceed
        });
        shape(&window);
    });
}

#[cfg(target_os = "linux")]
fn shape(window: &gtk::ApplicationWindow) {
    use gtk::cairo::{RectangleInt, Region};
    use gtk::gdk::WindowState;
    use gtk::prelude::*;
    let filled = WindowState::MAXIMIZED | WindowState::FULLSCREEN | WindowState::TILED;
    if window.window().is_some_and(|w| w.state().intersects(filled)) {
        window.shape_combine_region(None);
        return;
    }
    let (width, height) = (window.allocated_width(), window.allocated_height());
    if width <= CORNER * 2 || height <= CORNER * 2 {
        return;
    }
    let mut parts = vec![RectangleInt::new(0, CORNER, width, height - CORNER * 2)];
    for row in 0..CORNER {
        let side = cut(row);
        parts.push(RectangleInt::new(side, row, width - side * 2, 1));
        parts.push(RectangleInt::new(side, height - 1 - row, width - side * 2, 1));
    }
    window.shape_combine_region(Some(&Region::create_rectangles(&parts)));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn corners_are_round_and_end_smoothly() {
        let cuts: Vec<i32> = (0..CORNER).map(cut).collect();
        assert!(cuts.windows(2).all(|p| p[0] >= p[1]) && cuts[0] > 5 && cuts[CORNER as usize - 1] == 0, "{cuts:?}");
    }

    #[test]
    fn window_opens_in_the_middle_and_never_leaves_the_screen() {
        for (width, height) in [(1858.0, 1048.0), (1304.0, 736.0), (900.0, 600.0), (3840.0, 2100.0)] {
            let (corner, area) = (LogicalPosition::new(62.0, 32.0), LogicalSize::new(width, height));
            let size = fitting(area);
            let at = middle(corner, area, size);
            let (left, right) = (at.x - corner.x, corner.x + area.width - at.x - size.width);
            let (top, bottom) = (at.y - corner.y, corner.y + area.height - at.y - size.height);
            assert!(left >= 0.0 && top >= 0.0 && (left - right).abs() < 1.0 && (top - bottom).abs() < 1.0, "{width}x{height}");
        }
    }
}
