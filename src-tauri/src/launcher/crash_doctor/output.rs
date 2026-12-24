use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, SystemTime};

use crate::launcher::java_resolve::JavaSource;

const OUTPUT_LIMIT: usize = 4000;

#[derive(Clone, Default)]
pub struct GameOutput(Arc<Mutex<VecDeque<String>>>);

impl GameOutput {
    pub fn push(&self, line: &str) {
        if let Ok(mut q) = self.0.lock() {
            if q.len() >= OUTPUT_LIMIT {
                q.pop_front();
            }
            q.push_back(line.to_string());
        }
    }

    fn lines(&self) -> Vec<String> {
        self.0.lock().map(|q| q.iter().cloned().collect()).unwrap_or_default()
    }
}

pub struct CrashWatch {
    pub row_id: String,
    pub game_dir: PathBuf,
    pub output: GameOutput,
    pub readers: Vec<JoinHandle<()>>,
    pub started: SystemTime,
    pub hint_generation: u32,
    pub java_path: PathBuf,
    pub java_source: JavaSource,
    pub tweaked: bool,
}

pub(super) fn collect_lines(game_dir: &Path, output: &GameOutput, started: SystemTime, shared_dir: bool) -> (Vec<String>, bool) {
    let mut lines = output.lines();
    let since = started.checked_sub(Duration::from_secs(5)).unwrap_or(started);
    if shared_dir {
        return (lines, false);
    }
    if lines.len() < 50 {
        if let Some(text) = read_if_newer(&game_dir.join("logs").join("latest.log"), since) {
            lines.extend(text.lines().map(str::to_string));
        }
    }
    if let Some(hs) = newest_hs_err(game_dir, since) {
        if let Some(text) = read_if_newer(&hs, since) {
            lines.extend(text.lines().map(str::to_string));
        }
    }
    let mut has_report = false;
    if let Some(report) = newest_crash_report(&game_dir.join("crash-reports"), since) {
        if let Some(text) = read_if_newer(&report, since) {
            has_report = true;
            lines.extend(text.lines().map(str::to_string));
        }
    }
    (lines, has_report)
}

fn newest_hs_err(game_dir: &Path, since: SystemTime) -> Option<PathBuf> {
    std::fs::read_dir(game_dir)
        .ok()?
        .flatten()
        .filter(|e| e.file_name().to_string_lossy().starts_with("hs_err_pid"))
        .filter_map(|e| {
            let p = e.path();
            let m = modified(&p)?;
            (m >= since).then_some((m, p))
        })
        .max_by_key(|(m, _)| *m)
        .map(|(_, p)| p)
}

fn modified(p: &Path) -> Option<SystemTime> {
    std::fs::metadata(p).and_then(|m| m.modified()).ok()
}

fn read_if_newer(p: &Path, since: SystemTime) -> Option<String> {
    if modified(p)? < since {
        return None;
    }
    let bytes = std::fs::read(p).ok()?;
    let tail = if bytes.len() > 2_000_000 { &bytes[bytes.len() - 2_000_000..] } else { &bytes[..] };
    Some(String::from_utf8_lossy(tail).into_owned())
}

fn newest_crash_report(dir: &Path, since: SystemTime) -> Option<PathBuf> {
    std::fs::read_dir(dir)
        .ok()?
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "txt"))
        .filter_map(|p| modified(&p).map(|t| (t, p)))
        .filter(|(t, _)| *t >= since)
        .max_by_key(|(t, _)| *t)
        .map(|(_, p)| p)
}

pub(super) fn looks_crashed(lines: &[String], has_report: bool) -> bool {
    has_report
        || lines.iter().rev().take(400).any(|l| {
            l.contains("Exception in thread")
                || l.contains("Game crashed")
                || l.contains("Crash report saved")
                || l.contains("#@!@#")
        })
}
