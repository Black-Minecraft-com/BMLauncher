use std::sync::Mutex;

use serde::Deserialize;
use tauri::menu::{IsMenuItem, Menu, MenuEvent, MenuItem, PredefinedMenuItem, Submenu};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Wry};

use crate::launcher::window_keeper::WindowKeeper;
use crate::launcher::{game_focus, install_control, launcher_log};

const TRAY_ID: &str = "bm-tray";
const OPEN_ID: &str = "tray-open";
const QUIT_ID: &str = "tray-quit";
const PLAY_MENU_ID: &str = "tray-play-menu";
const PLAY_PREFIX: &str = "tray-play:";
const PLAY_EVENT: &str = "tray-play";
const GAME_ID: &str = "tray-game";
const FRIENDS_ID: &str = "tray-friends";
const SETTINGS_ID: &str = "tray-settings";
const GO_EVENT: &str = "tray-go";
const MAX_RECENT: usize = 6;
const MAX_LABEL_CHARS: usize = 48;

#[derive(Debug, Clone, serde::Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TrayRecent {
    pub row_id: String,
    pub label: String,
}

#[derive(Debug, Clone, serde::Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TrayMenuSpec {
    pub open: String,
    pub play: String,
    pub quit: String,
    #[serde(default = "default_hidden")]
    pub hidden: String,
    #[serde(default)]
    pub recent: Vec<TrayRecent>,
    #[serde(default)]
    pub last: Option<String>,
    #[serde(default)]
    pub game: String,
    #[serde(default)]
    pub friends: String,
    #[serde(default)]
    pub settings: String,
}

#[derive(Debug, PartialEq)]
enum Middle {
    ShowGame,
    Play(String),
    Open,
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
            last: None,
            game: "Показать игру".into(),
            friends: "Друзья".into(),
            settings: "Настройки".into(),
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

    fn middle(&self, game_running: bool) -> Middle {
        if game_running {
            return Middle::ShowGame;
        }
        match self.last.as_deref().map(str::trim).filter(|id| !id.is_empty()) {
            Some(id) => Middle::Play(id.to_string()),
            None => Middle::Open,
        }
    }

