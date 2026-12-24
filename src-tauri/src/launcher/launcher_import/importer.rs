use std::path::{Path, PathBuf};
use std::sync::Mutex;

use serde::Serialize;
use tauri::{AppHandle, Emitter};

use super::found::FoundInstance;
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

static RUNNING: Mutex<Option<CancelToken>> = Mutex::new(None);

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportOutcome {
    pub id: String,
    pub name: String,
    pub row_id: Option<String>,
    pub error: Option<String>,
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

    fn plan(&self, source: &Path, target: &Path) -> Result<CopyPlan, String> {
        let root = source.to_path_buf();
        let guard: Vec<PathBuf> = home::load_home()
            .ok()
            .and_then(|h| paths::resolve_minecraft_data_root(h.minecraft_directory.as_deref()).ok())
            .map(|root| vec![root.join("home"), root.join("versions"), root.join("libraries")])
            .unwrap_or_default();
        let target_dir = target.to_path_buf();
        let skip = move |p: &Path| {
            let name = p.file_name().map(|n| n.to_string_lossy().to_ascii_lowercase()).unwrap_or_default();
            if name.ends_with(".part") {
                return true;
            }
            let top = p.parent().is_some_and(|parent| parent == root);
            if top && (SKIP_TOP.contains(&name.as_str()) || name.starts_with("launcher_") || name.ends_with(".log")) {
                return true;
            }
            p.is_dir() && (same_dir(p, &target_dir) || guard.iter().any(|g| same_dir(p, g)))
        };
        let mut plan = CopyPlan::new();
        plan.add_tree(source, target, &skip, &self.token)?;
        Ok(plan)
    }

    async fn import_one(&self, item: &FoundInstance, index: usize) -> Result<String, String> {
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
        let copied = self.copy(item, index, &target).await;
        if let Err(e) = copied {
            let _ = instances::delete_row(row_id);
            return Err(e);
        }
        super::write_marker(&target, item);
        Ok(row_id)
    }

    async fn copy(&self, item: &FoundInstance, index: usize, target: &Path) -> Result<(), String> {
        let plan = self.plan(&item.game_dir, target)?;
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

pub async fn run(app: &AppHandle, ids: Vec<String>) -> Result<ImportReport, String> {
    let items = super::lookup(&ids);
    if items.is_empty() {
        return Err("Не выбрано ни одной сборки".into());
    }
    let (_guard, token) = RunGuard::start()?;
    let importer = Importer { app, token: token.clone(), total: items.len() };
    let mut outcomes = Vec::new();
    let mut cancelled = false;
    for (index, item) in items.iter().enumerate() {
        let result = importer.import_one(item, index).await;
        let stopped = token.is_cancelled() || matches!(&result, Err(e) if e == CANCELLED);
        let (row_id, error) = match result {
            Ok(row) => (Some(row), None),
            Err(e) => (None, Some(e)),
        };
        outcomes.push(ImportOutcome { id: item.id.clone(), name: item.name.clone(), row_id, error });
        if stopped {
            cancelled = true;
            break;
        }
    }
    let ok = outcomes.iter().filter(|o| o.row_id.is_some()).count();
    let (key, variant) = match (cancelled, ok) {
        (true, _) => ("progress.importCancelled", ProgressVariant::Success),
        (false, 0) => ("progress.importFailed", ProgressVariant::Error),
        _ => ("progress.importDone", ProgressVariant::Success),
    };
    console_bus::emit_progress_with_variant(app, PHASE, 1, 1, console_bus::tr(key, serde_json::json!({ "count": ok })), variant);
    Ok(ImportReport { outcomes, cancelled })
}
