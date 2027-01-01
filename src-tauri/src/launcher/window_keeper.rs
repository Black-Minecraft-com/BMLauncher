use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::time::Duration;

use tauri::{AppHandle, CloseRequestApi, Emitter, Manager, Window};

use crate::launcher::console_bus;
use crate::launcher::discord;
use crate::launcher::farewell;
use crate::launcher::home;
use crate::launcher::install_control;
use crate::launcher::jobs;
use crate::launcher::launcher_log;
use crate::launcher::log_window;
use crate::launcher::tray;
use crate::launcher::window_front;
use crate::launcher::window_rest;

const MAIN_WINDOW: &str = "main";
const AFTER_DOWNLOADS: Duration = Duration::from_secs(2);
const EXIT_PATIENCE: Duration = Duration::from_secs(20);
const LINGER: Duration = Duration::from_secs(60);

static RUNNING_GAMES: AtomicUsize = AtomicUsize::new(0);
static QUIT_WHEN_IDLE: AtomicBool = AtomicBool::new(false);
static HIDDEN_FOR_GAME: AtomicBool = AtomicBool::new(false);
static SCREEN_READY: AtomicBool = AtomicBool::new(false);
static ASKED: AtomicBool = AtomicBool::new(false);
static TROUBLE_WAITS: AtomicBool = AtomicBool::new(false);

#[derive(Debug, PartialEq, Eq)]
enum After {
    Stay,
    Reveal,
    Exit,
}

struct GameOver {
    left: usize,
    crashed: bool,
    trouble: bool,
    quit: bool,
    hidden_for_game: bool,
    out_of_sight: bool,
}

impl GameOver {
    fn next(&self) -> After {
        if self.left > 0 {
            After::Stay
        } else if self.quit {
            if self.crashed || self.trouble { After::Reveal } else { After::Exit }
        } else if self.hidden_for_game || (self.trouble && self.out_of_sight) {
            After::Reveal
        } else {
            After::Stay
        }
    }
}

pub struct WindowKeeper;

impl WindowKeeper {
    pub fn games_running() -> bool {
        RUNNING_GAMES.load(Ordering::SeqCst) > 0
    }

    pub fn on_close_requested(window: &Window, api: &CloseRequestApi) {
        if window.label() != MAIN_WINDOW {
            return;
        }
        let (close_to_tray, chosen) = home::load_home().map(|h| (h.close_to_tray, h.close_chosen)).unwrap_or((false, true));
        if close_to_tray {
            api.prevent_close();
            let _ = window.hide();
            window_rest::look(window.app_handle());
            return;
        }
        if Self::games_running() {
            api.prevent_close();
            QUIT_WHEN_IDLE.store(true, Ordering::SeqCst);
            discord::refresh();
            let _ = window.hide();
            window_rest::look(window.app_handle());
            return;
        }
        let guarded = jobs::guarded();
        let ask = SCREEN_READY.load(Ordering::SeqCst) && (guarded || !chosen) && !ASKED.swap(true, Ordering::SeqCst);
        if ask && window.emit(if guarded { "close-asked" } else { "close-choice" }, ()).is_ok() {
            api.prevent_close();
            return;
        }
        log_window::close_all(window.app_handle());
    }

    pub fn screen_ready() {
        SCREEN_READY.store(true, Ordering::SeqCst);
        ASKED.store(false, Ordering::SeqCst);
    }

    pub fn close_as_chosen(app: &AppHandle, to_tray: bool) {
        ASKED.store(false, Ordering::SeqCst);
        if !to_tray {
            Self::quit(app);
            return;
        }
        tray::set_visible(app, true);
        if let Some(w) = app.get_webview_window(MAIN_WINDOW) {
            let _ = w.hide();
            window_rest::look(app);
        }
    }

    pub fn finish_downloads_then_quit(app: &AppHandle) {
        if !jobs::unfinished() {
            Self::quit(app);
            return;
        }
        ASKED.store(false, Ordering::SeqCst);
        QUIT_WHEN_IDLE.store(true, Ordering::SeqCst);
        discord::refresh();
        tray::set_visible(app, true);
        if let Some(w) = app.get_webview_window(MAIN_WINDOW) {
            let _ = w.hide();
            window_rest::look(app);
        }
        launcher_log::append_line("Окно: спрятал лаунчер, докачиваю и закроюсь сам");
    }

