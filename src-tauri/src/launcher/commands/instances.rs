use crate::launcher::install_control;
use crate::launcher::instance_media;
use crate::launcher::instance_prefs::{InstancePrefsStore, VersionTrack};
use crate::launcher::instances;
use crate::launcher::jobs;
use crate::launcher::version_track::{TrackApplied, VersionTracker};

#[tauri::command]
pub async fn instances_duplicate(row_id: String, label: String, nick: Option<String>) -> Result<instances::InstanceListRow, String> {
    let rid = row_id.trim().to_string();
    install_control::row_idle(&rid, "Копирование сборки")?;
    let _row = jobs::hold(jobs::row_key(&rid)).await?;
    let source = rid.clone();
    let row = tokio::task::spawn_blocking(move || instances::duplicate_row(&source, label, nick))
        .await
        .map_err(|e| e.to_string())??;
    let mut prefs = InstancePrefsStore::get(&rid);
    let icon = prefs
        .custom_icon
        .and_then(|_| instance_media::custom_icon_path(&rid).ok())
        .and_then(|p| std::fs::read(p).ok());
    prefs.custom_icon = None;
    prefs.custom_name = None;
    prefs.locked = false;
    InstancePrefsStore::update(&row.row_id, |p| *p = prefs)?;
    if let Some(bytes) = icon {
        instance_media::set_custom_icon(&row.row_id, Some(bytes))?;
        let stamp = chrono::Utc::now().timestamp_millis();
        InstancePrefsStore::update(&row.row_id, |p| p.custom_icon = Some(stamp))?;
    }
    Ok(row)
}

#[tauri::command]
pub fn instances_track_set(row_id: String, track: Option<VersionTrack>) -> Result<(), String> {
    VersionTracker::set_track(row_id.trim(), track)
}

#[tauri::command]
pub async fn instances_track_apply(row_id: String, version: String) -> Result<TrackApplied, String> {
    let _row = jobs::hold(jobs::row_key(row_id.trim())).await?;
    install_control::row_idle(row_id.trim(), "Обновление сборки")?;
    crate::launcher::instance_lock::guard(&row_id)?;
    VersionTracker::apply(row_id.trim(), &version).await
}

#[tauri::command]
pub fn instances_track_decline(row_id: String, version: String) -> Result<(), String> {
    VersionTracker::decline(row_id.trim(), &version)
}

#[tauri::command]
pub async fn instances_create_tracking(
    label: String,
    nick: Option<String>,
    track: VersionTrack,
) -> Result<instances::InstanceListRow, String> {
    let version = VersionTracker::latest_version(track).await?;
    let row = instances::create_tracking_copy(&version, &label, nick)?;
    InstancePrefsStore::update(&row.row_id, |p| p.track = Some(track))?;
    Ok(row)
}

#[tauri::command]
pub fn instances_list() -> Result<instances::InstanceLibrarySnapshot, String> {
    instances::library_snapshot()
}

#[tauri::command]
pub fn instances_category_create(label: String, emoji: Option<String>) -> Result<instances::InstanceCategoryDto, String> {
    instances::category_create(label, emoji)
}

#[tauri::command]
pub fn instances_category_update(category_id: String, label: String, emoji: Option<String>) -> Result<(), String> {
    instances::category_update(category_id, label, emoji)
}

#[tauri::command]
pub fn instances_category_delete(category_id: String) -> Result<(), String> {
    instances::category_delete(category_id)
}

#[tauri::command]
pub fn instances_category_add_row(category_id: String, row_id: String) -> Result<(), String> {
    instances::category_add_row(category_id, row_id)
}

#[tauri::command]
pub fn instances_category_remove_row(category_id: String, row_id: String) -> Result<(), String> {
    instances::category_remove_row(category_id, row_id)
}

#[tauri::command]
pub fn instances_browse_list(
    row_id: String,
    relative_path: Option<String>,
) -> Result<Vec<instances::InstanceBrowseEntry>, String> {
    instances::browse_list_dir(row_id, relative_path)
}

#[tauri::command]
pub fn instances_browse_upload(request: tauri::ipc::Request<'_>) -> Result<crate::launcher::browse_upload::UploadReply, String> {
    let header = |name: &str| -> Result<String, String> {
        let raw = request.headers().get(name).and_then(|v| v.to_str().ok()).ok_or_else(|| format!("Нет заголовка {name}"))?;
        crate::launcher::browse_upload::decode_header(raw)
    };
    let chunk = crate::launcher::browse_upload::UploadChunk {
        row_id: header("x-row")?,
        dir: header("x-dir")?,
        name: header("x-name")?,
        offset: header("x-offset")?.parse().map_err(|_| "Некорректное смещение".to_string())?,
        last: header("x-last")? == "1",
    };
    crate::launcher::instance_lock::guard(&chunk.row_id)?;
    match request.body() {
        tauri::ipc::InvokeBody::Raw(bytes) => crate::launcher::browse_upload::upload(&chunk, bytes),
        _ => Err("Ожидались байты файла".into()),
    }
}

#[tauri::command]
pub fn instances_browse_upload_abort(row_id: String, dir: String, name: String) -> Result<(), String> {
    crate::launcher::browse_upload::cancel(&row_id, &dir, &name)
}

#[tauri::command]
pub fn instances_browse_open(row_id: String, relative_path: String) -> Result<(), String> {
    instances::browse_open_entry(row_id, relative_path)
}

#[tauri::command]
pub fn instances_browse_reveal(
    row_id: String,
    relative_path: Option<String>,
) -> Result<(), String> {
    instances::browse_reveal_in_explorer(row_id, relative_path)
}

#[tauri::command]
pub fn instances_create_copy(
    source_version_id: String,
    label: String,
    nick: Option<String>,
) -> Result<instances::InstanceListRow, String> {
    instances::create_copy(source_version_id, label, nick)
}

fn delete_guarded(row_id: &str) -> Result<(), String> {
    install_control::row_idle(row_id.trim(), "Удаление сборки")?;
    jobs::row_free(row_id.trim())?;
    crate::launcher::instance_lock::guard(row_id)?;
    instances::delete_row(row_id.to_string())
}

#[tauri::command]
pub fn instances_delete(row_id: String) -> Result<(), String> {
    delete_guarded(&row_id)
}

#[tauri::command]
pub async fn instances_world_counts(row_ids: Vec<String>) -> Result<std::collections::HashMap<String, usize>, String> {
    tokio::task::spawn_blocking(move || instances::world_counts(&row_ids)).await.map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn instances_delete_many(app: tauri::AppHandle, row_ids: Vec<String>) -> Result<Vec<instances::NotDeleted>, String> {
    use tauri::Emitter;
    tokio::task::spawn_blocking(move || {
        instances::delete_each(row_ids, delete_guarded, |done| {
            let _ = app.emit("instances-deleted", done);
        })
    })
    .await
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn instances_favorite_add(row_id: String) -> Result<(), String> {
    instances::favorite_add(row_id)
}

#[tauri::command]
pub fn instances_favorite_remove(row_id: String) -> Result<(), String> {
    instances::favorite_remove(row_id)
}

#[tauri::command]
pub fn instances_rename(row_id: String, label: String) -> Result<(), String> {
    instances::rename_row(row_id, label)
}
