use std::collections::HashSet;
use std::fs::{File, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::Duration;

use super::Sum;
use crate::launcher::jobs;
use crate::launcher::launcher_log;
use crate::launcher::paths;

const WORTH_KEEPING: u64 = if cfg!(test) { 1024 } else { 256 * 1024 };
const KEEP_FOR: Duration = Duration::from_secs(14 * 24 * 3600);

static BUSY: Mutex<Option<HashSet<PathBuf>>> = Mutex::new(None);

fn busy<T>(act: impl FnOnce(&mut HashSet<PathBuf>) -> T) -> T {
    act(BUSY.lock().unwrap_or_else(|p| p.into_inner()).get_or_insert_default())
}

pub(super) fn folder() -> Result<PathBuf, String> {
    if cfg!(test) {
        return Ok(std::env::temp_dir().join(format!("bm-haul-parts-{}", std::process::id())));
    }
    Ok(paths::launcher_cache_dir()?.join("parts"))
}

pub(super) struct Part {
    path: PathBuf,
    file: Option<File>,
}

impl Part {
    pub(super) fn of(sum: &Sum) -> Option<Self> {
        let path = folder().ok()?.join(format!("{}.part", sum.known()?));
        busy(|b| b.insert(path.clone())).then_some(Self { path, file: None })
    }

    pub(super) fn path(&self) -> &Path {
        &self.path
    }

    pub(super) fn saved(&self) -> Vec<u8> {
        std::fs::read(&self.path).unwrap_or_default()
    }

    pub(super) fn add(&mut self, whole: &[u8], fresh: usize, total: Option<u64>) {
        if self.file.is_none() {
            if total.unwrap_or(whole.len() as u64) < WORTH_KEEPING {
                return;
            }
            self.file = self.open(whole.len() - fresh);
            if self.file.is_none() {
                self.file = self.create(&whole[..whole.len() - fresh]);
            }
        }
        let tail = &whole[whole.len() - fresh..];
        if self.file.as_mut().is_some_and(|f| f.write_all(tail).is_err()) {
            launcher_log::append_line("Докачка: не смог записать недокачанный кусок на диск");
            self.forget();
        }
    }

    fn open(&self, len: usize) -> Option<File> {
        let same = std::fs::metadata(&self.path).is_ok_and(|m| m.len() == len as u64);
        same.then(|| OpenOptions::new().append(true).open(&self.path).ok()).flatten()
    }

    fn create(&self, head: &[u8]) -> Option<File> {
        std::fs::create_dir_all(self.path.parent()?).ok()?;
        let mut file = File::create(&self.path).ok()?;
        file.write_all(head).ok()?;
        if let Some(j) = jobs::current() {
            j.leaves(&self.path);
        }
        Some(file)
    }

    pub(super) fn forget(&mut self) {
        self.file = None;
        let _ = std::fs::remove_file(&self.path);
    }
}

impl Drop for Part {
    fn drop(&mut self) {
        busy(|b| b.remove(&self.path));
    }
}

pub(crate) fn sweep() {
    if let Ok(dir) = folder() {
        sweep_dir(&dir);
    }
}

pub(crate) fn sweep_dir(dir: &Path) {
    for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let old = entry.metadata().and_then(|m| m.modified()).ok().and_then(|t| t.elapsed().ok()).is_some_and(|age| age > KEEP_FOR);
        if !old {
            continue;
        }
        let path = entry.path();
        let _ = if path.is_dir() { std::fs::remove_dir_all(&path) } else { std::fs::remove_file(&path) };
    }
}
