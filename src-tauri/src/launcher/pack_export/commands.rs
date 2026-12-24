use std::path::PathBuf;

use serde::Serialize;
use tauri::AppHandle;

use super::exporter::{ExportOutcome, PackExporter, RowInfo};
use super::job::ExportJob;
use super::loader::GameStack;
use super::names;
use super::settings::ExportSettings;
use super::tree::{self, ExportNode};
use crate::launcher::jobs::{self, Kind, Spec};
use crate::launcher::shell_open;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportOverview {
    pub label: String,
    pub icon_url: Option<String>,
    pub minecraft: String,
    pub loader: Option<String>,
    pub loader_version: Option<String>,
    pub tree: Vec<ExportNode>,
    pub saved: Option<ExportSettings>,
}

#[tauri::command]
pub async fn pack_export_overview(row_id: String) -> Result<ExportOverview, String> {
    tokio::task::spawn_blocking(move || {
        let row = RowInfo::resolve(row_id.trim())?;
        let stack = GameStack::for_version(&row.version_id);
        Ok(ExportOverview {
            tree: tree::build(&row.game_dir),
            saved: ExportSettings::load(&row.game_dir),
            label: row.label,
            icon_url: row.icon_url,
            minecraft: stack.minecraft,
            loader: stack.loader,
            loader_version: stack.loader_version,
        })
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn pack_export_run(app: AppHandle, row_id: String, settings: ExportSettings) -> Result<ExportOutcome, String> {
    let rid = row_id.trim();
    let spec = Spec::new(Kind::Export, settings.name.trim()).about(rid);
    jobs::run(&app, spec, async { PackExporter::new(app.clone(), rid, settings)?.run().await }).await
}

#[tauri::command]
pub fn pack_export_cancel() {
    ExportJob::request_cancel();
}

#[tauri::command]
pub fn pack_export_reveal(path: String) -> Result<(), String> {
    let out = names::output_dir()?;
    let target = PathBuf::from(path.trim());
    if target.parent() != Some(out.as_path()) || !target.exists() {
        return shell_open::reveal_path(&out);
    }
    reveal_selected(&target).or_else(|_| shell_open::reveal_path(&out))
}

#[cfg(target_os = "windows")]
fn reveal_selected(target: &std::path::Path) -> Result<(), String> {
    let mut arg = std::ffi::OsString::from("/select,");
    arg.push(target.as_os_str());
    std::process::Command::new("explorer").arg(arg).spawn().map(|_| ()).map_err(|e| e.to_string())
}

#[cfg(not(target_os = "windows"))]
fn reveal_selected(target: &std::path::Path) -> Result<(), String> {
    shell_open::reveal_path(target.parent().ok_or("Нет папки")?)
}
