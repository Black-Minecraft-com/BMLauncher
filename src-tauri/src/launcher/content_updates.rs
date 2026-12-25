mod context;
mod file_swap;
mod modrinth;
mod planner;
mod report;
mod shops;
mod versions;

use std::path::PathBuf;
use std::sync::Arc;

use serde_json::json;
use tauri::AppHandle;

use crate::launcher::console_bus::{self, ProgressVariant};
use crate::launcher::content;
use crate::launcher::content_freeze::FrozenSet;
use crate::launcher::content_scan::{ContentFile, ContentKind};
use crate::launcher::curseforge::is_cf;
use crate::launcher::jobs;
use crate::launcher::loader_version::LoaderNeed;
use crate::launcher::project_page;

use file_swap::FileSwap;
use modrinth::{ProjectInfo, RemoteFile, RemoteVersion, timestamp};
use planner::{Candidate, Planner};
use shops::Shops;
use report::{BlockedUpdate, CHANGELOG_LIMIT, ChangelogEntry, ContentItem, FailedUpdate, Health, LoaderState};
pub use versions::{VersionList, list as version_list, switch as version_switch};

pub use context::InstanceContext;
pub(crate) use context::RowLock;
pub use report::{ApplyReport, Changelog, UpdatesReport};

fn display_title(file: &ContentFile, project: Option<&ProjectInfo>) -> String {
    project
        .map(|p| p.title.clone())
        .filter(|t| !t.trim().is_empty())
        .unwrap_or_else(|| file.file_name().trim_end_matches(".disabled").to_string())
}

fn unknown_names(files: &[ContentFile]) -> Vec<String> {
    let mut names: Vec<String> = files
        .iter()
        .map(|f| {
            let name = f.file_name().trim_end_matches(".disabled");
            match &f.world {
                Some(world) => format!("{name} ({world})"),
                None => name.to_string(),
            }
        })
        .collect();
    names.sort_by_key(|n| n.to_lowercase());
    names.dedup();
    names
}

fn from_curseforge(manifest: &content::ContentManifest, file: &ContentFile) -> bool {
    let name = file.file_name().trim_end_matches(".disabled");
    manifest
        .projects
        .iter()
        .any(|(key, e)| key.starts_with("cf:") && e.folder == file.folder() && e.file_name.eq_ignore_ascii_case(name))
}

pub async fn check(row_id: &str) -> Result<UpdatesReport, String> {
    let ctx = InstanceContext::load(row_id)?;
    let api = Shops::new()?;
    let files = ctx.scan_all().await?;
    let (candidates, unknown) = Planner { ctx: &ctx, api: &api }.plan(files).await?;
    let manifest = content::load_manifest(&ctx.game_dir);
    let frozen = FrozenSet::at(&ctx.game_dir);
    let (curseforge, unknown): (Vec<ContentFile>, Vec<ContentFile>) = unknown
        .into_iter()
        .filter(|f| !(f.kind == ContentKind::Mod && crate::launcher::cosmetics::is_our_mod(f.file_name())))
        .partition(|f| from_curseforge(&manifest, f));
    let mut ids: Vec<String> = candidates.iter().map(|c| c.current.project_id.clone()).collect();
    ids.sort();
    ids.dedup();
    let projects = api.projects(&ids).await;
    let mut items: Vec<ContentItem> = candidates
        .into_iter()
        .map(|c| {
            let project = projects.get(&c.current.project_id);
            let is_frozen = frozen.contains(&c.file.rel);
            ContentItem {
                frozen: is_frozen,
                title: display_title(&c.file, project),
                path: c.file.rel.clone(),
                file_name: c.file.file_name().to_string(),
                kind: c.file.kind,
                world: c.file.world.clone(),
                enabled: c.file.enabled,
                project_id: c.current.project_id.clone(),
                project_type: project.map(|p| p.project_type.clone()).unwrap_or_default(),
                slug: project.map(|p| p.slug.clone()).unwrap_or_default(),
                icon_url: project.and_then(|p| p.icon_url.clone()),
                health: project.map(|p| p.health).unwrap_or(Health::Fine),
                current: c.current.brief(),
                update: c.latest.as_ref().filter(|_| !is_frozen).map(RemoteVersion::brief),
            }
        })
        .collect();
    items.sort_by(|a, b| {
        b.update
            .is_some()
            .cmp(&a.update.is_some())
            .then_with(|| a.title.to_lowercase().cmp(&b.title.to_lowercase()))
    });
    Ok(UpdatesReport {
        items,
        unknown: unknown_names(&unknown),
        curseforge: unknown_names(&curseforge),
        game_version: ctx.target.game_version.clone(),
        loader: ctx.loader.map(|k| LoaderState {
            loader: k.id().to_string(),
            installed: ctx.installed_loader_version(),
        }),
    })
}

