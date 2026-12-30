use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicI64, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Mutex, MutexGuard};
use std::time::{Duration, Instant};

use tokio::sync::Notify;

use super::registry;
use super::task::Task;
use super::view::{JobState, JobView, Kind, Step, Trouble, TroubleView, Words};
use super::CANCELLED;
use crate::launcher::console_bus::{ProgressText, ProgressVariant};

const QUIET: Duration = Duration::from_millis(120);
const BETWEEN_FILES: i64 = 1500;
const CALM: i64 = 1200;
const STEPS: usize = 40;

pub(crate) struct Spec {
    pub kind: Kind,
    pub title: String,
    pub row: Option<String>,
    pub label: Option<String>,
    pub retry: Option<Task>,
    pub locks: Vec<String>,
}

impl Spec {
    pub(crate) fn new(kind: Kind, title: impl Into<String>) -> Self {
        Self { kind, title: title.into(), row: None, label: None, retry: None, locks: Vec::new() }
    }

    pub(crate) fn launch(row_id: &str) -> Self {
        let mut spec = Self::new(Kind::Launch, "").on_row(row_id);
        spec.title = spec.label.clone().unwrap_or_default();
        spec
    }

    pub(crate) fn about(mut self, row_id: &str) -> Self {
        self.label = Some(crate::launcher::instances::row_label(row_id));
        self.row = Some(row_id.to_string());
        self
    }

    pub(crate) fn on_row(mut self, row_id: &str) -> Self {
        self = self.about(row_id);
        self.locks.push(super::row_key(row_id));
        self
    }

    pub(crate) fn retry(mut self, task: Task) -> Self {
        self.retry = Some(task);
        self
    }
}

struct Card {
    title: String,
    row: Option<String>,
    label: Option<String>,
    phase: String,
    state: JobState,
    waiting: bool,
    stage: Option<ProgressText>,
    variant: ProgressVariant,
    done: u64,
    total: u64,
    base: i64,
    size_all: u64,
    trouble: Option<TroubleView>,
    sealed: bool,
    error: Option<String>,
    warn: Option<ProgressText>,
    extras: Vec<String>,
    file: Option<String>,
    finished_at: Option<i64>,
    breaks: u32,
    steps: Vec<(i64, ProgressText)>,
    sent_at: Option<Instant>,
    sent_bytes: u64,
    stale: bool,
    sent_signs: (bool, bool),
    rev: u64,
}

pub(crate) struct Job {
    pub(super) id: u64,
    pub(super) kind: Kind,
    pub(super) retry: Option<Task>,
    started_at: i64,
    cancel: AtomicBool,
    paused: AtomicBool,
    restored: AtomicBool,
    bell: Notify,
    bytes: AtomicU64,
    kept: AtomicI64,
    byte_at: AtomicI64,
    loading: AtomicUsize,
    loaded_at: AtomicI64,
    held: Mutex<HashSet<String>>,
    hopeless: Mutex<HashSet<String>>,
    leftovers: Mutex<HashSet<PathBuf>>,
    card: Mutex<Card>,
}

fn now_ms() -> i64 {
    chrono::Utc::now().timestamp_millis()
}

impl Job {
    pub(super) fn new(id: u64, spec: Spec) -> Self {
        Self {
            id,
            kind: spec.kind,
            retry: spec.retry,
            started_at: now_ms(),
            cancel: AtomicBool::new(false),
            paused: AtomicBool::new(false),
            restored: AtomicBool::new(false),
            bell: Notify::new(),
            bytes: AtomicU64::new(0),
            kept: AtomicI64::new(0),
            byte_at: AtomicI64::new(0),
            loading: AtomicUsize::new(0),
            loaded_at: AtomicI64::new(0),
            held: Mutex::new(HashSet::new()),
            hopeless: Mutex::new(HashSet::new()),
            leftovers: Mutex::new(HashSet::new()),
            card: Mutex::new(Card {
                title: spec.title,
                row: spec.row,
                label: spec.label,
                phase: String::new(),
                state: JobState::Queued,
                waiting: false,
                stage: None,
                variant: ProgressVariant::Indeterminate,
                done: 0,
                total: 0,
                base: 0,
                size_all: 0,
                trouble: None,
                sealed: false,
                error: None,
                warn: None,
                extras: Vec::new(),
                file: None,
                finished_at: None,
                breaks: 0,
                steps: Vec::new(),
                sent_at: None,
                sent_bytes: 0,
                stale: false,
                sent_signs: (false, false),
                rev: 0,
            }),
        }
    }

