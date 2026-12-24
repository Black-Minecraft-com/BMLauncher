use tauri::AppHandle;

use crate::launcher::content;
use crate::launcher::install_control;
use crate::launcher::jobs::{self, Kind, Spec, Task};
use crate::launcher::launcher_log;
use crate::launcher::project_page;
use crate::launcher::shell_open;

#[tauri::command]
pub async fn content_search(request: content::SearchQuery) -> Result<content::SearchPage, String> {
    if request.source.as_deref() == Some("curseforge") {
        return crate::launcher::curseforge::search(&request).await;
    }
    content::search(&request).await
}

#[tauri::command]
pub async fn content_game_versions() -> Result<Vec<project_page::GameVersionTag>, String> {
    project_page::game_versions().await
}

#[tauri::command]
pub async fn content_project(project_id: String) -> Result<project_page::ProjectDetails, String> {
    if crate::launcher::curseforge::is_cf(&project_id) {
        return crate::launcher::curseforge::details(&project_id).await;
    }
    project_page::details(&project_id).await
}

#[tauri::command]
pub async fn content_version_changelogs(ids: Vec<String>) -> Result<std::collections::HashMap<String, String>, String> {
    project_page::changelogs(&ids).await
}

#[tauri::command]
pub async fn content_project_versions(project_id: String) -> Result<Vec<project_page::ProjectVersion>, String> {
    if crate::launcher::curseforge::is_cf(&project_id) {
        return crate::launcher::curseforge::versions(&project_id).await;
    }
    project_page::versions(&project_id).await
}

#[tauri::command]
pub async fn content_categories(project_type: String, source: Option<String>) -> Result<Vec<content::CategoryTag>, String> {
    if source.as_deref() == Some("curseforge") {
        return crate::launcher::curseforge::categories(project_type.trim()).await;
    }
    content::categories(project_type.trim()).await
}

#[tauri::command]
pub async fn content_install(
    app: AppHandle,
    row_id: String,
    project_id: String,
    project_type: String,
    version_id: Option<String>,
    title: Option<String>,
) -> Result<Vec<String>, String> {
    let (rid, project, kind) = (row_id.trim(), project_id.trim(), project_type.trim());
    let version = version_id.as_deref().map(str::trim);
    let again = Task::Content {
        row_id: rid.into(),
        project_id: project.into(),
        project_type: kind.into(),
        version_id: version.map(str::to_string),
        title: title.clone(),
    };
    let spec = Spec::new(Kind::of_project(kind), title.unwrap_or_default()).on_row(rid).retry(again);
    jobs::run(&app, spec, async {
        if kind == "mod" {
            install_control::row_idle(rid, "Установка мода")?;
        }
        if crate::launcher::curseforge::is_cf(project) {
            return crate::launcher::curseforge::install_version(&app, rid, project, kind, version).await;
        }
        content::install_version(&app, rid, project, kind, version).await
    })
    .await
}

#[tauri::command]
pub async fn gone_answer(app: AppHandle, row_id: String, back: bool) -> Result<(), String> {
    let rid = row_id.trim();
    let (_, game_dir) = crate::launcher::instances::resolve_launch_target(rid)?;
    let gone = content::gone_mods(&game_dir);
    let names: Vec<&str> = gone.iter().map(|g| g.name.as_str()).collect();
    let answer = if back { "вернуть" } else { "играть без них" };
    launcher_log::append_line(&format!("Пропавшие моды в «{rid}» ({}): {answer}", names.join(", ")));
    if !back {
        return content::forget_gone(&game_dir);
    }
    for g in gone {
        content_install(app.clone(), rid.into(), g.project, "mod".into(), Some(g.version), Some(g.name)).await?;
    }
    Ok(())
}

#[tauri::command]
pub fn content_enable_resource_pack(row_id: String, project_id: String) -> Result<bool, String> {
    let result = content::enable_resource_pack(row_id.trim(), project_id.trim());
    match &result {
        Ok(true) => launcher_log::append_line(&format!("Ресурспак {} включён в сборке {}", project_id.trim(), row_id.trim())),
        Ok(false) => launcher_log::append_line(&format!("Ресурспак {} уже был включён в сборке {}", project_id.trim(), row_id.trim())),
        Err(e) => launcher_log::append_line(&format!("Ресурспак {} не включила в сборке {}: {e}", project_id.trim(), row_id.trim())),
    }
    result
}

#[tauri::command]
pub async fn datapack_plan(row_id: String, project_id: String) -> Result<content::DatapackPlan, String> {
    if crate::launcher::curseforge::is_cf(&project_id) {
        return crate::launcher::curseforge::datapack_plan(row_id.trim(), project_id.trim()).await;
    }
    content::datapack_plan(row_id.trim(), project_id.trim()).await
}

#[tauri::command]
pub async fn datapack_install(
    app: AppHandle,
    row_id: String,
    project_id: String,
    world: Option<String>,
    title: Option<String>,
) -> Result<Vec<String>, String> {
    let (rid, project) = (row_id.trim(), project_id.trim());
    let again = Task::Datapack { row_id: rid.into(), project_id: project.into(), world: world.clone(), title: title.clone() };
    let spec = Spec::new(Kind::Datapack, title.unwrap_or_default()).on_row(rid).retry(again);
    jobs::run(&app, spec, async {
        install_control::row_idle(rid, "Установка датапака")?;
        if crate::launcher::curseforge::is_cf(project) {
            return crate::launcher::curseforge::install_datapack(&app, rid, project, world.as_deref()).await;
        }
        content::install_datapack(&app, rid, project, world.as_deref()).await
    })
    .await
}

#[tauri::command]
pub fn content_installed(row_id: String) -> Result<Vec<String>, String> {
    content::installed_projects(row_id.trim())
}

#[tauri::command]
pub fn content_installed_details(row_id: String) -> Result<Vec<content::InstalledProject>, String> {
    content::installed_details(row_id.trim())
}

#[tauri::command]
pub fn content_remove(row_id: String, project_id: String) -> Result<(), String> {
    install_control::row_idle(row_id.trim(), "Удаление")?;
    jobs::row_free(row_id.trim())?;
    crate::launcher::instance_lock::guard(&row_id)?;
    content::remove(row_id.trim(), project_id.trim())
}

#[tauri::command]
pub fn content_target(row_id: String) -> Result<content::InstanceTarget, String> {
    content::instance_target(row_id.trim())
}

#[tauri::command]
pub fn content_groups_load(row_id: String) -> Result<Vec<crate::launcher::content_groups::ContentGroup>, String> {
    Ok(crate::launcher::content_groups::ContentGroupStore::for_row(row_id.trim())?.load())
}

#[tauri::command]
pub fn content_groups_save(
    row_id: String,
    groups: Vec<crate::launcher::content_groups::ContentGroup>,
) -> Result<Vec<crate::launcher::content_groups::ContentGroup>, String> {
    crate::launcher::content_groups::ContentGroupStore::for_row(row_id.trim())?.save(groups)
}

#[tauri::command]
pub async fn content_download_file(version_id: String) -> Result<String, String> {
    let path = if crate::launcher::curseforge::is_cf(&version_id) {
        crate::launcher::curseforge::save_version_file(&version_id).await?
    } else {
        content::save_version_file(&version_id).await?
    };
    let _ = shell_open::reveal_file(&path);
    Ok(path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default())
}
