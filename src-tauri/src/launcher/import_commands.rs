use tauri::AppHandle;

use crate::launcher::folder_pick;
use crate::launcher::instance_transfer::{self, TransferChoice, TransferPreview, TransferResult};
use crate::launcher::instances;
use crate::launcher::jobs::{self, Kind, Spec};
use crate::launcher::launcher_import::{self, ImportReport, ImportScan};
use crate::launcher::transfer_prefs::{TransferPrefs, KEEP_LANG};

async fn blocking<T: Send + 'static>(job: impl FnOnce() -> Result<T, String> + Send + 'static) -> Result<T, String> {
    tokio::task::spawn_blocking(job).await.map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn import_scan() -> Result<ImportScan, String> {
    blocking(|| Ok(launcher_import::scan_installed())).await
}

#[tauri::command]
pub async fn import_scan_folder(app: AppHandle, title: String) -> Result<Option<ImportScan>, String> {
    let Some(dir) = folder_pick::pick_folder(&app, &title).await? else { return Ok(None) };
    blocking(move || launcher_import::scan_folder(&dir).map(Some)).await
}

#[tauri::command]
pub async fn import_run(app: AppHandle, ids: Vec<String>, places: Option<std::collections::HashMap<String, String>>) -> Result<ImportReport, String> {
    jobs::run(&app, Spec::new(Kind::Import, ""), launcher_import::run(&app, ids, places.unwrap_or_default())).await
}

#[tauri::command]
pub fn import_cancel() {
    launcher_import::cancel();
}

#[tauri::command]
pub async fn import_offer() -> Result<u32, String> {
    blocking(|| {
        if TransferPrefs::load().import_offer_seen || instances::library_snapshot()?.rows.len() > 1 {
            return Ok(0);
        }
        Ok(launcher_import::scan_installed().instances.iter().filter(|f| !f.imported).count() as u32)
    })
    .await
}

#[tauri::command]
pub fn import_offer_dismiss() -> Result<(), String> {
    TransferPrefs::update(|p| p.import_offer_seen = true).map(|_| ())
}

#[tauri::command]
pub fn transfer_prefs() -> TransferPrefs {
    TransferPrefs::load()
}

#[tauri::command]
pub fn transfer_set_copy_controls(enabled: bool) -> Result<TransferPrefs, String> {
    TransferPrefs::update(|p| p.copy_controls_to_new = enabled)
}

#[tauri::command]
pub fn transfer_set_new_look(lang: Option<String>, gui_scale: Option<u8>, skip_welcome: bool) -> Result<TransferPrefs, String> {
    let lang = lang.map(|l| l.trim().to_ascii_lowercase()).filter(|l| l == KEEP_LANG || crate::launcher::game_options::valid_lang(l));
    let gui_scale = gui_scale.filter(|s| *s <= 6);
    crate::launcher::launcher_log::append_line(&format!(
        "Новые сборки: язык игры {}, размер интерфейса {}, экран приветствия {}",
        match lang.as_deref() {
            None => "как в лаунчере",
            Some(KEEP_LANG) => "не трогаю",
            Some(code) => code,
        },
        gui_scale.map(|s| if s == 0 { "авто".to_string() } else { s.to_string() }).unwrap_or_else(|| "не трогаю".into()),
        if skip_welcome { "пропускаю" } else { "показываю" }
    ));
    TransferPrefs::update(|p| {
        p.new_game_lang = lang;
        p.new_gui_scale = gui_scale;
        p.skip_welcome = skip_welcome;
    })
}

#[tauri::command]
pub fn transfer_set_launcher_lang(langs: Vec<String>) -> Result<(), String> {
    let langs: Vec<String> = langs.into_iter().filter(|l| (2..=20).contains(&l.len()) && l.is_ascii()).take(10).collect();
    if TransferPrefs::load().launcher_langs == langs {
        return Ok(());
    }
    TransferPrefs::update(|p| p.launcher_langs = langs).map(|_| ())
}

#[tauri::command]
pub async fn transfer_preview(from_row: String, to_row: String) -> Result<TransferPreview, String> {
    blocking(move || instance_transfer::preview(from_row.trim(), to_row.trim())).await
}

#[tauri::command]
pub async fn transfer_run(app: AppHandle, from_row: String, to_row: String, choice: TransferChoice) -> Result<TransferResult, String> {
    crate::launcher::install_control::row_idle(to_row.trim(), "Перенос в сборку")?;
    crate::launcher::instance_lock::guard(&to_row)?;
    let _row = jobs::hold(jobs::row_key(to_row.trim())).await?;
    blocking(move || instance_transfer::run(&app, from_row.trim(), to_row.trim(), choice)).await
}

#[tauri::command]
pub fn transfer_cancel() {
    instance_transfer::cancel();
}
