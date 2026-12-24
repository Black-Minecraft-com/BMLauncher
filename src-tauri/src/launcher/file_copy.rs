use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

pub const CANCELLED: &str = "Отменено";

const CHUNK: usize = 1 << 20;
const REPORT_EVERY: Duration = Duration::from_millis(150);

#[derive(Clone, Default)]
pub struct CancelToken(Arc<AtomicBool>);

impl CancelToken {
    pub fn cancel(&self) {
        self.0.store(true, Ordering::SeqCst);
    }

    pub fn is_cancelled(&self) -> bool {
        self.0.load(Ordering::SeqCst) || crate::launcher::jobs::cancelled()
    }

    pub fn check(&self) -> Result<(), String> {
        if self.is_cancelled() {
            Err(CANCELLED.into())
        } else {
            Ok(())
        }
    }
}

pub struct CopyPlan {
    items: Vec<(PathBuf, PathBuf)>,
    total_bytes: u64,
}

impl CopyPlan {
    pub fn new() -> Self {
        Self { items: Vec::new(), total_bytes: 0 }
    }

    pub fn total_bytes(&self) -> u64 {
        self.total_bytes
    }

    pub fn add_file(&mut self, src: &Path, dst: &Path) {
        let Ok(meta) = fs::symlink_metadata(src) else { return };
        if !meta.is_file() {
            return;
        }
        self.total_bytes += meta.len();
        self.items.push((src.to_path_buf(), dst.to_path_buf()));
    }

    pub fn add_tree(&mut self, src: &Path, dst: &Path, skip: &dyn Fn(&Path) -> bool, cancel: &CancelToken) -> Result<(), String> {
        cancel.check()?;
        let Ok(meta) = fs::symlink_metadata(src) else { return Ok(()) };
        if meta.is_file() {
            self.add_file(src, dst);
            return Ok(());
        }
        if !meta.is_dir() {
            return Ok(());
        }
        let Ok(entries) = fs::read_dir(src) else { return Ok(()) };
        for entry in entries.flatten() {
            let path = entry.path();
            if skip(&path) {
                continue;
            }
            self.add_tree(&path, &dst.join(entry.file_name()), skip, cancel)?;
        }
        Ok(())
    }

    pub fn run(self, cancel: &CancelToken, mut progress: impl FnMut(u64, u64)) -> Result<u32, String> {
        let total = self.total_bytes;
        let mut done = 0u64;
        let mut last = Instant::now() - REPORT_EVERY;
        let mut buf = vec![0u8; CHUNK];
        progress(0, total);
        for (src, dst) in &self.items {
            cancel.check()?;
            if let Some(parent) = dst.parent() {
                fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
            }
            copy_one(src, dst, &mut buf, cancel, |n| {
                done += n;
                if last.elapsed() >= REPORT_EVERY {
                    last = Instant::now();
                    progress(done, total);
                }
            })?;
        }
        progress(total, total);
        Ok(self.items.len() as u32)
    }
}

fn copy_one(src: &Path, dst: &Path, buf: &mut [u8], cancel: &CancelToken, mut on_bytes: impl FnMut(u64)) -> Result<(), String> {
    let mut input = fs::File::open(src).map_err(|e| format!("{}: {e}", src.display()))?;
    let tmp = dst.with_file_name(format!(
        ".{}.part",
        dst.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()
    ));
    let result = (|| {
        let mut output = fs::File::create(&tmp).map_err(|e| format!("{}: {e}", dst.display()))?;
        loop {
            cancel.check()?;
            let n = input.read(buf).map_err(|e| format!("{}: {e}", src.display()))?;
            if n == 0 {
                break;
            }
            output.write_all(&buf[..n]).map_err(|e| format!("{}: {e}", dst.display()))?;
            on_bytes(n as u64);
        }
        output.flush().map_err(|e| e.to_string())?;
        drop(output);
        if dst.exists() {
            fs::remove_file(dst).map_err(|e| format!("{}: {e}", dst.display()))?;
        }
        fs::rename(&tmp, dst).map_err(|e| format!("{}: {e}", dst.display()))
    })();
    if result.is_err() {
        let _ = fs::remove_file(&tmp);
    }
    result
}

pub fn free_name(dir: &Path, name: &str) -> String {
    if !dir.join(name).exists() {
        return name.to_string();
    }
    (2..)
        .map(|i| format!("{name} ({i})"))
        .find(|candidate| !dir.join(candidate).exists())
        .unwrap_or_else(|| name.to_string())
}

pub fn count_entries(dir: &Path, keep: impl Fn(&Path) -> bool) -> u32 {
    fs::read_dir(dir)
        .map(|it| it.flatten().filter(|e| keep(&e.path())).count() as u32)
        .unwrap_or(0)
}
