use std::future::Future;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, Once, OnceLock};
use std::time::Duration;

use tauri::{AppHandle, Emitter};

use super::context::{current, within};
use super::job::{Job, Spec};
use super::history;
use super::journal;
use super::locks;
use super::task::Task;
use super::view::{JobState, JobView, Kind};
use crate::launcher::launcher_log;
use crate::launcher::window_keeper::WindowKeeper;

const KEEP_FINISHED: usize = 20;
const HEARTBEAT: Duration = Duration::from_millis(250);
const BROKEN: &str = "Работа прервалась";

static NEXT: AtomicU64 = AtomicU64::new(1);
static JOBS: Mutex<Vec<Arc<Job>>> = Mutex::new(Vec::new());
static APP: OnceLock<AppHandle> = OnceLock::new();
static BEATING: Once = Once::new();

tokio::task_local! {
    static RESTORED: bool;
}

fn jobs() -> MutexGuard<'static, Vec<Arc<Job>>> {
    JOBS.lock().unwrap_or_else(|p| p.into_inner())
}

pub(super) fn publish(view: &JobView) {
    if let Some(app) = APP.get() {
        let _ = app.emit("job-changed", view);
    }
}

fn gone(id: u64) {
    if let Some(app) = APP.get() {
        let _ = app.emit("job-removed", id);
    }
}

pub(super) fn fresh_id() -> u64 {
    NEXT.fetch_add(1, Ordering::Relaxed)
}

fn write_down() {
    let done: Vec<JobView> = jobs().iter().filter(|j| !j.state().live() && !j.kind.only_while_loading()).map(|j| j.view()).collect();
    history::book(|h| h.save(&done)).into_iter().for_each(gone);
}

fn drop_where(unwanted: impl Fn(&Job) -> bool) {
    let mut out = Vec::new();
    jobs().retain(|j| {
        let bad = unwanted(j);
        if bad {
            out.push(j.id);
        }
        !bad
    });
    out.into_iter().for_each(gone);
}

fn trim() {
    let extra: Vec<u64> = {
        let all = jobs();
        let finished: Vec<u64> = all.iter().filter(|j| !j.state().live()).map(|j| j.id).collect();
        finished[..finished.len().saturating_sub(KEEP_FINISHED)].to_vec()
    };
    if !extra.is_empty() {
        drop_where(|j| extra.contains(&j.id));
    }
}

fn start_heartbeat() {
    BEATING.call_once(|| {
        std::thread::spawn(|| loop {
            std::thread::sleep(HEARTBEAT);
            let live: Vec<Arc<Job>> = jobs().iter().filter(|j| j.state().live()).cloned().collect();
            live.iter().for_each(|j| j.beat());
        });
    });
}

struct Ending(Arc<Job>);

impl Ending {
    fn close(&self, error: Option<&str>) {
        self.0.finish(error);
        if let Some(task) = &self.0.retry {
            journal::ended(task, self.0.state() == JobState::Failed);
        }
        if self.0.state() == JobState::Cancelled {
            self.0.clean();
        }
        let keep = matches!(self.0.state(), JobState::Done | JobState::Failed) && !self.0.kind.only_while_loading();
        if keep {
            trim();
            write_down();
        } else {
            drop_where(|j| j.id == self.0.id);
        }
        if let Some(app) = APP.get().filter(|_| !unfinished()) {
            WindowKeeper::on_downloads_idle(app);
        }
    }
}

impl Drop for Ending {
    fn drop(&mut self) {
        if self.0.state().live() {
            self.close(Some(BROKEN));
        }
    }
}

pub(crate) async fn run<T>(app: &AppHandle, spec: Spec, work: impl Future<Output = Result<T, String>>) -> Result<T, String> {
    let _ = APP.set(app.clone());
    start_heartbeat();
    if current().is_none() {
        if let Some(task) = &spec.retry {
            journal::began(task, &spec.title, RESTORED.try_with(|p| *p).unwrap_or(false));
        }
    }
    run_here(spec, work).await
}

pub(super) async fn run_here<T>(mut spec: Spec, work: impl Future<Output = Result<T, String>>) -> Result<T, String> {
    if current().is_some() {
        return work.await;
    }
    let wanted = std::mem::take(&mut spec.locks);
    let job = Arc::new(Job::new(fresh_id(), spec));
    if let Ok(paused) = RESTORED.try_with(|p| *p) {
        job.restore(paused);
    }
    jobs().push(job.clone());
    publish(&job.view());
    let ending = Ending(job.clone());
    let out = within(job.clone(), async {
        let mut held = Vec::new();
        for key in wanted {
            held.push(locks::hold(key).await?);
        }
        if job.cancelled() {
            return Err(super::CANCELLED.to_string());
        }
        job.begin();
        work.await
    })
    .await;
    ending.close(out.as_ref().err().map(String::as_str));
    if job.state() == JobState::Cancelled {
        launcher_log::append_line(&format!("Отменено игроком: {}", job.view().title));
    }
    out
}

pub(super) fn list() -> Vec<JobView> {
    let mut all = history::book(|h| h.past());
    all.extend(jobs().iter().map(|j| j.view()));
    all
}

pub(super) async fn restored(paused: bool, work: impl Future<Output = Result<(), String>>) -> Result<(), String> {
    RESTORED.scope(paused, work).await
}

pub(super) fn pause(id: u64, on: bool) -> bool {
    let job = jobs().iter().find(|j| j.id == id).cloned();
    job.is_some_and(|j| set_pause(&j, on))
}

fn set_pause(job: &Job, on: bool) -> bool {
    let turned = job.pause(on);
    if let Some(task) = job.retry.as_ref().filter(|_| turned) {
        journal::paused(task, on);
    }
    turned
}

pub(super) fn wake_holder(key: &str) {
    let found = jobs().iter().find(|j| j.is_paused() && j.holds(key)).cloned();
    if let Some(job) = found {
        set_pause(&job, false);
        launcher_log::append_line(&format!("Снял с паузы «{}»: эти файлы понадобились для другого дела", job.view().title));
    }
}

pub(crate) fn unfinished() -> bool {
    jobs().iter().any(|j| j.state().live() && !j.is_paused() && !j.kind.only_while_loading())
}

pub(crate) fn guarded() -> bool {
    APP.get().is_some() && unfinished()
}

pub(super) fn cancel(id: u64) -> bool {
    let job = jobs().iter().find(|j| j.id == id).cloned();
    job.is_some_and(|j| j.ask_to_stop())
}

pub(crate) fn cancel_all(kind: Kind) {
    let found: Vec<Arc<Job>> = jobs().iter().filter(|j| j.kind == kind).cloned().collect();
    found.iter().for_each(|j| {
        j.ask_to_stop();
    });
}

pub(super) fn clear(id: Option<u64>) {
    let out: Vec<Arc<Job>> = jobs().iter().filter(|j| !j.state().live() && id.is_none_or(|i| i == j.id)).cloned().collect();
    out.iter().filter_map(|j| j.retry.as_ref()).for_each(journal::forget);
    drop_where(|j| !j.state().live() && id.is_none_or(|i| i == j.id));
    history::book(|h| h.forget(id)).into_iter().for_each(gone);
    write_down();
}

pub(super) fn take_retry(id: u64) -> Option<Task> {
    let job = jobs().iter().find(|j| j.id == id && !j.state().live()).cloned()?;
    let task = job.retry.clone()?;
    drop_where(|j| j.id == id);
    write_down();
    Some(task)
}
