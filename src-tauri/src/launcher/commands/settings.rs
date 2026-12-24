use tauri::AppHandle;

use crate::launcher::gpu_preference::GpuPreference;
use crate::launcher::home::{self, HomePersist};
use crate::launcher::pulse;
use crate::launcher::shell_open;
use crate::launcher::tray;

#[tauri::command]
pub fn discord_presence_sync() -> Result<(), String> {
    crate::launcher::discord::sync_launcher_presence()
}

#[tauri::command]
pub fn discord_presence_texts(texts: crate::launcher::discord::PresenceTexts) {
    crate::launcher::discord::set_texts(texts);
}

#[tauri::command]
pub fn open_link(url: String) -> Result<(), String> {
    shell_open::open_url(&url)
}

#[tauri::command]
pub fn home_load() -> Result<HomePersist, String> {
    home::load_home()
}

#[tauri::command]
pub fn home_save(state: HomePersist) -> Result<(), String> {
    home::save_home_keeping_storage(&state)?;
    if !state.nicks.is_empty() {
        pulse::step(pulse::Step::Account);
    }
    GpuPreference::on_settings_saved(state.gpu_high_performance);
    Ok(())
}

#[tauri::command]
pub fn streamer_mode_set(on: bool) -> Result<(), String> {
    home::set_streamer_mode(on)
}

#[tauri::command]
pub fn tray_sync(app: AppHandle, spec: tray::TrayMenuSpec) -> Result<(), String> {
    tray::sync(&app, spec)
}

#[tauri::command]
pub fn parent_gate_get() -> bool {
    crate::launcher::kid_guard::gate_on()
}

#[tauri::command]
pub fn parent_gate_set(on: bool) -> Result<(), String> {
    crate::launcher::kid_guard::set_gate(on)
}

#[tauri::command]
pub fn kid_reveal_if_idle(app: AppHandle) {
    crate::launcher::kid_guard::reveal_if_idle(&app);
}
