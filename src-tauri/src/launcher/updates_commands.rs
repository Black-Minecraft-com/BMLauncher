use tauri::AppHandle;

use crate::launcher::jobs::{self, Kind, Spec, Task};
use crate::launcher::{content_updates, install_control, instance_lock, loader_catalog, loader_upgrade, loader_version, whats_new};

fn file_title(path: &str) -> String {
    let name = path.trim().rsplit(['/', '\\']).next().unwrap_or_default();
    let name = name.trim_end_matches(".disabled");
    name.rsplit_once('.').map_or(name, |(stem, _)| stem).to_string()
}

#[tauri::command]
pub async fn content_updates_check(row_id: String) -> Result<content_updates::UpdatesReport, String> {
    content_updates::check(row_id.trim()).await
}

#[tauri::command]
pub async fn content_update_changelog(row_id: String, path: String) -> Result<content_updates::Changelog, String> {
    content_updates::changelog(row_id.trim(), path.trim()).await
}

#[tauri::command]
pub async fn content_update_requirement(row_id: String, path: String) -> Result<Option<loader_version::LoaderNeed>, String> {
    content_updates::requirement(row_id.trim(), path.trim()).await
}

#[tauri::command]
pub async fn content_version_list(row_id: String, path: String) -> Result<content_updates::VersionList, String> {
    content_updates::version_list(row_id.trim(), path.trim()).await
}

#[tauri::command]
pub async fn content_version_switch(app: AppHandle, row_id: String, path: String, version_id: String) -> Result<String, String> {
    let rid = row_id.trim();
    let spec = Spec::new(Kind::Update, file_title(&path)).on_row(rid);
    jobs::run(&app, spec, async {
        install_control::row_idle(rid, "Смена версии")?;
        instance_lock::guard(rid)?;
        content_updates::version_switch(&app, rid, path.trim(), version_id.trim()).await
    })
    .await
}

#[tauri::command]
pub fn content_freeze_set(row_id: String, path: String, frozen: bool) -> Result<(), String> {
    crate::launcher::content_freeze::FrozenSet::for_row(row_id.trim())?.set(path.trim(), frozen)
}

#[tauri::command]
pub async fn content_updates_apply(app: AppHandle, row_id: String, paths: Vec<String>) -> Result<content_updates::ApplyReport, String> {
    let rid = row_id.trim();
    let title = if let [only] = paths.as_slice() { file_title(only) } else { String::new() };
    let again = Task::Updates { row_id: rid.into(), paths: paths.clone() };
    let spec = Spec::new(Kind::Update, title).on_row(rid).retry(again);
    jobs::run(&app, spec, async {
        install_control::row_idle(rid, "Обновление модов")?;
        instance_lock::guard_files(rid, &paths)?;
        content_updates::apply(&app, rid, paths).await
    })
    .await
}

#[tauri::command]
pub async fn loader_builds_list(loader: String, game: String) -> Result<loader_catalog::LoaderBuilds, String> {
    let client = crate::launcher::net::client_builder(crate::launcher::net::Service::Minecraft)?
        .timeout(std::time::Duration::from_secs(60))
        .build()
        .map_err(|e| e.to_string())?;
    loader_catalog::list(&client, loader.trim(), game.trim()).await
}

#[tauri::command]
pub async fn instance_loader_pin(app: AppHandle, row_id: String, version: Option<String>) -> Result<loader_upgrade::LoaderUpgrade, String> {
    let rid = row_id.trim();
    jobs::run(&app, Spec::new(Kind::Update, "").on_row(rid), async {
        install_control::row_idle(rid, "Смена версии загрузчика")?;
        instance_lock::guard(rid)?;
        loader_upgrade::pin(&app, rid, version).await
    })
    .await
}

#[tauri::command]
pub async fn instance_loader_upgrade(app: AppHandle, row_id: String) -> Result<loader_upgrade::LoaderUpgrade, String> {
    let rid = row_id.trim();
    jobs::run(&app, Spec::new(Kind::Update, "").on_row(rid), async {
        install_control::row_idle(rid, "Обновление загрузчика")?;
        instance_lock::guard(rid)?;
        loader_upgrade::upgrade(&app, rid).await
    })
    .await
}

#[tauri::command]
pub fn whats_new_pending() -> Result<Option<whats_new::WhatsNew>, String> {
    whats_new::pending()
}

#[tauri::command]
pub fn whats_new_dismiss(build: String) -> Result<(), String> {
    whats_new::dismiss(&build)
}
