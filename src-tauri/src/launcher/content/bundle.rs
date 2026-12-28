use std::collections::{HashSet, VecDeque};
use std::path::Path;

use serde_json::json;
use tauri::AppHandle;

use crate::launcher::console_bus::{self, ProgressVariant};
use crate::launcher::instance_lock;
use crate::launcher::jobs;
use crate::launcher::launcher_log;
use crate::launcher::mod_dupes;
use crate::launcher::mod_requires;
use crate::launcher::packs::{self, PackKind};

use super::download::safe_file_name;
use super::manifest::{InstalledEntry, load_manifest, save_manifest};
use super::plan::{Plan, Planner, Shop, Skip, Skipped};
use super::staging::{Staged, Staging};
use super::target::InstanceTarget;

type Progress<'a> = &'a (dyn Fn(usize, usize, &str) + Send + Sync);

pub(crate) struct Order<'a> {
    pub(crate) game_dir: &'a Path,
    pub(crate) target: &'a InstanceTarget,
    pub(crate) folder: &'a str,
    pub(crate) project: &'a str,
    pub(crate) version: Option<&'a str>,
}

fn place_of(folder: &str, path: &Path, file_name: String) -> Result<(String, String), String> {
    let Some(kind) = PackKind::of_folder(folder) else {
        return Ok((folder.to_string(), file_name));
    };
    let done = packs::settle(kind, path, &file_name)?;
    let folder = match done.kind {
        PackKind::Resource => "resourcepacks",
        PackKind::Shader => "shaderpacks",
        PackKind::Data => folder,
    };
    Ok((folder.to_string(), done.file_name))
}

fn weight(plan: &Plan) -> Option<u64> {
    let sizes: Vec<u64> = plan.items.iter().filter(|i| !plan.is_ready(&i.pick.project)).map(|i| i.pick.size).collect();
    (!sizes.is_empty() && !sizes.contains(&0)).then(|| sizes.iter().sum())
}

pub(crate) async fn gather<S: Shop>(shop: &S, order: &Order<'_>, progress: Progress<'_>) -> Result<(Staging, Vec<Skipped>), String> {
    let manifest = load_manifest(order.game_dir);
    let planner = Planner { shop, game_dir: order.game_dir, target: order.target, manifest: &manifest };
    let plan = planner.build(order.project, order.version).await?;
    if let (Some(job), Some(main)) = (jobs::current(), plan.item(order.project)) {
        job.name_it(&main.pick.title);
    }
    if let (Some(job), Some(total)) = (jobs::current(), weight(&plan)) {
        job.sized(total);
    }
    let mut staging = Staging::open(order.game_dir)?;
    fill(shop, order, &plan, &mut staging, progress).await?;
    Ok((staging, plan.skipped))
}

pub(crate) struct Refused {
    pub(crate) project: String,
    pub(crate) why: String,
}

pub(crate) async fn gather_many<S: Shop>(
    shop: &S,
    game_dir: &Path,
    target: &InstanceTarget,
    projects: &[String],
    progress: Progress<'_>,
) -> Result<(Staging, Vec<Refused>), String> {
    let manifest = load_manifest(game_dir);
    let planner = Planner { shop, game_dir, target, manifest: &manifest };
    let mut plans: Vec<(&String, Plan)> = Vec::new();
    let mut refused: Vec<Refused> = Vec::new();
    for project in projects {
        let why = match planner.build(project, None).await {
            Ok(plan) => match plan.skipped.iter().find(|s| s.why != Skip::AlreadyInstalled) {
                Some(gap) => gap.explain(target, S::PLACE),
                None => {
                    plans.push((project, plan));
                    continue;
                }
            },
            Err(e) => e,
        };
        refused.push(Refused { project: project.clone(), why });
    }
    if plans.is_empty() {
        return Err(refused.into_iter().next().map_or_else(|| "Ставить нечего".into(), |r| r.why));
    }
    let mut counted: HashSet<&str> = HashSet::new();
    let sizes: Vec<u64> = plans
        .iter()
        .flat_map(|(_, plan)| plan.items.iter().filter(|i| !plan.is_ready(&i.pick.project)))
        .filter(|i| counted.insert(&i.pick.project))
        .map(|i| i.pick.size)
        .collect();
    if let (Some(job), false) = (jobs::current(), sizes.contains(&0)) {
        job.sized(sizes.iter().sum());
    }
    let total = sizes.len();
    let step = |done: usize, _: usize, name: &str| progress(done, total, name);
    let mut staging = Staging::open(game_dir)?;
    for (project, plan) in &plans {
        let order = Order { game_dir, target, folder: "mods", project, version: None };
        fill(shop, &order, plan, &mut staging, &step).await?;
        if let Some(item) = staging.items.iter_mut().find(|i| i.key == **project) {
            item.entry.dependency = false;
        }
    }
    Ok((staging, refused))
}