    pub fn on_downloads_idle(app: &AppHandle) {
        if !QUIT_WHEN_IDLE.load(Ordering::SeqCst) {
            return;
        }
        let app = app.clone();
        tauri::async_runtime::spawn(async move {
            tokio::time::sleep(AFTER_DOWNLOADS).await;
            if QUIT_WHEN_IDLE.load(Ordering::SeqCst) && !Self::games_running() && !jobs::unfinished() {
                if super::friends::Friends::in_call() {
                    Self::reveal(&app);
                    return;
                }
                launcher_log::append_line("Окно: всё докачано, а лаунчер просили закрыть — выхожу");
                Self::exit(&app);
            }
        });
    }

    pub fn reveal(app: &AppHandle) {
        if super::startup::wake(app, false) {
            return;
        }
        if QUIT_WHEN_IDLE.swap(false, Ordering::SeqCst) {
            discord::refresh();
        }
        HIDDEN_FOR_GAME.store(false, Ordering::SeqCst);
        let handle = app.clone();
        let shown = app.run_on_main_thread(move || {
            tray::set_visible(&handle, true);
            let Some(w) = handle.get_webview_window(MAIN_WINDOW) else {
                launcher_log::append_line("Окно: не нашёл главное окно, показать не могу");
                return;
            };
            let ok = window_front::bring(&w);
            window_rest::look(&handle);
            if !ok {
                launcher_log::append_line("Окно: система не дала показать лаунчер");
            }
        });
        if let Err(e) = shown {
            launcher_log::append_line(&format!("Окно: не получилось показать лаунчер — {e}"));
        }
    }

    fn exit(app: &AppHandle) {
        farewell::hurry();
        log_window::close_all(app);
        app.exit(0);
    }

    pub fn quit(app: &AppHandle) {
        if !Self::games_running() {
            Self::exit(app);
            return;
        }
        QUIT_WHEN_IDLE.store(true, Ordering::SeqCst);
        discord::refresh();
        if let Some(w) = app.get_webview_window(MAIN_WINDOW) {
            let _ = w.hide();
            window_rest::look(app);
        }
        tray::set_visible(app, false);
    }

    pub fn never_lost(app: &AppHandle) {
        if !Self::quits_when_idle() {
            return;
        }
        let app = app.clone();
        std::thread::spawn(move || {
            std::thread::sleep(EXIT_PATIENCE);
            if Self::quits_when_idle() && install_control::games_running() == 0 {
                launcher_log::append_line("Окно: игра закрыта, а лаунчер всё ещё не вышел — возвращаю значок в трей");
                tray::set_visible(&app, true);
            }
        });
    }

    pub fn on_game_started() {
        RUNNING_GAMES.fetch_add(1, Ordering::SeqCst);
    }

    pub fn step_aside(app: &AppHandle, minimize: bool) -> bool {
        let running = RUNNING_GAMES.load(Ordering::SeqCst);
        let Some(w) = app.get_webview_window(MAIN_WINDOW) else {
            return false;
        };
        if !w.is_visible().unwrap_or(false) {
            launcher_log::append_line(&format!("Окно: игр запущено {running}, лаунчер и так спрятан"));
            return false;
        }
        if w.is_minimized().unwrap_or(false) {
            launcher_log::append_line("Окно: лаунчер уже свёрнут, не трогаю");
            return false;
        }
        let gone = if minimize { w.minimize() } else { w.hide() }.is_ok();
        if gone {
            window_rest::look(app);
            HIDDEN_FOR_GAME.store(true, Ordering::SeqCst);
            launcher_log::append_line(&format!(
                "Окно: прячу лаунчер, пока идёт игра (запущено: {running}); покажу, когда закроются все"
            ));
            if !Self::games_running() && HIDDEN_FOR_GAME.swap(false, Ordering::SeqCst) {
                Self::reveal(app);
                return false;
            }
        }
        gone
    }