    fn card(&self) -> MutexGuard<'_, Card> {
        self.card.lock().unwrap_or_else(|p| p.into_inner())
    }

    fn held(&self) -> MutexGuard<'_, HashSet<String>> {
        self.held.lock().unwrap_or_else(|p| p.into_inner())
    }

    pub(super) fn holds(&self, key: &str) -> bool {
        self.held().contains(key)
    }

    pub(super) fn took(&self, key: &str) {
        self.held().insert(key.to_string());
    }

    pub(super) fn gave_back(&self, key: &str) {
        self.held().remove(key);
    }

    pub(crate) fn cancelled(&self) -> bool {
        self.cancel.load(Ordering::SeqCst)
    }

    async fn until(&self, ok: impl Fn(&Self) -> bool) {
        loop {
            let bell = self.bell.notified();
            tokio::pin!(bell);
            bell.as_mut().enable();
            if ok(self) {
                return;
            }
            bell.await;
        }
    }

    pub(super) async fn until_cancelled(&self) {
        self.until(Self::cancelled).await;
    }

    pub(super) async fn until_paused(&self) {
        self.until(Self::is_paused).await;
    }

    pub(super) async fn until_resumed(&self) {
        self.until(|j| !j.is_paused()).await;
    }

    pub(super) fn is_paused(&self) -> bool {
        self.paused.load(Ordering::SeqCst)
    }

    pub(super) fn restore(&self, paused: bool) {
        self.restored.store(true, Ordering::SeqCst);
        self.paused.store(paused, Ordering::SeqCst);
    }

    pub(super) fn pause(&self, on: bool) -> bool {
        {
            let mut c = self.card();
            if on == self.is_paused() || (on && !self.pausable(&c)) {
                return false;
            }
            c.trouble = None;
            self.paused.store(on, Ordering::SeqCst);
        }
        self.bell.notify_waiters();
        self.tell(true);
        true
    }

    fn pausable(&self, c: &Card) -> bool {
        let loads = self.loading.load(Ordering::SeqCst) > 0 || now_ms() - self.loaded_at.load(Ordering::Relaxed) < BETWEEN_FILES;
        self.kind != Kind::Launch && c.state == JobState::Running && !c.sealed && !c.waiting && loads
    }

    pub(super) fn load_begins(&self) {
        self.loading.fetch_add(1, Ordering::SeqCst);
    }

    pub(super) fn load_ends(&self) {
        self.loaded_at.store(now_ms(), Ordering::Relaxed);
        self.loading.fetch_sub(1, Ordering::SeqCst);
    }

    pub(crate) fn is(&self, kind: Kind) -> bool {
        self.kind == kind
    }

    pub(crate) fn gave_up_on(&self, host: &str) -> bool {
        self.hopeless.lock().unwrap_or_else(|p| p.into_inner()).contains(host)
    }

    pub(crate) fn give_up_on(&self, host: &str) {
        self.hopeless.lock().unwrap_or_else(|p| p.into_inner()).insert(host.to_string());
    }

    pub(crate) fn leaves(&self, path: &Path) {
        self.leftovers.lock().unwrap_or_else(|p| p.into_inner()).insert(path.to_path_buf());
    }

    pub(super) fn clean(&self) {
        for path in self.leftovers.lock().unwrap_or_else(|p| p.into_inner()).drain() {
            let _ = if path.is_dir() { std::fs::remove_dir_all(&path) } else { std::fs::remove_file(&path) };
        }
    }

    pub(crate) fn trouble(&self, kind: Trouble, tries: u32, wait: Duration) {
        {
            let mut c = self.card();
            c.breaks += 1;
            c.trouble = Some(TroubleView { kind, tries, next_at: now_ms() + wait.as_millis() as i64 });
        }
        self.tell(false);
    }

    fn trouble_now(&self, c: &Card) -> Option<TroubleView> {
        let quiet = now_ms() - self.byte_at.load(Ordering::Relaxed) > CALM;
        c.trouble.filter(|_| quiet && c.state == JobState::Running && !self.is_paused())
    }

    pub(super) fn ask_to_stop(&self) -> bool {
        {
            let mut c = self.card();
            if c.sealed || !matches!(c.state, JobState::Queued | JobState::Running) {
                return false;
            }
            self.cancel.store(true, Ordering::SeqCst);
            self.paused.store(false, Ordering::SeqCst);
            c.state = JobState::Stopping;
        }
        self.bell.notify_waiters();
        self.tell(true);
        true
    }

    pub(super) fn seal(&self) -> Result<(), String> {
        {
            let mut c = self.card();
            if self.cancelled() {
                return Err(CANCELLED.into());
            }
            c.sealed = true;
        }
        self.tell(true);
        Ok(())
    }

    pub(super) fn begin(&self) {
        {
            let mut c = self.card();
            if c.state == JobState::Queued {
                c.state = JobState::Running;
            }
        }
        self.tell(true);
    }

    pub(super) fn wait(&self, on: bool) {
        self.card().waiting = on;
        self.tell(true);
    }

    pub(crate) fn count(&self, n: u64) {
        self.bytes.fetch_add(n, Ordering::Relaxed);
        self.byte_at.store(now_ms(), Ordering::Relaxed);
    }

    pub(crate) fn had(&self, n: u64) {
        self.kept.fetch_add(n as i64, Ordering::Relaxed);
    }

    pub(crate) fn lost(&self, n: u64) {
        self.kept.fetch_sub(n as i64, Ordering::Relaxed);
    }

    fn gathered(&self) -> i64 {
        self.bytes.load(Ordering::Relaxed) as i64 + self.kept.load(Ordering::Relaxed)
    }

    pub(crate) fn sized(&self, total: u64) {
        let mut c = self.card();
        c.base = self.gathered();
        c.size_all = total;
    }

    pub(crate) fn name_it(&self, title: &str) {
        let mut c = self.card();
        if c.title.is_empty() {
            c.title = title.to_string();
        }
    }

    pub(crate) fn lies_at(&self, file: String) {
        self.card().file = Some(file);
    }

    pub(super) fn also(&self, name: &str) {
        {
            let mut c = self.card();
            if c.extras.iter().any(|n| n == name) {
                return;
            }
            c.extras.push(name.to_string());
        }
        self.tell(true);
    }

    pub(crate) fn belongs_to(&self, row_id: &str, label: &str) {
        {
            let mut c = self.card();
            c.row = Some(row_id.to_string());
            c.label = Some(label.to_string());
        }
        self.tell(true);
    }

    pub(crate) fn progress(&self, phase: &str, done: u64, total: u64, text: ProgressText, variant: ProgressVariant) {
        let turned = {
            let mut c = self.card();
            let turned = c.stage.as_ref().and_then(|s| s.key) != text.key;
            c.phase = phase.to_string();
            if variant == ProgressVariant::Error {
                c.warn = Some(text);
            } else {
                let same = |s: &ProgressText| s.key == text.key && (text.key.is_some() || s.text == text.text);
                match c.steps.iter().position(|(_, s)| same(s)) {
                    Some(at) => c.steps[at].1 = text.clone(),
                    None if c.steps.len() < STEPS => c.steps.push((now_ms(), text.clone())),
                    None => {}
                }
                c.stage = Some(text);
                c.variant = variant;
                c.done = done;
                c.total = total;
            }
            turned
        };
        self.tell(turned);
    }

    pub(super) fn finish(&self, error: Option<&str>) {
        {
            let mut c = self.card();
            c.state = match error {
                None => JobState::Done,
                Some(e) if self.cancelled() || e == CANCELLED => JobState::Cancelled,
                Some(_) => JobState::Failed,
            };
            c.waiting = false;
            c.trouble = None;
            c.size_all = 0;
            c.error = error.filter(|_| c.state == JobState::Failed).map(str::to_string);
            c.finished_at = Some(now_ms());
        }
        self.tell(true);
    }

    pub(super) fn state(&self) -> JobState {
        self.card().state
    }

    pub(super) fn view(&self) -> JobView {
        self.view_of(&self.card())
    }

    fn view_of(&self, c: &Card) -> JobView {
        let bytes = self.bytes.load(Ordering::Relaxed);
        let measured = c.size_all > 0 && c.variant == ProgressVariant::Determinate;
        let (done, total) = if measured { (((self.gathered() - c.base).max(0) as u64).min(c.size_all), c.size_all) } else { (c.done, c.total) };
        JobView {
            id: self.id,
            rev: c.rev,
            kind: self.kind,
            title: c.title.clone(),
            row_id: c.row.clone(),
            label: c.label.clone(),
            phase: c.phase.clone(),
            state: c.state,
            waiting: c.waiting,
            paused: self.is_paused() && c.state == JobState::Running,
            pausable: self.pausable(c),
            restored: self.restored.load(Ordering::Relaxed),
            trouble: self.trouble_now(c),
            stage: c.stage.as_ref().map(Words::from),
            variant: c.variant,
            done,
            total,
            bytes,
            size_all: c.size_all,
            cancelable: !c.sealed && matches!(c.state, JobState::Queued | JobState::Running),
            visible: !self.kind.only_while_loading() || bytes > 0,
            error: c.error.clone(),
            warn: c.warn.as_ref().map(Words::from),
            extras: c.extras.clone(),
            file: c.file.clone(),
            can_retry: self.retry.is_some() && c.state == JobState::Failed,
            started_at: self.started_at,
            finished_at: c.finished_at,
            breaks: c.breaks,
            steps: if c.state.live() { Vec::new() } else { c.steps.iter().map(|(at, s)| Step { at: *at, words: Words::from(s) }).collect() },
            past: false,
        }
    }

    fn tell(&self, now: bool) {
        let view = {
            let mut c = self.card();
            if !now && c.sent_at.is_some_and(|t| t.elapsed() < QUIET) {
                c.stale = true;
                return;
            }
            self.sent(&mut c)
        };
        registry::publish(&view);
    }

    fn sent(&self, c: &mut Card) -> JobView {
        c.rev += 1;
        let view = self.view_of(c);
        c.sent_at = Some(Instant::now());
        c.sent_bytes = view.bytes;
        c.sent_signs = (view.pausable, view.trouble.is_some());
        c.stale = false;
        view
    }

    pub(super) fn beat(&self) {
        let view = {
            let mut c = self.card();
            let moved = c.sent_bytes != self.bytes.load(Ordering::Relaxed) || c.sent_signs != (self.pausable(&c), self.trouble_now(&c).is_some());
            (c.state.live() && (c.stale || moved)).then(|| self.sent(&mut c))
        };
        if let Some(v) = view {
            registry::publish(&v);
        }
    }
}
