use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use serde::Serialize;
use tauri::{AppHandle, Emitter};

use super::archive::{self, PackJob, Snapshot};
use super::config::{self, sent_key, Marks, Rules, Sent, Storage};
use super::naming::CopyName;
use super::remote::{Fault, Remote, RemoteFile, GONE, PART, SPOILED};
use super::transfer::{LocalFile, Meter, OnStep};
use super::{oauth, schedule, secrets};
use crate::launcher::file_copy::CancelToken;
use crate::launcher::{install_control, instances, launcher_log, paths};

const FIRST_CHECK: Duration = Duration::from_secs(90);
const CHECK_EVERY: Duration = Duration::from_secs(60);
const PROGRESS_EVENT: &str = "world-cloud-progress";
const CHANGED_EVENT: &str = "world-cloud-changed";
pub const BUSY: &str = "Копирование миров уже идёт — подожди или останови его";
const WORLD_OPEN: &str = "Мир сейчас открыт в игре — скопирую, когда она закроется";
const NO_TARGET: &str = "Сначала подключи хранилище и выбери его для этой сборки";
const NO_WORLDS: &str = "В этой сборке нечего копировать — миров нет или ни один не выбран";

static JOB: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());
static CURRENT: Mutex<Option<(Progress, CancelToken)>> = Mutex::new(None);

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Progress {
    pub row_id: String,
    pub phase: &'static str,
    pub world: String,
    pub storage: String,
    pub done: u64,
    pub total: u64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Failure {
    pub world: String,
    pub storage: String,
    pub error: String,
}

#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Report {
    pub copied: u32,
    pub unchanged: u32,
    pub removed: u32,
    pub failures: Vec<Failure>,
    pub waiting: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Why {
    Manual,
    Schedule,
    GameClosed,
}

struct Busy {
    app: AppHandle,
}

impl Busy {
    fn begin(app: &AppHandle, row_id: &str, phase: &'static str) -> (Self, CancelToken) {
        let cancel = CancelToken::default();
        let progress = Progress { row_id: row_id.into(), phase, world: String::new(), storage: String::new(), done: 0, total: 0 };
        *current() = Some((progress, cancel.clone()));
        let _ = app.emit(CHANGED_EVENT, row_id);
        (Self { app: app.clone() }, cancel)
    }
}

impl Drop for Busy {
    fn drop(&mut self) {
        let row = current().take().map(|(p, _)| p.row_id).unwrap_or_default();
        let _ = self.app.emit(CHANGED_EVENT, row);
    }
}

fn current() -> std::sync::MutexGuard<'static, Option<(Progress, CancelToken)>> {
    CURRENT.lock().unwrap_or_else(|e| e.into_inner())
}

pub fn progress() -> Option<Progress> {
    current().as_ref().map(|(p, _)| p.clone())
}

pub fn cancel() {
    if let Some((_, token)) = current().as_ref() {
        token.cancel();
    }
}

fn say(app: &AppHandle, phase: &'static str, world: &str, storage: &str, total: u64) -> OnStep {
    let (app, world, storage) = (app.clone(), world.to_string(), storage.to_string());
    let last = Mutex::new(None::<Instant>);
    let step = move |done: u64| {
        let mut last = last.lock().unwrap_or_else(|e| e.into_inner());
        if done < total && last.is_some_and(|t| t.elapsed() < Duration::from_millis(200)) {
            return;
        }
        *last = Some(Instant::now());
        let mut slot = current();
        if let Some((p, _)) = slot.as_mut() {
            *p = Progress { row_id: p.row_id.clone(), phase, world: world.clone(), storage: storage.clone(), done, total };
            let _ = app.emit(PROGRESS_EVENT, p.clone());
        }
    };
    step(0);
    Arc::new(step)
}

fn now() -> i64 {
    chrono::Utc::now().timestamp()
}

fn temp_dir() -> Result<PathBuf, String> {
    let base = if cfg!(test) { std::env::temp_dir() } else { paths::launcher_cache_dir()? };
    let dir = base.join("world-cloud");
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    Ok(dir)
}

