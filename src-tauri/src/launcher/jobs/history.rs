use std::path::PathBuf;
use std::sync::Mutex;

use super::view::JobView;
use crate::launcher::{paths, whole_file};

const KEEP: usize = 60;

pub(super) struct History {
    path: Option<PathBuf>,
    past: Vec<JobView>,
}

impl History {
    pub(super) fn open(path: Option<PathBuf>, mut number: impl FnMut() -> u64) -> Self {
        let raw = path.as_ref().and_then(|p| std::fs::read(p).ok()).unwrap_or_default();
        let list: Vec<serde_json::Value> = serde_json::from_slice(&raw).unwrap_or_default();
        let past = list
            .into_iter()
            .filter_map(|v| serde_json::from_value::<JobView>(v).ok())
            .filter(|j| !j.state.live())
            .map(|j| JobView { id: number(), rev: 0, past: true, can_retry: false, ..j })
            .collect();
        Self { path, past }
    }

    pub(super) fn past(&self) -> Vec<JobView> {
        self.past.clone()
    }

    pub(super) fn forget(&mut self, id: Option<u64>) -> Vec<u64> {
        let (out, stay) = std::mem::take(&mut self.past).into_iter().partition(|j| id.is_none_or(|i| i == j.id));
        self.past = stay;
        let out: Vec<JobView> = out;
        out.into_iter().map(|j| j.id).collect()
    }

    pub(super) fn save(&mut self, now: &[JobView]) -> Vec<u64> {
        let extra = (self.past.len() + now.len()).saturating_sub(KEEP).min(self.past.len());
        let out = self.past.drain(..extra).map(|j| j.id).collect();
        if let Some(path) = &self.path {
            let all: Vec<&JobView> = self.past.iter().chain(now).collect();
            if let Ok(raw) = serde_json::to_vec(&all) {
                let _ = whole_file::write(path, &raw);
            }
        }
        out
    }
}

static BOOK: Mutex<Option<History>> = Mutex::new(None);

pub(super) fn book<T>(act: impl FnOnce(&mut History) -> T) -> T {
    let mut book = BOOK.lock().unwrap_or_else(|p| p.into_inner());
    act(book.get_or_insert_with(|| {
        let path = if cfg!(test) { None } else { paths::launcher_settings_dir().ok().map(|d| d.join("downloads.json")) };
        History::open(path, super::registry::fresh_id)
    }))
}
