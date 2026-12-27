use tauri::AppHandle;

use crate::launcher::instance_media;
use crate::launcher::instance_prefs::{InstanceOverrides, InstancePrefs, InstancePrefsStore, UpdateChannel};
use crate::launcher::instances;
use crate::launcher::launcher_log;

#[tauri::command]
pub fn instance_prefs_get(row_id: String) -> InstancePrefs {
    InstancePrefsStore::get(row_id.trim())
}

#[tauri::command]
pub fn instance_prefs_set_update_channel(row_id: String, channel: UpdateChannel) -> Result<InstancePrefs, String> {
    InstancePrefsStore::update(row_id.trim(), |p| p.update_channel = (channel != UpdateChannel::Release).then_some(channel))
}

#[tauri::command]
pub fn instance_lock_set(row_id: String, locked: bool) -> Result<InstancePrefs, String> {
    crate::launcher::instance_lock::set(&row_id, locked)
}

#[tauri::command]
pub fn instance_prefs_set_discord(row_id: String, hidden: bool) -> Result<InstancePrefs, String> {
    InstancePrefsStore::update(row_id.trim(), |p| p.discord_hidden = hidden)
}

#[tauri::command]
pub fn instance_prefs_set_overrides(row_id: String, overrides: InstanceOverrides) -> Result<InstancePrefs, String> {
    let rid = row_id.trim();
    let mut o = overrides;
    if let Some(env) = o.env.as_mut() {
        env.retain(|e| !e.name.trim().is_empty());
        for e in env.iter_mut() {
            e.name = e.name.trim().to_string();
            if e.name.contains('=') || e.name.contains('\0') || e.value.contains('\0') {
                return Err(format!("Переменная «{}»: в имени нельзя «=»", e.name));
            }
        }
    }
    if let Some(a) = o.account.as_deref() {
        if !(a.starts_with("ms:") || a.starts_with("nick:")) {
            o.account = None;
        }
    }
    let before = InstancePrefsStore::get(rid).overrides;
    let saved = InstancePrefsStore::update(rid, |p| p.overrides = o.clone())?;
    if before != o {
        launcher_log::append_line(&format!(
            "Сборка {rid}: изменены свои настройки — {}",
            serde_json::to_string(&o).unwrap_or_default()
        ));
    }
    Ok(saved)
}

#[tauri::command]
pub fn instance_prefs_set_java(row_id: String, path: Option<String>, automatic: Option<bool>) -> Result<InstancePrefs, String> {
    let rid = row_id.trim();
    let path = path.map(|p| p.trim().to_string()).filter(|p| !p.is_empty());
    if let Some(p) = path.as_deref() {
        let major = crate::launcher::java_resolve::check_java(&std::path::PathBuf::from(p)).map_err(|e| format!("Эта Java не годится: {}", e.code()))?;
        launcher_log::append_line(&format!("Java: для «{rid}» игрок выбрал Java {major} ({p})"));
    } else if automatic.unwrap_or(false) {
        launcher_log::append_line(&format!("Java: для «{rid}» — снова пусть Пиксель подбирает сам"));
    } else {
        launcher_log::append_line(&format!("Java: для «{rid}» берём общую настройку"));
    }
    InstancePrefsStore::update(rid, |p| {
        p.java_auto = path.is_none() && automatic.unwrap_or(false);
        p.java_path = path;
    })
}

fn decode_icon_png(png_base64: Option<String>) -> Result<Option<Vec<u8>>, String> {
    use base64::Engine as _;
    match png_base64.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        Some(b64) => {
            let raw = base64::engine::general_purpose::STANDARD
                .decode(b64)
                .map_err(|_| "Картинка повреждена".to_string())?;
            if raw.len() > 2 * 1024 * 1024 || !raw.starts_with(&[0x89, b'P', b'N', b'G']) {
                return Err("Нужна PNG-картинка до 2 МБ".into());
            }
            Ok(Some(raw))
        }
        None => Ok(None),
    }
}

#[tauri::command]
pub fn instances_category_icon_set(category_id: String, png_base64: Option<String>) -> Result<(), String> {
    instances::category_icon_set(category_id, decode_icon_png(png_base64)?)
}

#[tauri::command]
pub fn instance_icon_set(row_id: String, png_base64: Option<String>) -> Result<InstancePrefs, String> {
    let rid = row_id.trim().to_string();
    crate::launcher::instance_lock::guard_identity(&rid)?;
    let bytes = decode_icon_png(png_base64)?;
    let stamp = bytes.is_some().then(|| chrono::Utc::now().timestamp_millis());
    instance_media::set_custom_icon(&rid, bytes)?;
    InstancePrefsStore::update(&rid, |p| p.custom_icon = stamp)
}

#[tauri::command]
pub async fn instance_pick_file(app: AppHandle, title: String) -> Result<Option<String>, String> {
    Ok(crate::launcher::folder_pick::pick_file(&app, &title).await?.map(|p| p.display().to_string()))
}
