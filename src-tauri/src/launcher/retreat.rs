use serde::{Deserialize, Serialize};
use tauri::AppHandle;
use tauri_plugin_notification::NotificationExt;

use crate::launcher::{console_bus, install_control, launcher_log, paths, tray, WindowKeeper};

const HINT_MARK: &str = "tray-hint-shown";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Retreat {
    Tray,
    Minimize,
    Stay,
    Close,
    #[serde(skip)]
    AtOnce,
}

impl Default for Retreat {
    fn default() -> Self {
        if cfg!(target_os = "linux") {
            Self::Minimize
        } else {
            Self::Tray
        }
    }
}

impl Retreat {
    pub fn parse(text: &str) -> Option<Self> {
        match text.trim().to_ascii_lowercase().as_str() {
            "tray" => Some(Self::Tray),
            "minimize" => Some(Self::Minimize),
            "stay" => Some(Self::Stay),
            "close" => Some(Self::Close),
            _ => None,
        }
    }

    pub fn saved(chosen: Option<&str>, old_switch: Option<&str>) -> Self {
        let old = old_switch.is_some_and(|v| v.trim().eq_ignore_ascii_case("true"));
        chosen.and_then(Self::parse).unwrap_or(if old { Self::Tray } else { Self::default() })
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Tray | Self::AtOnce => "tray",
            Self::Minimize => "minimize",
            Self::Stay => "stay",
            Self::Close => "close",
        }
    }

    pub fn waits_for_window(self) -> bool {
        matches!(self, Self::Tray | Self::Minimize | Self::Close)
    }

    pub fn when_game_is_open(self, app: &AppHandle, pid: u32) {
        if !self.waits_for_window() || !install_control::is_running(pid) {
            return;
        }
        if self == Self::Close {
            WindowKeeper::leave_game_alone(app, pid);
            return;
        }
        if console_bus::downloading() {
            launcher_log::append_line("Окно: игра открылась, но лаунчер ещё качает — не прячу");
            return;
        }
        if WindowKeeper::step_aside(app, self == Self::Minimize) && self == Self::Tray {
            tell_once(app);
        }
    }
}

fn tell_once(app: &AppHandle) {
    let Ok(mark) = paths::launcher_settings_dir().map(|d| d.join(HINT_MARK)) else {
        return;
    };
    if mark.exists() {
        return;
    }
    match app.notification().builder().title("BM Launcher").body(tray::hidden_text()).show() {
        Ok(()) => {
            let _ = std::fs::write(mark, b"1");
        }
        Err(e) => launcher_log::append_line(&format!("Окно: не получилось показать подсказку про трей — {e}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn choice_beats_the_old_switch() {
        assert_eq!(Retreat::saved(Some("stay"), Some("true")), Retreat::Stay);
        assert_eq!(Retreat::saved(Some("minimize"), None), Retreat::Minimize);
        assert_eq!(Retreat::saved(None, Some("true")), Retreat::Tray);
        assert_eq!(Retreat::saved(None, None), Retreat::default());
        assert_eq!(Retreat::saved(Some("???"), None), Retreat::default());
    }

    #[test]
    fn names_survive_saving() {
        for r in [Retreat::Tray, Retreat::Minimize, Retreat::Stay, Retreat::Close] {
            assert_eq!(Retreat::parse(r.name()), Some(r));
        }
    }

    #[test]
    fn only_quiet_shortcut_hides_before_the_window() {
        assert!(!Retreat::AtOnce.waits_for_window());
        assert!(Retreat::Tray.waits_for_window() && Retreat::Minimize.waits_for_window() && Retreat::Close.waits_for_window());
        assert!(!Retreat::Stay.waits_for_window());
    }
}
