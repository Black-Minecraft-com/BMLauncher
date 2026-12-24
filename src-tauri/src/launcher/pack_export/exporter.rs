use std::path::PathBuf;
use std::time::Duration;

use serde::Serialize;
use serde_json::json;
use tauri::AppHandle;

use super::hashes::FileHashes;
use super::job::ExportJob;
use super::loader::GameStack;
use super::lookup::Catalog;
use super::names;
use super::plan::{self, MrpackPlan, Prepared, ServerPlan};
use super::scan::Collector;
use super::settings::{ExportSettings, ExportTarget, ServerFormat};
use super::server_core;
use super::sink::{ExportSink, FolderSink, ZipSink};
use super::tree;
use crate::launcher::console_bus::{self, ProgressVariant};
use crate::launcher::content;
use crate::launcher::instances;
use crate::launcher::jobs;

const PHASE: &str = "export";
const ICON_LIMIT: usize = 4 * 1024 * 1024;
const ICON_TIMEOUT: Duration = Duration::from_secs(15);

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportOutcome {
    pub path: String,
    pub file_name: String,
    pub target: ExportTarget,
    pub linked: u32,
    pub embedded: u32,
    pub skipped: u32,
    pub mods: u32,
    pub client_only: u32,
    pub offline: bool,
    pub minecraft: String,
    pub loader: Option<String>,
    pub loader_version: Option<String>,
    pub core: bool,
    pub java: Option<u32>,
}

pub struct RowInfo {
    pub label: String,
    pub icon_url: Option<String>,
    pub version_id: String,
    pub game_dir: PathBuf,
}

impl RowInfo {
    pub fn resolve(row_id: &str) -> Result<Self, String> {
        let (version_id, game_dir) = instances::resolve_launch_target(row_id)?;
        let row = instances::library_snapshot()?.rows.into_iter().find(|r| r.row_id == row_id);
        let label = row.as_ref().map(|r| r.label.clone()).filter(|l| !l.trim().is_empty()).unwrap_or_else(|| version_id.clone());
        let icon_url = row.and_then(|r| r.icon_url).filter(|u| u.starts_with("https://"));
        Ok(Self { label, icon_url, version_id, game_dir })
    }

    pub fn default_selection(&self) -> Vec<String> {
        tree::build(&self.game_dir).into_iter().filter(|n| n.default_on).map(|n| n.path).collect()
    }
}

struct Reporter {
    app: AppHandle,
}

impl Reporter {
    fn busy(&self, key: &'static str, params: serde_json::Value) {
        console_bus::emit_progress_with_variant(&self.app, PHASE, 0, 1, console_bus::tr(key, params), ProgressVariant::Indeterminate);
    }

    fn step(&self, key: &'static str, done: u32, total: u32) {
        if done == total || done.is_multiple_of(16) {
            console_bus::emit_progress(&self.app, PHASE, done, total, console_bus::tr(key, json!({ "done": done, "total": total })));
        }
    }

    fn done(&self, file: &str) {
        console_bus::emit_progress_with_variant(&self.app, PHASE, 1, 1, console_bus::tr("progress.exportDone", json!({ "file": file })), ProgressVariant::Success);
    }
}

pub struct PackExporter {
    reporter: Reporter,
    row: RowInfo,
    stack: GameStack,
    settings: ExportSettings,
}

impl PackExporter {
    pub fn new(app: AppHandle, row_id: &str, settings: ExportSettings) -> Result<Self, String> {
        let row = RowInfo::resolve(row_id)?;
        let settings = settings.normalized(&row.label);
        let stack = GameStack::for_version(&row.version_id);
        Ok(Self { reporter: Reporter { app }, row, stack, settings })
    }

    pub async fn run(self) -> Result<ExportOutcome, String> {
        let job = ExportJob::start()?;
        let result = self.export().await;
        drop(job);
        result
    }

