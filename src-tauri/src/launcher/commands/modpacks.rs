use tauri::AppHandle;

use crate::launcher::console_bus;
use crate::launcher::jobs::{self, Kind, Spec, Task};
use crate::launcher::modpack;
use crate::launcher::pulse;

fn shown(name: Option<&str>, title: &str) -> String {
    name.map(str::trim).filter(|n| !n.is_empty()).unwrap_or(title).to_string()
}

#[tauri::command]
pub async fn modpack_install(
    app: AppHandle,
    project_id: String,
    title: String,
    version_id: Option<String>,
    name: Option<String>,
) -> Result<modpack::ModpackInstalled, String> {
    let (project, title) = (project_id.trim(), title.trim());
    let again = Task::Modpack { project_id: project.into(), title: title.into(), version_id: version_id.clone(), name: name.clone() };
    let spec = Spec::new(Kind::Modpack, shown(name.as_deref(), title)).retry(again);
    let result = jobs::run(&app, spec, async {
        let version = version_id.as_deref().map(str::trim);
        if crate::launcher::curseforge::is_cf(project) {
            return crate::launcher::curseforge::install_modpack(&app, project, title, version, name.as_deref()).await;
        }
        modpack::install(&app, project, title, version, name.as_deref()).await
    })
    .await;
    pulse::built(&result);
    if let Err(e) = &result {
        console_bus::push(&app, format!("Установка сборки «{title}» не удалась: {e}"));
    }
    result
}

#[tauri::command]
pub async fn modpack_install_file(app: AppHandle, path: String, name: Option<String>) -> Result<modpack::ModpackInstalled, String> {
    let again = Task::ModpackFile { path: path.trim().into(), name: name.clone() };
    let path = std::path::PathBuf::from(path.trim());
    let file = path.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
    let spec = Spec::new(Kind::Modpack, shown(name.as_deref(), &file)).retry(again);
    let result = jobs::run(&app, spec, modpack::install_local(&app, &path, name.as_deref().map(str::trim))).await;
    pulse::built(&result);
    if let Err(e) = &result {
        console_bus::push(&app, format!("Установка сборки из файла «{}» не удалась: {e}", path.display()));
    }
    result
}

#[tauri::command]
pub async fn instances_backfill_icons() -> Result<u32, String> {
    modpack::backfill_icons().await
}

#[tauri::command]
pub async fn modpack_versions(project_id: String) -> Result<Vec<modpack::PackVersion>, String> {
    if crate::launcher::curseforge::is_cf(&project_id) {
        return crate::launcher::curseforge::pack_versions(project_id.trim()).await;
    }
    modpack::versions(project_id.trim()).await
}