struct TempFile(PathBuf);

impl TempFile {
    fn new() -> Result<Self, String> {
        Ok(Self(temp_dir()?.join(format!("{}.zip", config::new_id()))))
    }
}

impl Drop for TempFile {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

pub async fn connect(storage: &Storage) -> Result<Remote, Fault> {
    let secret = match storage.kind {
        config::Kind::Folder => Default::default(),
        kind if kind.is_cloud() => oauth::fresh(&storage.id, kind, secrets::get(&storage.id)?).await?,
        _ => secrets::get(&storage.id)?,
    };
    Remote::open(storage, &secret).await
}

pub async fn probe(remote: &mut Remote) -> Result<(), Fault> {
    let temp = TempFile::new()?;
    std::fs::write(&temp.0, b"BM Launcher").map_err(|e| e.to_string())?;
    let file = archive::measure(&temp.0)?;
    let name = CopyName::new(&config::new_id(), "probe", "BM-Launcher", "check", now(), &file.sha256).file();
    let meter = Meter::new(CancelToken::default(), 0, Arc::new(|_| {}));
    remote.put(&name, &file, &meter).await?;
    let seen = remote.list().await?.into_iter().find(|f| f.name == name).ok_or_else(|| Fault::from(SPOILED))?;
    remote.delete(&seen.id).await
}

pub async fn deliver(remote: &mut Remote, name: &CopyName, file: &LocalFile, rules: &Rules, meter: &Meter) -> Result<u32, Fault> {
    let file_name = name.file();
    remote.put(&file_name, file, meter).await?;
    let removed = match tidy(remote, name, file.size, rules).await {
        Ok(n) => n,
        Err(e) => {
            launcher_log::append_line(&format!("Копии миров: старые копии убрать не вышло — {}", String::from(e)));
            0
        }
    };
    Ok(removed)
}

async fn tidy(remote: &mut Remote, fresh: &CopyName, size: u64, rules: &Rules) -> Result<u32, Fault> {
    let files = remote.list().await?;
    if !files.iter().any(|f| f.name == fresh.file() && f.size == size) {
        return Ok(0);
    }
    let names: Vec<String> = files.iter().map(|f| f.name.clone()).collect();
    let mut drop_names: HashSet<String> = schedule::stale(&names, fresh, rules, now()).into_iter().collect();
    let half_sent = names.iter().filter(|n| n.strip_suffix(PART).and_then(CopyName::parse).is_some_and(|p| p.same_source(fresh)));
    drop_names.extend(half_sent.cloned());
    let mut removed = 0;
    for f in files.iter().filter(|f| drop_names.contains(&f.name)) {
        remote.delete(&f.id).await?;
        removed += u32::from(!f.name.ends_with(PART));
    }
    Ok(removed)
}

struct Run<'a> {
    app: &'a AppHandle,
    row_id: &'a str,
    label: String,
    device: String,
    game_dir: PathBuf,
    rules: Rules,
    targets: Vec<Storage>,
    why: Why,
    cancel: CancelToken,
    report: Report,
}

