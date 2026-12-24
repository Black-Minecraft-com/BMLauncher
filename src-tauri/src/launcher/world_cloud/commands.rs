use serde::{Deserialize, Serialize};
use tauri::AppHandle;

use super::config::{self, Kind, Marks, RowPlan, Rules, Storage};
use super::engine::{self, CopyDto, Progress, Report, Why};
use super::remote::{sftp_key_ok, Fault, Remote};
use super::secrets::{self, Secret};
use super::{archive, oauth, schedule};
use crate::launcher::msa::AuthPageText;
use crate::launcher::{folder_pick, instances, launcher_log};

const KEY_MAX: u64 = 64 * 1024;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StorageDto {
    #[serde(flatten)]
    storage: Storage,
    unencrypted: bool,
    with_key: bool,
    has_access: bool,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OverviewDto {
    storages: Vec<StorageDto>,
    rules: Rules,
    clouds: Vec<Kind>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StorageDraft {
    #[serde(default)]
    id: Option<String>,
    name: String,
    kind: Kind,
    #[serde(default)]
    host: String,
    #[serde(default)]
    port: u16,
    #[serde(default)]
    user: String,
    #[serde(default)]
    path: String,
    #[serde(default)]
    implicit_tls: bool,
    #[serde(default)]
    password: String,
    #[serde(default)]
    key_path: String,
    #[serde(default)]
    passphrase: String,
    #[serde(default)]
    trust: Option<String>,
}

#[derive(Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SavedDto {
    id: Option<String>,
    fingerprint: Option<String>,
    changed: bool,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RowDto {
    plan: RowPlan,
    shared_rules: Rules,
    worlds: Vec<String>,
    storages: Vec<StorageDto>,
    last_ok: Option<i64>,
    last_error: Option<String>,
    pending: bool,
    next_at: Option<i64>,
    progress: Option<Progress>,
}

fn dto(storage: Storage) -> StorageDto {
    let secret = secrets::get(&storage.id).ok();
    StorageDto {
        unencrypted: storage.unencrypted(),
        with_key: secret.as_ref().is_some_and(|s| !s.key.is_empty()),
        has_access: storage.kind == Kind::Folder || secret.is_some(),
        storage,
    }
}

fn short(raw: &str, max: usize) -> String {
    raw.trim().chars().filter(|c| !c.is_control()).take(max).collect()
}

#[tauri::command]
pub fn world_cloud_overview() -> Result<OverviewDto, String> {
    let book = config::book()?;
    Ok(OverviewDto {
        storages: book.storages.into_iter().map(dto).collect(),
        rules: book.rules,
        clouds: [Kind::Google, Kind::Dropbox, Kind::Yandex].into_iter().filter(|k| oauth::provider(*k).is_some()).collect(),
    })
}

#[tauri::command]
pub fn world_cloud_rules_save(rules: Rules) -> Result<(), String> {
    config::change(|b| {
        b.rules = rules.cleaned();
        Ok(())
    })
}

fn read_key(path: &str) -> Result<String, String> {
    let bad = || "Не получилось открыть ключ SSH — проверь файл и пароль от ключа".to_string();
    let meta = std::fs::metadata(path).map_err(|_| bad())?;
    if !meta.is_file() || meta.len() > KEY_MAX {
        return Err(bad());
    }
    std::fs::read_to_string(path).map_err(|_| bad())
}

impl StorageDraft {
    fn secret(&self, old: Option<(&Storage, &Secret)>) -> Result<Secret, String> {
        if !self.key_path.trim().is_empty() {
            let secret = Secret { key: read_key(self.key_path.trim())?, passphrase: self.passphrase.clone(), ..Default::default() };
            sftp_key_ok(&secret)?;
            return Ok(secret);
        }
        if !self.password.is_empty() {
            return Ok(Secret { password: self.password.clone(), ..Default::default() });
        }
        match old {
            Some((was, secret)) if was.host.trim() == self.host.trim() && was.kind == self.kind => Ok(secret.clone()),
            Some(_) => Err("Адрес изменился — введи пароль или ключ ещё раз".into()),
            None => Ok(Secret::default()),
        }
    }
}

#[tauri::command]
pub async fn world_storage_save(draft: StorageDraft) -> Result<SavedDto, String> {
    if draft.kind.is_cloud() {
        return Err("Это хранилище подключается через вход в браузере".into());
    }
    let needs_host = draft.kind != Kind::Folder;
    if needs_host && draft.host.trim().is_empty() {
        return Err("Укажи адрес сервера".into());
    }
    let old = match &draft.id {
        Some(id) => Some(config::book()?.storage(id)?),
        None => None,
    };
    let old_secret = old.as_ref().and_then(|s| secrets::get(&s.id).ok()).unwrap_or_default();
    let secret = draft.secret(old.as_ref().map(|s| (s, &old_secret)))?;
    let same_host = old.as_ref().filter(|o| o.host.trim() == draft.host.trim() && o.port == draft.port && o.kind == draft.kind);
    let storage = Storage {
        id: old.as_ref().map_or_else(config::new_id, |o| o.id.clone()),
        name: Some(short(&draft.name, 60)).filter(|n| !n.is_empty()).unwrap_or_else(|| short(&draft.host, 60)),
        kind: draft.kind,
        enabled: old.as_ref().is_none_or(|o| o.enabled),
        host: short(&draft.host, 500),
        port: draft.port,
        user: short(&draft.user, 200),
        path: short(&draft.path, 500),
        implicit_tls: draft.implicit_tls,
        pin: draft.trust.clone().or_else(|| same_host.and_then(|o| o.pin.clone())),
    };
    let tried = match Remote::open(&storage, &secret).await {
        Ok(mut remote) => engine::probe(&mut remote).await,
        Err(e) => Err(e),
    };
    match tried {
        Err(Fault::Untrusted { fingerprint, changed }) => return Ok(SavedDto { id: None, fingerprint: Some(fingerprint), changed }),
        Err(e) => return Err(e.into()),
        Ok(()) => {}
    }
    if storage.kind != Kind::Folder {
        secrets::put(&storage.id, &secret)?;
    }
    let id = storage.id.clone();
    launcher_log::append_line(&format!("Копии миров: хранилище «{}» ({:?}) подключено", storage.name, storage.kind));
    config::change(|b| {
        match b.storages.iter_mut().find(|s| s.id == storage.id) {
            Some(s) => *s = storage,
            None => b.storages.push(storage),
        }
        Ok(())
    })?;
    Ok(SavedDto { id: Some(id), ..Default::default() })
}

#[tauri::command]
pub async fn world_storage_connect(kind: Kind, name: String, id: Option<String>, page: AuthPageText) -> Result<String, String> {
    let old = match &id {
        Some(id) => Some(config::book()?.storage(id)?),
        None => None,
    };
    if old.as_ref().is_some_and(|o| o.kind != kind) || !kind.is_cloud() {
        return Err("Такого хранилища больше нет".into());
    }
    let secret = oauth::login(kind, page).await?;
    let storage = old.unwrap_or_else(|| Storage {
        id: config::new_id(),
        name: short(&name, 60),
        kind,
        enabled: true,
        host: String::new(),
        port: 0,
        user: String::new(),
        path: String::new(),
        implicit_tls: false,
        pin: None,
    });
    let mut remote = Remote::open(&storage, &secret).await?;
    engine::probe(&mut remote).await?;
    secrets::put(&storage.id, &secret)?;
    launcher_log::append_line(&format!("Копии миров: хранилище «{}» ({kind:?}) подключено", storage.name));
    let id = storage.id.clone();
    config::change(|b| {
        if !b.storages.iter().any(|s| s.id == storage.id) {
            b.storages.push(storage);
        }
        Ok(())
    })?;
    Ok(id)
}

#[tauri::command]
pub fn world_storage_connect_code(code: String) -> Result<(), String> {
    oauth::type_code(&code)
}

#[tauri::command]
pub fn world_storage_connect_cancel() {
    oauth::cancel();
}

#[tauri::command]
pub async fn world_storage_check(id: String) -> Result<(), String> {
    let storage = config::book()?.storage(&id)?;
    let mut remote = engine::connect(&storage).await?;
    Ok(engine::probe(&mut remote).await?)
}

#[tauri::command]
pub fn world_storage_update(id: String, name: Option<String>, enabled: Option<bool>) -> Result<(), String> {
    config::change(|b| {
        let s = b.storages.iter_mut().find(|s| s.id == id).ok_or("Такого хранилища больше нет")?;
        if let Some(n) = name.map(|n| short(&n, 60)).filter(|n| !n.is_empty()) {
            s.name = n;
        }
        s.enabled = enabled.unwrap_or(s.enabled);
        Ok(())
    })
}

#[tauri::command]
pub async fn world_storage_remove(id: String) -> Result<(), String> {
    let storage = config::book()?.storage(&id)?;
    if storage.kind.is_cloud() {
        if let Ok(secret) = secrets::get(&id) {
            oauth::revoke(storage.kind, &secret).await;
        }
    }
    secrets::remove(&id)?;
    launcher_log::append_line(&format!("Копии миров: хранилище «{}» отключено", storage.name));
    config::change(|b| {
        b.storages.retain(|s| s.id != id);
        for plan in b.rows.values_mut() {
            plan.storages.retain(|s| *s != id);
        }
        Ok(())
    })
}

#[tauri::command]
pub async fn world_cloud_pick_folder(app: AppHandle, title: String) -> Result<Option<String>, String> {
    Ok(folder_pick::pick_folder(&app, &title).await?.map(|p| p.display().to_string()))
}

#[tauri::command]
pub fn world_cloud_row(row_id: String) -> Result<RowDto, String> {
    let row = row_id.trim();
    let book = config::book()?;
    let Marks { last_ok, last_error, pending, .. } = config::marks(row);
    let plan = book.plan(row);
    let next_at = plan
        .enabled
        .then(|| schedule::next_at(&book.rules_for(row), &config::marks(row), chrono::Utc::now().timestamp()))
        .flatten();
    Ok(RowDto {
        next_at,
        plan,
        shared_rules: book.rules.clone(),
        worlds: instances::existing_game_dir(row).map(|d| archive::world_names(&d)).unwrap_or_default(),
        storages: book.storages.into_iter().map(dto).collect(),
        last_ok,
        last_error,
        pending,
        progress: engine::progress(),
    })
}

#[tauri::command]
pub fn world_cloud_row_save(row_id: String, mut plan: RowPlan) -> Result<(), String> {
    let row = row_id.trim().to_string();
    instances::existing_game_dir(&row).ok_or("Сборка не найдена")?;
    plan.rules = plan.rules.map(Rules::cleaned);
    config::change(|b| {
        b.rows.insert(row, plan);
        Ok(())
    })
}

#[tauri::command]
pub async fn world_cloud_run(app: AppHandle, row_id: String, worlds: Option<Vec<String>>) -> Result<Report, String> {
    engine::run_row(&app, row_id.trim(), Why::Manual, worlds).await
}

#[tauri::command]
pub fn world_cloud_cancel() {
    engine::cancel();
}

#[tauri::command]
pub async fn world_cloud_copies(row_id: String, storage_id: String) -> Result<Vec<CopyDto>, String> {
    engine::copies(row_id.trim(), &storage_id).await
}

#[tauri::command]
pub async fn world_cloud_restore(app: AppHandle, row_id: String, storage_id: String, name: String, new_name: Option<String>) -> Result<String, String> {
    crate::launcher::instance_lock::guard(&row_id)?;
    engine::restore(&app, row_id.trim(), &storage_id, &name, new_name).await
}

#[tauri::command]
pub async fn world_cloud_copy_delete(storage_id: String, name: String) -> Result<(), String> {
    engine::delete_copy(&storage_id, &name).await
}