    fn build_menu(&self, app: &AppHandle, game_running: bool) -> tauri::Result<Menu<Wry>> {
        let item = |id: &str, text: &str| MenuItem::with_id(app, id, text, true, None::<&str>);
        let open = MenuItem::with_id(app, OPEN_ID, &self.open, true, None::<&str>)?;
        let quit = MenuItem::with_id(app, QUIT_ID, &self.quit, true, None::<&str>)?;
        let first_sep = PredefinedMenuItem::separator(app)?;
        let last_sep = PredefinedMenuItem::separator(app)?;
        let menu = Menu::with_items(app, &[&open])?;
        if game_running && !self.game.is_empty() {
            menu.append(&item(GAME_ID, &self.game)?)?;
        }
        menu.append(&first_sep)?;
        let games = self
            .recent
            .iter()
            .map(|r| MenuItem::with_id(app, format!("{PLAY_PREFIX}{}", r.row_id), &r.label, true, None::<&str>))
            .collect::<tauri::Result<Vec<_>>>()?;
        let refs: Vec<&dyn IsMenuItem<Wry>> = games.iter().map(|g| g as &dyn IsMenuItem<Wry>).collect();
        if !refs.is_empty() {
            menu.append(&Submenu::with_id_and_items(app, PLAY_MENU_ID, &self.play, true, &refs)?)?;
        }
        for (id, text) in [(FRIENDS_ID, &self.friends), (SETTINGS_ID, &self.settings)] {
            if !text.is_empty() {
                menu.append(&item(id, text)?)?;
            }
        }
        menu.append_items(&[&last_sep, &quit])?;
        Ok(menu)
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

static PENDING: Mutex<Option<(String, String)>> = Mutex::new(None);

#[tauri::command]
pub fn tray_pending() -> Option<(String, String)> {
    PENDING.lock().ok()?.take()
}

fn dispatch(app: &AppHandle, event: &str, value: &str) {
    if super::startup::sleeping() {
        if let Ok(mut pending) = PENDING.lock() {
            *pending = Some((event.to_owned(), value.to_owned()));
        }
        WindowKeeper::reveal(app);
    } else {
        WindowKeeper::reveal(app);
        let _ = app.emit(event, value.to_owned());
    }
}

fn play(app: &AppHandle, row_id: &str) {
    dispatch(app, PLAY_EVENT, row_id);
}

fn go(app: &AppHandle, place: &str) {
    dispatch(app, GO_EVENT, place);
}

fn on_menu_event(app: &AppHandle, event: MenuEvent) {
    let id = event.id().as_ref();
    match id {
        OPEN_ID => WindowKeeper::reveal(app),
        QUIT_ID => WindowKeeper::quit(app),
        GAME_ID => game_focus::show_running(app),
        FRIENDS_ID => go(app, "friends"),
        SETTINGS_ID => go(app, "settings"),
        _ => {
            if let Some(row_id) = id.strip_prefix(PLAY_PREFIX) {
                play(app, row_id);
            }
        }
    }
}

fn on_icon_event(app: &AppHandle, event: TrayIconEvent) {
    let TrayIconEvent::Click { button, button_state: MouseButtonState::Up, .. } = event else { return };
    match button {
        MouseButton::Left => WindowKeeper::reveal(app),
        MouseButton::Middle => match current_spec().middle(install_control::game_running()) {
            Middle::ShowGame => game_focus::show_running(app),
            Middle::Play(row_id) => play(app, &row_id),
            Middle::Open => WindowKeeper::reveal(app),
        },
        MouseButton::Right => {}
    }
}

fn cache_path() -> Option<std::path::PathBuf> {
    Some(super::paths::launcher_settings_dir().ok()?.join("login-tray.json"))
}

pub fn cache_login(enabled: bool) {
    let Some(path) = cache_path() else { return };
    if !enabled {
        let _ = std::fs::remove_file(path);
    } else if let Ok(data) = serde_json::to_vec(&current_spec()) {
        let _ = std::fs::write(path, data);
    }
}

pub fn install(app: &AppHandle) -> tauri::Result<()> {
    if super::startup::sleeping() {
        let saved = cache_path().and_then(|p| std::fs::read(p).ok())
            .and_then(|data| serde_json::from_slice::<TrayMenuSpec>(&data).ok());
        if let (Some(spec), Ok(mut slot)) = (saved, SPEC.lock()) {
            *slot = Some(spec.sanitized());
        }
    }
    let menu = current_spec().build_menu(app, install_control::game_running())?;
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
    if super::startup::login_options().ok().flatten().is_some_and(|options| options.enabled) {
        cache_login(true);
    }
    rebuild(app, &spec)
}

fn rebuild(app: &AppHandle, spec: &TrayMenuSpec) -> Result<(), String> {
    let Some(tray) = app.tray_by_id(TRAY_ID) else {
        return Ok(());
    };
    let menu = spec.build_menu(app, install_control::game_running()).map_err(|e| e.to_string())?;
    tray.set_menu(Some(menu)).map_err(|e| e.to_string())
}

pub fn games_changed(app: &AppHandle) {
    if let Err(e) = rebuild(app, &current_spec()) {
        launcher_log::append_line(&format!("Меню у часов не обновилось: {e}"));
    }
}

pub fn set_visible(app: &AppHandle, visible: bool) {
    if let Some(tray) = app.tray_by_id(TRAY_ID) {
        let _ = tray.set_visible(visible);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn login_menu_keeps_localized_labels_and_the_last_game() {
        let menu = TrayMenuSpec {
            open: "Open".into(),
            last: Some("world".into()),
            recent: vec![TrayRecent { row_id: "world".into(), label: "Мой мир".into() }],
            ..TrayMenuSpec::default()
        };
        let bytes = serde_json::to_vec(&menu).unwrap();
        let loaded = serde_json::from_slice::<TrayMenuSpec>(&bytes).unwrap().sanitized();
        assert_eq!(loaded.open, "Open");
        assert_eq!(loaded.recent[0].label, "Мой мир");
        assert_eq!(loaded.middle(false), Middle::Play("world".into()));
    }

    #[test]
    fn middle_button_never_starts_a_second_game() {
        let spec = |last: Option<&str>| TrayMenuSpec { last: last.map(Into::into), ..TrayMenuSpec::default() };
        assert_eq!(spec(Some("row")).middle(true), Middle::ShowGame);
        assert_eq!(spec(Some("row")).middle(false), Middle::Play("row".into()));
        assert_eq!(spec(None).middle(true), Middle::ShowGame);
        assert_eq!(spec(None).middle(false), Middle::Open);
        assert_eq!(spec(Some(" ")).middle(false), Middle::Open);
    }
}
