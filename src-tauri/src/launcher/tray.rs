use std::sync::Mutex;

use serde::Deserialize;
use tauri::menu::{IsMenuItem, Menu, MenuEvent, MenuItem, PredefinedMenuItem, Submenu};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Wry};

use crate::launcher::window_keeper::WindowKeeper;

const TRAY_ID: &str = "bm-tray";
const OPEN_ID: &str = "tray-open";
const QUIT_ID: &str = "tray-quit";
const PLAY_MENU_ID: &str = "tray-play-menu";
const PLAY_PREFIX: &str = "tray-play:";
const PLAY_EVENT: &str = "tray-play";
const MAX_RECENT: usize = 6;
const MAX_LABEL_CHARS: usize = 48;

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TrayRecent {
    pub row_id: String,
    pub label: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TrayMenuSpec {
    pub open: String,
    pub play: String,
    pub quit: String,
    #[serde(default = "default_hidden")]
    pub hidden: String,
    #[serde(default)]
    pub recent: Vec<TrayRecent>,
}

fn default_hidden() -> String {
    "Я спрятался к часам, загляни под стрелочку. Закроешь игру, и я вернусь. А ещё меня можно вытащить мышкой на панель.".into()
}

pub fn hidden_text() -> String {
    current_spec().hidden
}

impl Default for TrayMenuSpec {
    fn default() -> Self {
        Self {
            open: "Открыть BM Launcher".into(),
            play: "Играть".into(),
            quit: "Выход".into(),
            hidden: default_hidden(),
            recent: Vec::new(),
        }
    }
}

impl TrayMenuSpec {
    fn sanitized(mut self) -> Self {
        self.recent.retain(|r| !r.row_id.trim().is_empty() && !r.label.trim().is_empty());
        self.recent.truncate(MAX_RECENT);
        for r in &mut self.recent {
            r.label = short_label(r.label.trim());
        }
        self
    }

    fn build_menu(&self, app: &AppHandle) -> tauri::Result<Menu<Wry>> {
        let open = MenuItem::with_id(app, OPEN_ID, &self.open, true, None::<&str>)?;
        let quit = MenuItem::with_id(app, QUIT_ID, &self.quit, true, None::<&str>)?;
        let first_sep = PredefinedMenuItem::separator(app)?;
        let last_sep = PredefinedMenuItem::separator(app)?;
        if self.recent.is_empty() {
            return Menu::with_items(app, &[&open, &first_sep, &quit]);
        }
        let games = self
            .recent
            .iter()
            .map(|r| MenuItem::with_id(app, format!("{PLAY_PREFIX}{}", r.row_id), &r.label, true, None::<&str>))
            .collect::<tauri::Result<Vec<_>>>()?;
        let refs: Vec<&dyn IsMenuItem<Wry>> = games.iter().map(|g| g as &dyn IsMenuItem<Wry>).collect();
        let play = Submenu::with_id_and_items(app, PLAY_MENU_ID, &self.play, true, &refs)?;
        Menu::with_items(app, &[&open, &first_sep, &play, &last_sep, &quit])
    }
}

fn short_label(s: &str) -> String {
    if s.chars().count() <= MAX_LABEL_CHARS {
        return s.to_string();
    }
    let cut: String = s.chars().take(MAX_LABEL_CHARS - 1).collect();
    format!("{}…", cut.trim_end())
}

static SPEC: Mutex<Option<TrayMenuSpec>> = Mutex::new(None);

fn current_spec() -> TrayMenuSpec {
    SPEC.lock().ok().and_then(|g| g.clone()).unwrap_or_default()
}

fn on_menu_event(app: &AppHandle, event: MenuEvent) {
    let id = event.id().as_ref();
    match id {
        OPEN_ID => WindowKeeper::reveal(app),
        QUIT_ID => WindowKeeper::quit(app),
        _ => {
            if let Some(row_id) = id.strip_prefix(PLAY_PREFIX) {
                WindowKeeper::reveal(app);
                let _ = app.emit(PLAY_EVENT, row_id.to_string());
            }
        }
    }
}

fn on_icon_event(app: &AppHandle, event: TrayIconEvent) {
    if let TrayIconEvent::Click {
        button: MouseButton::Left,
        button_state: MouseButtonState::Up,
        ..
    } = event
    {
        WindowKeeper::reveal(app);
    }
}

pub fn install(app: &AppHandle) -> tauri::Result<()> {
    let menu = current_spec().build_menu(app)?;
    let builder = TrayIconBuilder::with_id(TRAY_ID)
        .tooltip("BM Launcher")
        .icon(crate::launcher::claws::for_tray())
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(on_menu_event)
        .on_tray_icon_event(|tray, event| on_icon_event(tray.app_handle(), event));
    builder.build(app)?;
    Ok(())
}

pub fn redraw(app: &AppHandle) -> Result<(), String> {
    let Some(tray) = app.tray_by_id(TRAY_ID) else { return Ok(()) };
    tray.set_icon(Some(crate::launcher::claws::for_tray())).map_err(|e| e.to_string())
}

pub fn sync(app: &AppHandle, spec: TrayMenuSpec) -> Result<(), String> {
    let spec = spec.sanitized();
    if let Ok(mut guard) = SPEC.lock() {
        *guard = Some(spec.clone());
    }
    let Some(tray) = app.tray_by_id(TRAY_ID) else {
        return Ok(());
    };
    let menu = spec.build_menu(app).map_err(|e| e.to_string())?;
    tray.set_menu(Some(menu)).map_err(|e| e.to_string())
}

pub fn set_visible(app: &AppHandle, visible: bool) {
    if let Some(tray) = app.tray_by_id(TRAY_ID) {
        let _ = tray.set_visible(visible);
    }
}
