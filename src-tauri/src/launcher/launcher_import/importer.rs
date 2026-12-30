use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use serde::Serialize;
use tauri::{AppHandle, Emitter};

use super::found::{FoundInstance, LauncherKind, Share};
use super::planted::drop_planted;
use super::Places;
use crate::launcher::console_bus::{self, ProgressVariant};
use crate::launcher::file_copy::{CancelToken, CopyPlan, CANCELLED};
use crate::launcher::game_options::same_dir;
use crate::launcher::home;
use crate::launcher::instances;
use crate::launcher::jobs;
use crate::launcher::paths;
use crate::launcher::vanilla_install;

const PHASE: &str = "import";
const EVENT: &str = "import-progress";

const SKIP_TOP: &[&str] = &[
    "versions",
    "libraries",
    "assets",
    "runtime",
    "natives",
    "logs",
    "crash-reports",
    "webcache",
    "webcache2",
    "bin",
    "downloads",
    "server-resource-packs",
    ".fabric",
    ".mixin.out",
    ".cache",
    ".blau",
    "debug",
    "minecraftinstance.json",
    "instance.json",
    "instance.cfg",
    "mmc-pack.json",
    "profile.json",
    "usercache.json",
];

const TLAUNCHER_TOP: &[&str] = &["backup", "tlloader"];

fn tlauncher_leftover(source: &Path) -> impl Fn(&str) -> bool {
    let theirs = ["TlauncherProfiles.json", "TLauncherAdditional.json"].iter().any(|n| source.join(n).is_file());
    let own = source.file_name().map(|n| n.to_string_lossy().to_ascii_lowercase()).unwrap_or_default();
    let start: String = own.chars().take(12).collect();
    move |name: &str| {
        let version_file = [".jar", ".json"].iter().any(|x| name.strip_suffix(x) == Some(own.as_str()));
        theirs && (version_file || TLAUNCHER_TOP.contains(&name) || name.ends_with(".zip") && name.starts_with(&start) || name.starts_with("tempoptifinestore") || name.starts_with("worlds-"))
    }
}

fn millida_leftover(name: &str, top: bool, in_mods: bool) -> bool {
    let own_mod = name.starts_with("millida-mod-") || name.contains("-millida-mod-") || name.contains("_millida-mod-");
    top && (name == "millida" || name.starts_with("millida-")) || in_mods && own_mod
}

const ONCE_TOP: &[&str] = &["screenshots", "replay_recordings", "replay_videos"];

static RUNNING: Mutex<Option<CancelToken>> = Mutex::new(None);

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportOutcome {
    pub id: String,
    pub name: String,
    pub row_id: Option<String>,
    pub error: Option<String>,
    pub planted: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportReport {
    pub outcomes: Vec<ImportOutcome>,
    pub cancelled: bool,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct ImportProgress<'a> {
    id: &'a str,
    index: usize,
    total: usize,
    stage: &'a str,
    done: u64,
    size: u64,
}

struct RunGuard;

impl RunGuard {
    fn start() -> Result<(Self, CancelToken), String> {
        let mut slot = RUNNING.lock().unwrap_or_else(|e| e.into_inner());
        if slot.is_some() {
            return Err("Перенос уже идёт".into());
        }
        let token = CancelToken::default();
        *slot = Some(token.clone());
        Ok((Self, token))
    }
}

impl Drop for RunGuard {
    fn drop(&mut self) {
        *RUNNING.lock().unwrap_or_else(|e| e.into_inner()) = None;
    }
}

pub fn cancel() {
    if let Some(token) = RUNNING.lock().unwrap_or_else(|e| e.into_inner()).as_ref() {
        token.cancel();
        jobs::cancel_all(jobs::Kind::Import);
    }
}

pub(super) fn plan(source: &Path, target: &Path, share: Option<Share>, again: bool, token: &CancelToken) -> Result<CopyPlan, String> {
    let root = source.to_path_buf();
    let mods = source.join("mods");
    let saves = source.join("saves");
    let guard: Vec<PathBuf> = home::load_home()
        .ok()
        .and_then(|h| paths::resolve_minecraft_data_root(h.minecraft_directory.as_deref()).ok())
        .map(|root| vec![root.join("home"), root.join("versions"), root.join("libraries")])
        .unwrap_or_default();
    let target_dir = target.to_path_buf();
    let leftover = tlauncher_leftover(source);
    let skip = move |p: &Path| {
        let name = p.file_name().map(|n| n.to_string_lossy().to_ascii_lowercase()).unwrap_or_default();
        if name.ends_with(".part") {
            return true;
        }
        let top = p.parent().is_some_and(|parent| parent == root);
        if millida_leftover(&name, top, p.parent() == Some(mods.as_path())) {
            return true;
        }
        if top && (SKIP_TOP.contains(&name.as_str()) || name.starts_with("launcher_") || name.starts_with("tlauncher") || name.ends_with(".log") || leftover(&name)) {
            return true;
        }
        if let Some(share) = &share {
            let real = p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
            let parent = p.parent();
            let foreign = (parent == Some(mods.as_path()) && !share.has_mod(&real)) || (parent == Some(saves.as_path()) && !share.worlds.contains(&real));
            if foreign || top && (name == "home" || again && ONCE_TOP.contains(&name.as_str())) {
                return true;
            }
        }
        p.is_dir() && (same_dir(p, &target_dir) || guard.iter().any(|g| same_dir(p, g)))
    };
    let mut plan = CopyPlan::new();
    plan.add_tree(source, target, &skip, token)?;
    Ok(plan)
}

struct Importer<'a> {
    app: &'a AppHandle,
    token: CancelToken,
    total: usize,
}

