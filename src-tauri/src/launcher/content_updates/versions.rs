use serde::Serialize;
use tauri::AppHandle;

use super::context::{InstanceContext, RowLock};
use super::display_title;
use super::file_swap::FileSwap;
use super::modrinth::RemoteVersion;
use super::shops::Shops;
use crate::launcher::console_bus::{self, ProgressVariant};
use crate::launcher::content;
use crate::launcher::content_freeze::FrozenSet;
use crate::launcher::content_scan::ContentKind;
use crate::launcher::jobs;
use crate::launcher::project_page;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VersionOption {
    pub id: String,
    pub number: String,
    pub name: String,
    pub published: String,
    pub channel: String,
    pub compatible: bool,
    pub current: bool,
    pub changelog_html: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VersionList {
    pub title: String,
    pub game_version: String,
    pub loader: Option<String>,
    pub items: Vec<VersionOption>,
}

fn is_compatible(ctx: &InstanceContext, filter: &[String], v: &RemoteVersion) -> bool {
    let game_ok = v.game_versions.iter().any(|g| *g == ctx.target.game_version);
    let loader_ok = filter.is_empty() || v.loaders.iter().any(|l| filter.contains(l));
    game_ok && loader_ok
}

pub async fn list(row_id: &str, rel: &str) -> Result<VersionList, String> {
    let ctx = InstanceContext::load(row_id)?;
    let api = Shops::new()?;
    let c = super::single(&ctx, &api, rel).await?;
    let projects = api.projects(std::slice::from_ref(&c.current.project_id)).await;
    let title = display_title(&c.file, projects.get(&c.current.project_id));
    let mut all = api.all_versions(&c.current.project_id).await?;
    all.sort_by_key(|v| std::cmp::Reverse(super::timestamp(&v.published)));
    let items = all
        .iter()
        .map(|v| VersionOption {
            id: v.id.clone(),
            number: v.number.clone(),
            name: v.name.clone(),
            published: v.published.clone(),
            channel: v.channel.clone(),
            compatible: is_compatible(&ctx, &c.filter, v),
            current: v.id == c.current.id,
            changelog_html: project_page::render_markdown(&v.changelog),
        })
        .collect();
    Ok(VersionList {
        title,
        game_version: ctx.target.game_version.clone(),
        loader: ctx.target.loader.clone(),
        items,
    })
}

pub async fn switch(app: &AppHandle, row_id: &str, rel: &str, version_id: &str) -> Result<String, String> {
    let _lock = RowLock::acquire(row_id)?;
    let ctx = InstanceContext::load(row_id)?;
    let api = Shops::new()?;
    let c = super::single(&ctx, &api, rel).await?;
    if c.current.id == version_id {
        return Ok(c.file.file_name().to_string());
    }
    let all = api.all_versions(&c.current.project_id).await?;
    let target = all
        .into_iter()
        .find(|v| v.id == version_id)
        .ok_or_else(|| "Такой версии у проекта нет".to_string())?;
    let file = target.file.as_ref().ok_or_else(|| "У этой версии нет файла".to_string())?;
    let title = c.file.file_name().trim_end_matches(".disabled");
    console_bus::emit_progress_with_variant(app, "content", 0, 1, console_bus::tr("progress.updatingName", serde_json::json!({ "name": title })), ProgressVariant::Indeterminate);
    let bytes = super::bytes_of(app, &ctx, &api, title, &target, file).await?;
    if c.file.kind == ContentKind::Mod {
        let installed = ctx.installed_loader_version();
        if let Some(need) = ctx.loader.and_then(|k| k.check(&bytes, installed.as_deref())) {
            return Err(format!(
                "Этой версии нужен {} {}, а стоит {}",
                need.loader,
                need.required,
                need.installed.unwrap_or_else(|| "другая версия".into())
            ));
        }
    }
    jobs::seal()?;
    let swap = FileSwap { game_dir: &ctx.game_dir, file: &c.file };
    let new_name = swap.apply(&file.file_name, &bytes)?;
    let _ = content::record_updated_file(&ctx.game_dir, c.file.folder(), c.file.file_name(), &new_name, &target.id);
    let new_rel = format!("{}/{}", c.file.folder(), new_name);
    FrozenSet::at(&ctx.game_dir).rename(&c.file.rel, &new_rel)?;
    Ok(new_name)
}