fn hand_dir(ctx: &InstanceContext) -> PathBuf {
    ctx.game_dir.join(".blau").join("by-hand")
}

async fn bytes_of(app: &AppHandle, ctx: &InstanceContext, api: &Shops, name: &str, version: &RemoteVersion, file: &RemoteFile) -> Result<Arc<Vec<u8>>, String> {
    if file.page.is_none() {
        return api.download(version, file).await;
    }
    let dir = hand_dir(ctx);
    api.fetch_by_hand(app, &dir, &[(name.to_string(), file)]).await?;
    api.taken_by_hand(&dir, file).ok_or_else(|| "Файл не найден".to_string())
}

async fn single(ctx: &InstanceContext, api: &Shops, rel: &str) -> Result<Candidate, String> {
    let files = ctx.scan_paths(vec![rel.to_string()]).await?;
    if files.is_empty() {
        return Err("Файл не найден — возможно, его уже обновили или удалили".into());
    }
    let (mut candidates, _) = Planner { ctx, api }.plan(files).await?;
    candidates.pop().ok_or_else(|| "Этого файла нет на Modrinth".to_string())
}

pub async fn changelog(row_id: &str, rel: &str) -> Result<Changelog, String> {
    let ctx = InstanceContext::load(row_id)?;
    let api = Shops::new()?;
    let c = single(&ctx, &api, rel).await?;
    let Some(latest) = c.latest else {
        return Ok(Changelog { entries: Vec::new(), more: false });
    };
    let upper = timestamp(&latest.published);
    let lower = timestamp(&c.current.published);
    let mut between: Vec<RemoteVersion> = api
        .project_versions(&c.current.project_id, &c.filter, &ctx.target.game_version)
        .await
        .unwrap_or_default()
        .into_iter()
        .filter(|v| {
            let t = timestamp(&v.published);
            v.id != c.current.id && t > lower && (upper.is_none() || t <= upper)
        })
        .collect();
    if !between.iter().any(|v| v.id == latest.id) {
        between.push(latest.clone());
    }
    between.sort_by_key(|v| std::cmp::Reverse(timestamp(&v.published)));
    let more = between.len() > CHANGELOG_LIMIT;
    between.truncate(CHANGELOG_LIMIT);
    let ids: Vec<String> = between.iter().map(|v| v.id.clone()).collect();
    let mut logs = api.changelogs(&ids).await;
    for v in &mut between {
        if let Some(log) = logs.remove(&v.id) {
            v.changelog = log;
        }
    }
    Ok(Changelog {
        entries: between
            .into_iter()
            .map(|v| ChangelogEntry {
                html: if is_cf(&v.id) { project_page::clean_html(&v.changelog) } else { project_page::render_markdown(&v.changelog) },
                number: v.number,
                name: v.name,
                published: v.published,
                channel: v.channel,
            })
            .collect(),
        more,
    })
}

pub async fn requirement(row_id: &str, rel: &str) -> Result<Option<LoaderNeed>, String> {
    let ctx = InstanceContext::load(row_id)?;
    let api = Shops::new()?;
    let c = single(&ctx, &api, rel).await?;
    let (Some(kind), Some(latest)) = (ctx.loader, c.latest.as_ref()) else {
        return Ok(None);
    };
    if c.file.kind != ContentKind::Mod {
        return Ok(None);
    }
    let Some(file) = latest.file.as_ref() else {
        return Ok(None);
    };
    if file.page.is_some() {
        return Ok(None);
    }
    let bytes = api.download(latest, file).await?;
    let installed = ctx.installed_loader_version();
    Ok(kind.check(&bytes, installed.as_deref()))
}

