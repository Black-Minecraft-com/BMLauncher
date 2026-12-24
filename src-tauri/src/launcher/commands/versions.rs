use tauri::AppHandle;

use crate::launcher::home;
use crate::launcher::install_control;
use crate::launcher::jobs::{self, Kind, Spec, Task};
use crate::launcher::launcher_log;
use crate::launcher::official_vanilla;
use crate::launcher::paths;
use crate::launcher::pulse;
use crate::launcher::shell_open;
use crate::launcher::vanilla_install;
use crate::launcher::versions_manifest;

#[tauri::command]
pub async fn minecraft_fetch_versions(
    force_refresh: Option<bool>,
) -> Result<versions_manifest::VanillaCatalog, String> {
    versions_manifest::fetch_vanilla_catalog(force_refresh.unwrap_or(false)).await
}

#[tauri::command]
pub async fn minecraft_install_vanilla(app: AppHandle, version_id: String) -> Result<(), String> {
    let id = version_id.trim();
    let spec = Spec::new(Kind::Version, id).retry(Task::Version { version_id: id.into() });
    let result = jobs::run(&app, spec, async {
        let _version = jobs::hold(jobs::version_key(id)).await?;
        install_control::version_idle(id, "Установка")?;
        let home = home::load_home()?;
        vanilla_install::ensure_vanilla_client(&app, id, &home).await?;
        paths::own_costume_version(id, home.minecraft_directory.as_deref())?;
        if let Some(job) = jobs::current() {
            job.belongs_to(id, id);
        }
        Ok(())
    })
    .await;
    pulse::built(&result);
    result
}

#[tauri::command]
pub fn launcher_open_version_folder(version_id: String) -> Result<(), String> {
    if version_id.is_empty() {
        return Err("Не выбрана версия".into());
    }
    let home = home::load_home()?;
    if !paths::is_version_installed(&version_id, home.minecraft_directory.as_deref())? {
        return Err("Версия не установлена".into());
    }
    let dir = paths::version_home_path(&version_id, home.minecraft_directory.as_deref())?;
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    shell_open::reveal_path(dir.as_path())
}

#[tauri::command]
pub fn launcher_version_installed(version_id: String) -> Result<bool, String> {
    if version_id.is_empty() {
        return Ok(false);
    }
    let home = home::load_home()?;
    paths::is_version_installed(&version_id, home.minecraft_directory.as_deref())
}

#[tauri::command]
pub fn launcher_installed_version_ids() -> Result<Vec<String>, String> {
    let home = home::load_home()?;
    paths::list_installed_version_ids(home.minecraft_directory.as_deref())
}

#[tauri::command]
pub async fn minecraft_apply_official_version_update(
    app: AppHandle,
    base_version_id: String,
) -> Result<(), String> {
    let home = home::load_home()?;
    let id = base_version_id.trim();
    if id.is_empty() {
        return Err("Пустой id версии".into());
    }
    let spec = Spec::new(Kind::Version, id).retry(Task::MojangUpdate { version_id: id.into() });
    let out = jobs::run(&app, spec, async {
        let _version = jobs::hold(jobs::version_key(id)).await?;
        install_control::version_idle(id, "Обновление от Mojang")?;
        crate::launcher::instance_lock::guard(id)?;
        official_vanilla::clear_declined_for_base(id);
        launcher_log::append_line(&format!("Обновление {id} от Mojang: игрок выбрал «Скачать свежую», качаю"));
        vanilla_install::redownload_plain_vanilla_from_mojang(&app, &home, id).await
    })
    .await;
    match &out {
        Ok(()) => launcher_log::append_line(&format!("Обновление {id} от Mojang: скачано")),
        Err(e) => launcher_log::append_line(&format!("Обновление {id} от Mojang: не скачалось — {e}")),
    }
    out
}

#[tauri::command]
pub async fn minecraft_decline_official_version_update(
    base_version_id: String,
    remote_sha1: String,
) -> Result<(), String> {
    let id = base_version_id.trim();
    if id.is_empty() {
        return Err("Некорректные параметры".into());
    }
    official_vanilla::record_declined(id);
    launcher_log::append_line(&format!(
        "Обновление {id} от Mojang ({}): игрок выбрал «как есть» — до закрытия лаунчера не спрашиваю",
        remote_sha1.trim()
    ));
    Ok(())
}
