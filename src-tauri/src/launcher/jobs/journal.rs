use std::path::PathBuf;
use std::sync::Mutex;

use serde::{Deserialize, Serialize};

use super::task::Task;
use crate::launcher::{paths, whole_file};

const FAILS_MAX: u32 = 2;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Entry {
    pub(super) task: Task,
    #[serde(default)]
    pub(super) title: String,
    #[serde(default)]
    pub(super) paused: bool,
    #[serde(default)]
    fails: u32,
}

pub(super) struct Journal {
    path: Option<PathBuf>,
    entries: Vec<Entry>,
    left: Vec<Entry>,
}

impl Journal {
    pub(super) fn open(path: Option<PathBuf>) -> Self {
        let raw = path.as_ref().and_then(|p| std::fs::read(p).ok()).unwrap_or_default();
        let list: Vec<serde_json::Value> = serde_json::from_slice(&raw).unwrap_or_default();
        let entries: Vec<Entry> = list.into_iter().filter_map(|v| serde_json::from_value(v).ok()).collect();
        Self { path, left: entries.clone(), entries }
    }

    fn save(&self) {
        let Some(path) = &self.path else { return };
        if let Ok(raw) = serde_json::to_vec_pretty(&self.entries) {
            let _ = whole_file::write(path, &raw);
        }
    }

    pub(super) fn began(&mut self, task: &Task, title: &str, paused: bool) {
        self.left.retain(|e| e.task != *task);
        match self.entries.iter_mut().find(|e| e.task == *task) {
            Some(e) => e.paused = paused,
            None => self.entries.push(Entry { task: task.clone(), title: title.to_string(), paused, fails: 0 }),
        }
        self.save();
    }

    pub(super) fn paused(&mut self, task: &Task, on: bool) {
        self.entries.iter_mut().filter(|e| e.task == *task).for_each(|e| e.paused = on);
        self.save();
    }

    pub(super) fn ended(&mut self, task: &Task, failed: bool) {
        self.entries.iter_mut().filter(|e| e.task == *task).for_each(|e| {
            e.fails += 1;
            e.paused = false;
        });
        self.entries.retain(|e| e.task != *task || (failed && e.fails < FAILS_MAX));
        self.save();
    }

    pub(super) fn forget(&mut self, task: &Task) {
        self.entries.retain(|e| e.task != *task);
        self.save();
    }

    pub(super) fn take_left(&mut self) -> Vec<Entry> {
        std::mem::take(&mut self.left)
    }
}

static BOOK: Mutex<Option<Journal>> = Mutex::new(None);

fn book<T>(act: impl FnOnce(&mut Journal) -> T) -> T {
    let mut book = BOOK.lock().unwrap_or_else(|p| p.into_inner());
    act(book.get_or_insert_with(|| {
        let path = if cfg!(test) { None } else { paths::launcher_settings_dir().ok().map(|d| d.join("unfinished.json")) };
        Journal::open(path)
    }))
}

pub(super) fn began(task: &Task, title: &str, paused: bool) {
    book(|b| b.began(task, title, paused));
}

pub(super) fn paused(task: &Task, on: bool) {
    book(|b| b.paused(task, on));
}

pub(super) fn ended(task: &Task, failed: bool) {
    book(|b| b.ended(task, failed));
}

pub(super) fn forget(task: &Task) {
    book(|b| b.forget(task));
}

pub(super) fn take_left() -> Vec<Entry> {
    book(Journal::take_left)
}