pub async fn apply(app: &AppHandle, row_id: &str, rels: Vec<String>) -> Result<ApplyReport, String> {
    let _lock = RowLock::acquire(row_id)?;
    let ctx = InstanceContext::load(row_id)?;
    let api = Shops::new()?;
    let mut wanted: Vec<String> = rels.into_iter().map(|r| r.trim().replace('\\', "/")).filter(|r| !r.is_empty()).collect();
    wanted.sort();
    wanted.dedup();
    let frozen = FrozenSet::at(&ctx.game_dir);
    wanted.retain(|r| !frozen.contains(r));
    let files = ctx.scan_paths(wanted).await?;
    let (candidates, _) = Planner { ctx: &ctx, api: &api }.plan(files).await?;
    let mut todo: Vec<Candidate> = candidates.into_iter().filter(|c| c.latest.is_some()).collect();
    let closed = |c: &Candidate| c.latest.as_ref().and_then(|v| v.file.as_ref()).is_some_and(|f| f.page.is_some());
    todo.sort_by_key(closed);
    let by_hand = todo.iter().position(closed).unwrap_or(todo.len());
    let dir = hand_dir(&ctx);
    let mut hand_error = None;
    let mut ids: Vec<String> = todo.iter().map(|c| c.current.project_id.clone()).collect();
    ids.sort();
    ids.dedup();
    let projects = api.projects(&ids).await;
    let installed_loader = ctx.installed_loader_version();
    let total = todo.len() as u32;
    let sizes: Vec<u64> = todo[..by_hand].iter().filter_map(|c| c.latest.as_ref()?.file.as_ref()).map(|f| f.size).collect();
    if let Some(job) = jobs::current().filter(|_| !sizes.is_empty() && !sizes.contains(&0)) {
        job.sized(sizes.iter().sum());
    }
    let mut report = ApplyReport::default();

    for (i, c) in todo.iter().enumerate() {
        let title = display_title(&c.file, projects.get(&c.current.project_id));
        let Some(latest) = c.latest.as_ref() else {
            continue;
        };
        console_bus::emit_progress(
            app,
            "content",
            i as u32,
            total.max(1),
            console_bus::tr("progress.updatingName", json!({ "name": title })),
        );
        if jobs::cancelled() {
            return Err(jobs::CANCELLED.into());
        }
        let fail = |error: String| FailedUpdate {
            path: c.file.rel.clone(),
            title: title.clone(),
            error,
        };
        let Some(file) = latest.file.as_ref() else {
            report.failed.push(fail("У новой версии нет файла".into()));
            continue;
        };
        if i == by_hand {
            let files: Vec<(String, &RemoteFile)> = todo[by_hand..]
                .iter()
                .filter_map(|c| Some((display_title(&c.file, projects.get(&c.current.project_id)), c.latest.as_ref()?.file.as_ref()?)))
                .collect();
            hand_error = api.fetch_by_hand(app, &dir, &files).await.err();
        }
        let got = if i < by_hand {
            api.download(latest, file).await
        } else {
            api.taken_by_hand(&dir, file).ok_or_else(|| hand_error.clone().unwrap_or_else(|| "Файл не найден".into()))
        };
        let bytes = match got {
            Ok(b) => b,
            Err(e) if jobs::cancelled() => return Err(e),
            Err(e) => {
                report.failed.push(fail(e));
                continue;
            }
        };
        if c.file.kind == ContentKind::Mod {
            if let Some(need) = ctx.loader.and_then(|k| k.check(&bytes, installed_loader.as_deref())) {
                report.blocked.push(BlockedUpdate {
                    path: c.file.rel.clone(),
                    title: title.clone(),
                    need,
                });
                continue;
            }
        }
        let swap = FileSwap { game_dir: &ctx.game_dir, file: &c.file };
        match swap.apply(&file.file_name, &bytes) {
            Ok(new_name) => {
                let _ = content::record_updated_file(&ctx.game_dir, c.file.folder(), c.file.file_name(), &new_name, &latest.id);
                report.updated += 1;
            }
            Err(e) => report.failed.push(fail(e)),
        }
    }

    let (message, variant) = if report.updated > 0 {
        (console_bus::tr("progress.updatesDone", json!({ "n": report.updated })), ProgressVariant::Success)
    } else if !report.failed.is_empty() {
        (
            console_bus::tr("progress.updatesFailed", json!({ "error": report.failed[0].error })),
            ProgressVariant::Error,
        )
    } else {
        (console_bus::tr("progress.updatesNone", json!({})), ProgressVariant::Success)
    };
    console_bus::emit_progress_with_variant(app, "content", 1, 1, message, variant);
    Ok(report)
}