    fn needed(app: &AppHandle) -> Option<&'static str> {
        if super::friends::Friends::in_call() {
            Some("идёт звонок")
        } else if super::world_call::is_hosting() || super::world_call::is_visiting() {
            Some("открыта игра с другом")
        } else if jobs::unfinished() || jobs::guarded() {
            Some("не всё докачано")
        } else if install_control::needs_launcher() {
            Some("этой игре лаунчер ещё нужен")
        } else if log_window::any_open(app) {
            Some("открыты логи")
        } else {
            None
        }
    }

    pub fn leave_game_alone(app: &AppHandle, pid: u32) {
        let mut away = false;
        let mut told = None;
        while install_control::is_running(pid) {
            if away && !Self::out_of_sight(app) {
                launcher_log::append_line("Окно: лаунчер снова открыли, сам закрываться не буду");
                return;
            }
            let needed = Self::needed(app);
            if needed.is_some() && needed != told {
                launcher_log::append_line(&format!("Окно: пока не закрываюсь, {}", needed.unwrap_or_default()));
            }
            told = needed;
            if away && needed.is_none() {
                match install_control::leave_games() {
                    Ok(()) => {
                        launcher_log::append_line("Окно: игра открыта, лаунчер закрывается, как просили в настройках");
                        Self::exit(app);
                    }
                    Err(e) => launcher_log::append_line(&format!("Окно: остаюсь у часов, {e}")),
                }
                return;
            }
            if !away && !console_bus::downloading() {
                Self::step_aside(app, false);
                away = Self::out_of_sight(app);
            }
            std::thread::sleep(LINGER);
        }
    }

    pub fn hidden_for_game() -> bool {
        HIDDEN_FOR_GAME.load(Ordering::SeqCst)
    }

    pub fn quits_when_idle() -> bool {
        QUIT_WHEN_IDLE.load(Ordering::SeqCst)
    }

    fn out_of_sight(app: &AppHandle) -> bool {
        app.get_webview_window(MAIN_WINDOW)
            .is_some_and(|w| !w.is_visible().unwrap_or(true) || w.is_minimized().unwrap_or(false))
    }

    fn one_game_less() -> usize {
        RUNNING_GAMES
            .try_update(Ordering::SeqCst, Ordering::SeqCst, |n| Some(n.saturating_sub(1)))
            .map(|prev| prev.saturating_sub(1))
            .unwrap_or(0)
    }

    pub fn on_quiet_game_finished() {
        Self::one_game_less();
    }

    pub fn on_game_finished(app: &AppHandle, quit: bool, crashed: bool, trouble: bool) {
        let left = Self::one_game_less();
        if trouble {
            TROUBLE_WAITS.store(true, Ordering::SeqCst);
        }
        let over = GameOver {
            left,
            crashed,
            trouble: TROUBLE_WAITS.load(Ordering::SeqCst),
            quit: quit || QUIT_WHEN_IDLE.load(Ordering::SeqCst),
            hidden_for_game: HIDDEN_FOR_GAME.load(Ordering::SeqCst),
            out_of_sight: Self::out_of_sight(app),
        };
        let next = over.next();
        launcher_log::append_line(&format!("Окно: игра закрыта, ещё идут {left}, вылет: {crashed}, есть поломка: {} — {next:?}", over.trouble));
        if left == 0 {
            TROUBLE_WAITS.store(false, Ordering::SeqCst);
        }
        match next {
            After::Stay => {}
            After::Reveal => Self::reveal(app),
            After::Exit if super::friends::Friends::in_call() => Self::reveal(app),
            After::Exit if jobs::unfinished() => {
                launcher_log::append_line("Окно: игра закрыта, но загрузка ещё идёт — выйду, когда докачаю");
                Self::finish_downloads_then_quit(app);
            }
            After::Exit => {
                Self::exit(app);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CALM: GameOver = GameOver { left: 0, crashed: false, trouble: false, quit: false, hidden_for_game: false, out_of_sight: false };

    #[test]
    fn trouble_brings_a_hidden_launcher_back() {
        assert_eq!(GameOver { trouble: true, out_of_sight: true, ..CALM }.next(), After::Reveal);
        assert_eq!(GameOver { trouble: true, quit: true, ..CALM }.next(), After::Reveal);
        assert_eq!(GameOver { crashed: true, quit: true, ..CALM }.next(), After::Reveal);
    }

    #[test]
    fn visible_launcher_does_not_steal_focus() {
        assert_eq!(GameOver { trouble: true, crashed: true, ..CALM }.next(), After::Stay);
    }

    #[test]
    fn ordinary_exit_keeps_old_habits() {
        assert_eq!(GameOver { out_of_sight: true, ..CALM }.next(), After::Stay);
        assert_eq!(GameOver { hidden_for_game: true, ..CALM }.next(), After::Reveal);
        assert_eq!(GameOver { quit: true, ..CALM }.next(), After::Exit);
        assert_eq!(GameOver { left: 1, trouble: true, quit: true, out_of_sight: true, ..CALM }.next(), After::Stay);
    }
}