impl Run<'_> {
    fn fail(&mut self, world: &str, storage: &str, error: String) {
        launcher_log::append_line(&format!("Копии миров: сборка {}, мир «{world}», хранилище «{storage}» — {error}", self.row_id));
        self.report.failures.push(Failure { world: world.into(), storage: storage.into(), error });
    }

    async fn stored(&mut self) -> Vec<(String, HashSet<String>)> {
        let mut out = Vec::new();
        for s in self.targets.clone() {
            let listed = match connect(&s).await {
                Ok(mut r) => r.list().await,
                Err(e) => Err(e),
            };
            match listed {
                Ok(files) => out.push((s.id.clone(), files.into_iter().map(|f| f.name).collect())),
                Err(e) => {
                    self.fail("", &s.name, e.into());
                    self.targets.retain(|t| t.id != s.id);
                }
            }
        }
        out
    }

    async fn worlds(&mut self, worlds: Vec<String>) -> Result<(), String> {
        let check = self.rules.skip_unchanged && self.why != Why::Manual;
        let stored = if check { self.stored().await } else { Vec::new() };
        let marks = config::marks(self.row_id);
        for world in worlds {
            self.cancel.check()?;
            let dir = self.game_dir.join("saves").join(&world);
            if archive::in_use(&dir) {
                self.report.waiting = true;
                if self.why == Why::Manual {
                    self.fail(&world, "", WORLD_OPEN.into());
                }
                continue;
            }
            let mut targets = self.targets.clone();
            if check {
                let print = match Snapshot::take(&dir, self.rules.skip_caches) {
                    Ok(s) => s.fingerprint(),
                    Err(e) => {
                        self.fail(&world, "", e);
                        continue;
                    }
                };
                let before = targets.len();
                targets.retain(|t| {
                    let known = marks.sent.get(&sent_key(&t.id, &world)).filter(|s| s.fingerprint == print);
                    !known.is_some_and(|s| stored.iter().any(|(id, names)| *id == t.id && names.contains(&s.name)))
                });
                self.report.unchanged += (before - targets.len()) as u32;
            }
            if !targets.is_empty() {
                self.world(&world, &dir, targets).await?;
            }
        }
        Ok(())
    }

    async fn world(&mut self, world: &str, dir: &Path, targets: Vec<Storage>) -> Result<(), String> {
        let temp = TempFile::new()?;
        let at = now();
        let packed = {
            let (dir, target, name, instance) = (dir.to_path_buf(), temp.0.clone(), world.to_string(), self.label.clone());
            let (rules, cancel, app) = (self.rules.clone(), self.cancel.clone(), self.app.clone());
            tokio::task::spawn_blocking(move || {
                let total = Snapshot::take(&dir, rules.skip_caches)?.bytes();
                let step = say(&app, "pack", &name, "", total);
                let job = PackJob {
                    world: &dir,
                    name: &name,
                    instance: &instance,
                    at,
                    compression: rules.compression,
                    skip_caches: rules.skip_caches,
                    cancel: &cancel,
                    step: &|done, _| step(done),
                };
                job.run(&target)
            })
            .await
            .map_err(|e| e.to_string())?
        };
        let (file, print) = match packed {
            Ok(p) => p,
            Err(e) => {
                self.cancel.check()?;
                self.report.waiting |= e == archive::CHANGED;
                self.fail(world, "", e);
                return Ok(());
            }
        };
        let name = CopyName::new(&self.device, self.row_id, &self.label, world, at, &file.sha256);
        for storage in targets {
            self.cancel.check()?;
            let step = say(self.app, "upload", world, &storage.name, file.size);
            let meter = Meter::new(self.cancel.clone(), self.rules.speed_limit_kb, step);
            let sent = match connect(&storage).await {
                Ok(mut remote) => deliver(&mut remote, &name, &file, &self.rules, &meter).await,
                Err(e) => Err(e),
            };
            match sent {
                Ok(removed) => {
                    self.report.copied += 1;
                    self.report.removed += removed;
                    let mark = Sent { fingerprint: print.clone(), name: name.file(), at };
                    config::change_marks(self.row_id, |m| {
                        m.sent.insert(sent_key(&storage.id, world), mark);
                    })?;
                }
                Err(e) => {
                    self.cancel.check()?;
                    self.fail(world, &storage.name, e.into());
                }
            }
        }
        Ok(())
    }
}

