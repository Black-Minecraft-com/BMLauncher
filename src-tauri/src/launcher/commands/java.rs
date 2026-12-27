use tauri::AppHandle;

use crate::launcher::instance_prefs::InstancePrefsStore;
use crate::launcher::java_locator;
use crate::launcher::java_runtime;
use crate::launcher::launcher_log;

#[tauri::command]
pub async fn java_list_system_installations(
    refresh: bool,
) -> Result<java_locator::JavaSystemInstallationsSnapshot, String> {
    tokio::task::spawn_blocking(move || java_locator::find_all_java_installations_cached(refresh))
        .await.map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn java_check_default(path: String) -> Result<u32, String> {
    tokio::task::spawn_blocking(move || {
        let exe = std::path::PathBuf::from(path.trim());
        if !crate::launcher::java_resolve::is_java_executable(&exe) {
            return Err("settings.java.invalidFile".into());
        }
        crate::launcher::java_resolve::check_java(&exe).map_err(|e| format!("javaCheck.{}", e.code()))
    }).await.map_err(|_| "javaCheck.broken".to_string())?
}

#[tauri::command]
pub fn java_list_bundled_runtimes() -> Result<Vec<java_runtime::BundledJavaRow>, String> {
    java_runtime::list_bundled_runtimes()
}

#[tauri::command]
pub fn java_open_bundled_runtime_folder(meta_key: String) -> Result<(), String> {
    java_runtime::open_bundled_runtime_folder(&meta_key)
}

#[tauri::command]
pub fn java_remove_bundled_runtime(meta_key: String) -> Result<(), String> {
    java_runtime::remove_bundled_runtime(&meta_key)
}

#[tauri::command]
pub async fn java_install_runtime(app: AppHandle, meta_key: String) -> Result<(), String> {
    java_runtime::install_runtime(&app, meta_key).await
}

#[tauri::command]
pub fn java_list_vendors() -> Vec<java_runtime::JavaVendorRow> {
    java_runtime::java_vendors()
}

#[tauri::command]
pub async fn java_install_vendor(app: AppHandle, vendor: String, major: u32) -> Result<(), String> {
    java_runtime::install_vendor_runtime(&app, vendor, major).await
}

#[tauri::command]
pub fn launcher_java_reset(row_id: String) -> Result<(), String> {
    let rid = row_id.trim();
    InstancePrefsStore::update(rid, |p| {
        p.java_path = None;
        p.java_auto = true;
    })?;
    launcher_log::append_line(&format!("Java: для «{rid}» игрок выбрал «пусть Пиксель сам» — выбранную Java убрал"));
    Ok(())
}