    async fn export(&self) -> Result<ExportOutcome, String> {
        self.settings.save(&self.row.game_dir);
        self.reporter.busy("progress.exportCollecting", json!({ "name": self.settings.name }));
        let deps = match self.settings.target {
            ExportTarget::Mrpack => Some(self.stack.dependencies()?),
            ExportTarget::Server => None,
        };
        let roots = match self.settings.target {
            ExportTarget::Mrpack => self.settings.selected.clone().unwrap_or_else(|| self.row.default_selection()),
            ExportTarget::Server => plan::SERVER_ROOTS.iter().map(|s| s.to_string()).collect(),
        };
        let (items, mut skipped) = self.collect(roots).await?;
        if items.is_empty() {
            return Err("Нечего выгружать — отметь хотя бы одну папку".into());
        }
        let sha1s: Vec<String> = items.iter().filter_map(|i| i.hashes.as_ref().map(|h| h.sha1.clone())).collect();
        self.reporter.busy("progress.exportLookup", json!({}));
        let catalog = Catalog::fetch(&sha1s).await;
        ExportJob::check()?;
        let out_dir = names::output_dir()?;
        let stem = names::file_stem(&self.settings.name, "modpack");
        let mut outcome = ExportOutcome {
            path: String::new(),
            file_name: String::new(),
            target: self.settings.target,
            linked: 0,
            embedded: 0,
            skipped: 0,
            mods: 0,
            client_only: 0,
            offline: !catalog.online,
            minecraft: self.stack.minecraft.clone(),
            loader: self.stack.loader.clone(),
            loader_version: self.stack.loader_version.clone(),
            core: false,
            java: None,
        };
        let dest = match deps {
            Some(deps) => {
                let icon = self.icon().await;
                let plan = MrpackPlan::build(items, &catalog);
                let index = plan.index(&self.settings.name, &self.settings.version, deps);
                outcome.linked = plan.linked.len() as u32;
                outcome.embedded = plan.embedded.len() as u32;
                let version_stem = names::file_stem(&format!("{stem} {}", self.settings.version), "modpack");
                let dest = names::unique_path(&out_dir, &version_stem, Some("mrpack"));
                let app = self.reporter.app.clone();
                let (path, lost) = jobs::blocking(move || {
                    let reporter = Reporter { app };
                    let mut sink: Box<dyn ExportSink> = Box::new(ZipSink::create(dest)?);
                    let lost = plan.write(sink.as_mut(), &index, icon.as_deref(), &mut |d, t| reporter.step("progress.exportWriting", d, t))?;
                    sink.finish().map(|p| (p, lost))
                })
                .await?;
                skipped += lost;
                path
            }
            None => {
                let plan = ServerPlan::build(items, &catalog);
                outcome.mods = plan.mods;
                outcome.client_only = plan.client_only;
                outcome.java = Some(server_core::java_major(&self.stack.minecraft));
                let core = self.server_core().await;
                ExportJob::check()?;
                outcome.core = core.is_some();
                let server_stem = format!("{stem}-server");
                let folder = self.settings.server_format == ServerFormat::Folder;
                let dest = names::unique_path(&out_dir, &server_stem, (!folder).then_some("zip"));
                let app = self.reporter.app.clone();
                let (path, lost) = jobs::blocking(move || {
                    let reporter = Reporter { app };
                    let mut sink: Box<dyn ExportSink> =
                        if folder { Box::new(FolderSink::create(dest)?) } else { Box::new(ZipSink::create(dest)?) };
                    let lost = plan.write(sink.as_mut(), core.as_ref(), &mut |d, t| reporter.step("progress.exportWriting", d, t))?;
                    sink.finish().map(|p| (p, lost))
                })
                .await?;
                skipped += lost;
                path
            }
        };
        outcome.skipped = skipped;
        outcome.file_name = dest.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        outcome.path = dest.to_string_lossy().into_owned();
        self.reporter.done(&outcome.file_name);
        Ok(outcome)
    }

    async fn server_core(&self) -> Option<server_core::ServerCore> {
        if !self.settings.wants_server_core() {
            return None;
        }
        self.reporter.busy("progress.exportCore", json!({}));
        match server_core::fetch(&self.stack).await {
            Ok(core) => Some(core),
            Err(e) => {
                console_bus::push(&self.reporter.app, format!("Ядро сервера не скачалось, выгружаю без него: {e}"));
                None
            }
        }
    }

    async fn collect(&self, roots: Vec<String>) -> Result<(Vec<Prepared>, u32), String> {
        let root = self.row.game_dir.clone();
        let app = self.reporter.app.clone();
        tokio::task::spawn_blocking(move || {
            let reporter = Reporter { app };
            let mut collector = Collector::new(&root);
            for r in &roots {
                collector.include(r)?;
            }
            let (files, mut skipped) = collector.finish();
            let total = files.iter().filter(|f| plan::is_candidate(f)).count() as u32;
            let mut done = 0;
            let mut items = Vec::with_capacity(files.len());
            for file in files {
                ExportJob::check()?;
                let hashes = if plan::is_candidate(&file) {
                    done += 1;
                    reporter.step("progress.exportHashing", done, total);
                    match FileHashes::of_file(&file.abs) {
                        Ok(h) => Some(h),
                        Err(_) => {
                            skipped += 1;
                            continue;
                        }
                    }
                } else {
                    None
                };
                items.push(Prepared { file, hashes });
            }
            Ok((items, skipped))
        })
        .await
        .map_err(|e| e.to_string())?
    }

    async fn icon(&self) -> Option<Vec<u8>> {
        if !self.settings.wants_icon() {
            return None;
        }
        let url = self.row.icon_url.as_deref()?;
        let client = content::http().ok()?;
        let fetch = async {
            let resp = client.get(url).send().await.ok()?.error_for_status().ok()?;
            let bytes = resp.bytes().await.ok()?;
            (bytes.len() <= ICON_LIMIT).then(|| bytes.to_vec())
        };
        tokio::time::timeout(ICON_TIMEOUT, fetch).await.ok().flatten()
    }
}