pub async fn run_row(app: &AppHandle, row_id: &str, why: Why, only: Option<Vec<String>>) -> Result<Report, String> {
    let _job = match why {
        Why::Manual => JOB.try_lock().map_err(|_| BUSY.to_string())?,
        _ => JOB.lock().await,
    };
    let book = config::book()?;
    let plan = book.plan(row_id);
    if !plan.enabled && why != Why::Manual {
        return Ok(Report::default());
    }
    let game_dir = instances::existing_game_dir(row_id).ok_or("Сборка не найдена")?;
    if let Err(e) = install_control::row_idle(row_id, "Копия миров") {
        if why == Why::Manual {
            return Err(e);
        }
        config::change_marks(row_id, |m| m.pending = true)?;
        return Ok(Report { waiting: true, ..Default::default() });
    }
    let targets = book.targets(row_id);
    let worlds: Vec<String> = archive::world_names(&game_dir)
        .into_iter()
        .filter(|w| only.as_ref().map_or_else(|| plan.wants_world(w), |o| o.contains(w)))
        .collect();
    if targets.is_empty() || worlds.is_empty() {
        config::change_marks(row_id, |m| m.pending = false)?;
        return match why {
            Why::Manual => Err(if targets.is_empty() { NO_TARGET } else { NO_WORLDS }.into()),
            _ => Ok(Report::default()),
        };
    }
    let (_busy, cancel) = Busy::begin(app, row_id, "prepare");
    config::change_marks(row_id, |m| m.pending = true)?;
    let label = instances::row_label(row_id);
    launcher_log::append_line(&format!("Копии миров: сборка {row_id}, миров {}, хранилищ {}", worlds.len(), targets.len()));
    let mut run = Run {
        app,
        row_id,
        label,
        device: book.device.clone(),
        game_dir,
        rules: book.rules_for(row_id),
        targets,
        why,
        cancel,
        report: Report::default(),
    };
    let out = run.worlds(worlds).await;
    let report = run.report;
    let error = out.as_ref().err().cloned().or_else(|| report.failures.first().map(|f| f.error.clone()));
    let at = now();
    config::change_marks(row_id, |m| close_marks(m, error, report.waiting, out.is_err(), at))?;
    out?;
    launcher_log::append_line(&format!(
        "Копии миров: сборка {row_id} — отправлено {}, без изменений {}, убрано старых {}, ошибок {}",
        report.copied,
        report.unchanged,
        report.removed,
        report.failures.len()
    ));
    Ok(report)
}