async fn fill<S: Shop>(shop: &S, order: &Order<'_>, plan: &Plan, staging: &mut Staging, progress: Progress<'_>) -> Result<(), String> {
    let mut queue: VecDeque<String> = VecDeque::from([order.project.to_string()]);
    let mut seen: HashSet<String> = HashSet::new();
    while let Some(project) = queue.pop_front() {
        if !seen.insert(project.clone()) || staging.holds(&project) {
            continue;
        }
        if plan.is_ready(&project) {
            staging.enable.push(project);
            continue;
        }
        let Some(item) = plan.item(&project) else { continue };
        let dependency = project != order.project;
        let file_name = safe_file_name(&item.pick.file_name)?.to_string();
        progress(staging.items.len(), plan.items.len(), &item.pick.title);
        let path = staging.slot(&file_name)?;
        shop.fetch(&item.pick, &path).await?;
        if dependency && order.folder == "mods" {
            if let Some(twin) = mod_dupes::twin_of_jar(order.game_dir, &path, &file_name) {
                staging.twins.push((project, twin));
                continue;
            }
        }
        if dependency {
            jobs::also(&item.pick.title);
        }
        let (folder, file_name) = place_of(order.folder, &path, file_name)?;
        staging.items.push(Staged {
            key: project,
            path,
            entry: InstalledEntry {
                version_id: item.pick.version.clone(),
                file_name,
                folder,
                dependency,
                game_version: Some(order.target.game_version.clone()),
                loader: order.target.loader.clone(),
                requires: Some(item.requires.clone()),
            },
            replaces: Vec::new(),
        });
        queue.extend(item.requires.iter().cloned());
    }
    Ok(())
}

pub(crate) async fn install<S: Shop>(app: &AppHandle, row_id: &str, shop: &S, order: &Order<'_>) -> Result<Vec<String>, String> {
    let progress = announce(app);
    let (staging, skipped) = gather(shop, order, &progress).await?;
    let mut notes: Vec<String> = Vec::new();
    for s in &skipped {
        let text = s.explain(order.target, S::PLACE);
        launcher_log::append_line(&format!("Установка в «{row_id}»: {text}"));
        if matches!(s.why, Skip::Conflict { .. }) {
            notes.push(text);
        }
    }
    settle(app, row_id, order, staging, notes).await
}

pub(crate) async fn install_many<S: Shop>(
    app: &AppHandle,
    row_id: &str,
    shop: &S,
    game_dir: &Path,
    target: &InstanceTarget,
    projects: &[String],
) -> Result<(Vec<String>, Vec<Refused>), String> {
    let progress = announce(app);
    let (staging, refused) = gather_many(shop, game_dir, target, projects, &progress).await?;
    for r in &refused {
        launcher_log::append_line(&format!("Установка набора в «{row_id}»: {} пропускаю — {}", r.project, r.why));
    }
    let order = Order { game_dir, target, folder: "mods", project: "", version: None };
    let installed = settle(app, row_id, &order, staging, Vec::new()).await?;
    let mut manifest = load_manifest(game_dir);
    manifest.boosted.extend(installed.iter().cloned());
    save_manifest(game_dir, &manifest)?;
    Ok((installed, refused))
}

fn announce(app: &AppHandle) -> impl Fn(usize, usize, &str) + Send + Sync + '_ {
    |done, total, name| {
        console_bus::emit_progress(app, "content", done as u32, total as u32, console_bus::tr("progress.downloadingName", json!({ "name": name })));
    }
}

async fn settle(app: &AppHandle, row_id: &str, order: &Order<'_>, mut staging: Staging, mut notes: Vec<String>) -> Result<Vec<String>, String> {
    if order.folder == "mods" {
        notes.extend(mod_requires::complete(app, order.game_dir, order.target, &mut staging).await?);
    }
    instance_lock::guard(row_id)?;
    jobs::seal()?;
    let main = staging.items.iter().find(|i| !i.entry.dependency).map(|i| format!("{}/{}", i.entry.folder, i.entry.file_name));
    let installed = staging.commit()?;
    if let (Some(job), Some(file)) = (jobs::current(), main) {
        job.lies_at(file);
    }
    let (message, variant) = if !notes.is_empty() {
        (console_bus::tr("progress.needsFailed", json!({ "error": notes.join("; ") })), ProgressVariant::Error)
    } else if installed.len() > 1 {
        (console_bus::tr("progress.contentDoneMany", json!({ "n": installed.len() })), ProgressVariant::Success)
    } else {
        (console_bus::tr("progress.contentDone", json!({})), ProgressVariant::Success)
    };
    console_bus::emit_progress_with_variant(app, "content", 1, 1, message, variant);
    Ok(installed)
}