impl Importer<'_> {
    fn emit(&self, item: &FoundInstance, index: usize, stage: &str, done: u64, size: u64) {
        let _ = self.app.emit(EVENT, ImportProgress { id: &item.id, index, total: self.total, stage, done, size });
        let permille = done.saturating_mul(1000).checked_div(size).unwrap_or(0) as u32;
        let (key, variant) = match stage {
            "copy" => ("progress.importCopy", ProgressVariant::Determinate),
            _ => ("progress.importLoader", ProgressVariant::Indeterminate),
        };
        let params = serde_json::json!({ "name": item.name, "index": index + 1, "total": self.total });
        console_bus::emit_progress_with_variant(self.app, PHASE, permille, 1000, console_bus::tr(key, params), variant);
    }

    async fn import_one(&self, item: &FoundInstance, index: usize, again: bool) -> Result<(String, Vec<String>), String> {
        self.token.check()?;
        let vid = item
            .launch_id
            .clone()
            .ok_or_else(|| "Не понял, какая версия Minecraft у этой сборки".to_string())?;
        if !item.game_dir.is_dir() {
            return Err("Папка сборки пропала".into());
        }
        self.emit(item, index, "loader", 0, 0);
        let home = home::load_home()?;
        vanilla_install::ensure_vanilla_client(self.app, &vid, &home).await?;
        self.token.check()?;
        let (row_id, target) = instances::create_empty_copy(&vid, &item.name, None)?;
        let _row = jobs::hold(jobs::row_key(&row_id)).await?;
        let copied = self.copy(item, index, &target, again).await;
        if let Err(e) = copied {
            let _ = instances::delete_row(row_id);
            return Err(e);
        }
        let planted = if item.launcher == LauncherKind::Tlauncher { drop_planted(&item.game_dir, &target) } else { Vec::new() };
        super::write_marker(&target, item);
        Ok((row_id, planted))
    }

    async fn copy(&self, item: &FoundInstance, index: usize, target: &Path, again: bool) -> Result<(), String> {
        let plan = plan(&item.game_dir, target, item.share.clone(), again, &self.token)?;
        let size = plan.total_bytes();
        let app = self.app.clone();
        let token = self.token.clone();
        let item = item.clone();
        let total = self.total;
        jobs::blocking(move || {
            let importer = Importer { app: &app, token: token.clone(), total };
            plan.run(&token, |done, _| importer.emit(&item, index, "copy", done, size)).map(|_| ())
        })
        .await
    }
}

pub(super) fn settle(items: Vec<FoundInstance>, places: &Places) -> Vec<FoundInstance> {
    let (unsure, mut out): (Vec<_>, Vec<_>) = items.into_iter().partition(|i| !i.homes.is_empty());
    for item in unsure {
        let Some(place) = places.get(&item.id).filter(|p| item.homes.contains(p)) else {
            out.push(item);
            continue;
        };
        let host = out.iter_mut().find(|o| o.game_dir == item.game_dir && o.launch_id.as_ref() == Some(place) && o.share.is_some());
        match (host, &item.share) {
            (Some(host), Some(extra)) => {
                if let Some(share) = host.share.as_mut() {
                    share.absorb(extra);
                }
                host.also.push(item.id.clone());
            }
            _ => out.push(item.clone().placed(place)),
        }
    }
    out
}

pub async fn run(app: &AppHandle, ids: Vec<String>, places: Places) -> Result<ImportReport, String> {
    let items = settle(super::lookup(&ids), &places);
    if items.is_empty() {
        return Err("Не выбрано ни одной сборки".into());
    }
    let (_guard, token) = RunGuard::start()?;
    let importer = Importer { app, token: token.clone(), total: items.len() };
    let mut outcomes = Vec::new();
    let mut cancelled = false;
    let mut visited: HashSet<PathBuf> = HashSet::new();
    for (index, item) in items.iter().enumerate() {
        let result = importer.import_one(item, index, visited.contains(&item.game_dir)).await;
        if result.is_ok() {
            visited.insert(item.game_dir.clone());
        }
        let stopped = token.is_cancelled() || matches!(&result, Err(e) if e == CANCELLED);
        let (row_id, error, planted) = match result {
            Ok((row, planted)) => (Some(row), None, planted),
            Err(e) => (None, Some(e), Vec::new()),
        };
        outcomes.extend(item.also.iter().map(|id| ImportOutcome { id: id.clone(), name: item.name.clone(), row_id: row_id.clone(), error: None, planted: Vec::new() }));
        outcomes.push(ImportOutcome { id: item.id.clone(), name: item.name.clone(), row_id, error, planted });
        if stopped {
            cancelled = true;
            break;
        }
    }
    let ok = outcomes.iter().filter_map(|o| o.row_id.as_ref()).collect::<HashSet<_>>().len();
    let (key, variant) = match (cancelled, ok) {
        (true, _) => ("progress.importCancelled", ProgressVariant::Success),
        (false, 0) => ("progress.importFailed", ProgressVariant::Error),
        _ => ("progress.importDone", ProgressVariant::Success),
    };
    console_bus::emit_progress_with_variant(app, PHASE, 1, 1, console_bus::tr(key, serde_json::json!({ "count": ok })), variant);
    Ok(ImportReport { outcomes, cancelled })
}