pub fn close_marks(m: &mut Marks, error: Option<String>, waiting: bool, stopped: bool, at: i64) {
    m.last_try = Some(at);
    if error.is_none() && !waiting {
        m.last_ok = Some(at);
    }
    m.pending = !stopped && (waiting || error.is_some());
    m.last_error = error;
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CopyDto {
    pub name: String,
    pub world: String,
    pub instance: String,
    pub at: i64,
    pub size: u64,
    pub this_row: bool,
    pub this_device: bool,
}

pub async fn copies(row_id: &str, storage_id: &str) -> Result<Vec<CopyDto>, String> {
    let book = config::book()?;
    let files = connect(&book.storage(storage_id)?).await?.list().await?;
    let row_key = super::naming::key(row_id);
    let known: Vec<(String, String)> = instances::existing_game_dir(row_id)
        .map(|d| archive::world_names(&d))
        .unwrap_or_default()
        .into_iter()
        .map(|w| (super::naming::key(&w), w))
        .collect();
    let mut out: Vec<CopyDto> = files
        .into_iter()
        .filter_map(|f| {
            let n = CopyName::parse(&f.name)?;
            let this_row = n.row_key == row_key;
            let local = known.iter().find(|(k, _)| this_row && *k == n.world_key).map(|(_, w)| w.clone());
            Some(CopyDto {
                world: local.unwrap_or(n.world_slug),
                instance: n.row_slug,
                at: n.at,
                size: f.size,
                this_row,
                this_device: n.device == book.device,
                name: f.name,
            })
        })
        .collect();
    out.sort_by_key(|c| std::cmp::Reverse(c.at));
    Ok(out)
}

async fn locate(remote: &mut Remote, name: &str) -> Result<RemoteFile, String> {
    CopyName::parse(name).ok_or("Непонятная копия мира")?;
    remote.list().await?.into_iter().find(|f| f.name == name).ok_or_else(|| GONE.to_string())
}

pub async fn fetch(remote: &mut Remote, name: &str, dest: &Path, meter: &Meter) -> Result<(), String> {
    let found = locate(remote, name).await?;
    remote.get(&found, dest, meter).await?;
    let path = dest.to_path_buf();
    let got = tokio::task::spawn_blocking(move || archive::measure(&path)).await.map_err(|e| e.to_string())??;
    match CopyName::parse(name) {
        Some(n) if got.sha256.starts_with(&n.sha) => Ok(()),
        _ => Err(archive::BROKEN.into()),
    }
}

pub async fn restore(app: &AppHandle, row_id: &str, storage_id: &str, name: &str, new_name: Option<String>) -> Result<String, String> {
    let _job = JOB.try_lock().map_err(|_| BUSY.to_string())?;
    let new_name = new_name.filter(|n| !n.trim().is_empty()).map(|n| archive::clean_world_name(&n)).transpose()?;
    let game_dir = instances::existing_game_dir(row_id).ok_or("Сборка не найдена")?;
    let storage = config::book()?.storage(storage_id)?;
    let (_busy, cancel) = Busy::begin(app, row_id, "download");
    let temp = TempFile::new()?;
    let mut remote = connect(&storage).await?;
    let size = locate(&mut remote, name).await?.size;
    crate::launcher::instance_backup::check_space(&temp_dir()?, size)?;
    let meter = Meter::new(cancel.clone(), 0, say(app, "download", "", &storage.name, size));
    fetch(&mut remote, name, &temp.0, &meter).await?;
    let _ = say(app, "unpack", "", "", 0);
    let (zip, saves) = (temp.0.clone(), game_dir.join("saves"));
    let made = tokio::task::spawn_blocking(move || {
        let wanted = match new_name {
            Some(n) => n,
            None => archive::read_meta(&zip)?.world,
        };
        archive::unpack(&zip, &saves, &wanted, &cancel)
    })
    .await
    .map_err(|e| e.to_string())??;
    launcher_log::append_line(&format!("Копии миров: сборка {row_id} — мир восстановлен как «{made}»"));
    Ok(made)
}

pub async fn delete_copy(storage_id: &str, name: &str) -> Result<(), String> {
    let _job = JOB.try_lock().map_err(|_| BUSY.to_string())?;
    let mut remote = connect(&config::book()?.storage(storage_id)?).await?;
    let found = locate(&mut remote, name).await?;
    Ok(remote.delete(&found.id).await?)
}

pub fn forget_row(row_id: &str) {
    if let Err(e) = config::forget(row_id) {
        launcher_log::append_line(&format!("Копии миров: настройки удалённой сборки {row_id} остались — {e}"));
    }
}

pub fn game_closed(app: &AppHandle, row_id: &str, wait: bool) {
    let Ok(book) = config::book() else { return };
    if !book.plan(row_id).enabled || !schedule::due_after_game(&book.rules_for(row_id), &config::marks(row_id), now()) {
        return;
    }
    let _ = config::change_marks(row_id, |m| {
        m.pending = true;
        m.last_error = None;
    });
    let (app, row) = (app.clone(), row_id.to_string());
    let work = async move {
        if let Err(e) = run_row(&app, &row, Why::GameClosed, None).await {
            launcher_log::append_line(&format!("Копии миров: сборка {row} — {e}"));
        }
    };
    if wait {
        tauri::async_runtime::block_on(work);
    } else {
        tauri::async_runtime::spawn(work);
    }
}

pub fn start(app: AppHandle) {
    if let Ok(dir) = temp_dir() {
        for old in std::fs::read_dir(dir).into_iter().flatten().flatten() {
            let _ = std::fs::remove_file(old.path());
        }
    }
    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(FIRST_CHECK).await;
        loop {
            if let Ok(book) = config::book() {
                for row in book.rows.iter().filter(|(_, p)| p.enabled).map(|(id, _)| id) {
                    let ready = install_control::row_idle_quiet(row) && instances::existing_game_dir(row).is_some();
                    if ready && schedule::due(&book.rules_for(row), &config::marks(row), now()) {
                        if let Err(e) = run_row(&app, row, Why::Schedule, None).await {
                            launcher_log::append_line(&format!("Копии миров: сборка {row} — {e}"));
                        }
                    }
                }
            }
            tokio::time::sleep(CHECK_EVERY).await;
        }
    });
}
