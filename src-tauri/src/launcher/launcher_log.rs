use std::io::{BufReader, Write};
use std::path::Path;
use std::sync::{Mutex, Once};

use chrono::{Local, NaiveDateTime};
use flate2::write::GzEncoder;
use flate2::Compression;

use crate::launcher::paths;

const MAX_LATEST_BYTES: u64 = 8 * 1024 * 1024;
const KEEP_ARCHIVES: usize = 10;
const KEEP_ALWAYS: usize = 3;
const KEEP_DAYS: i64 = 7;
const MAX_ARCHIVE_BYTES: u64 = 64 * 1024 * 1024;

static LOG_MUTEX: Mutex<()> = Mutex::new(());
static SESSION_PREP: Once = Once::new();

fn migrate_flat_launcher_log_once() {
    static MIGRATE: Once = Once::new();
    MIGRATE.call_once(|| {
        let Ok(root) = paths::launcher_dir() else {
            return;
        };
        let Ok(logs) = paths::launcher_logs_dir() else {
            return;
        };
        let old = root.join("launcher.log");
        if !old.is_file() {
            return;
        }
        let dest = logs.join("imported-launcher-root.log");
        if dest.exists() {
            return;
        }
        let _ = std::fs::rename(&old, &dest);
    });
}

fn gzip_file_to_new_archive(src: &Path) -> Result<(), String> {
    let dir = src
        .parent()
        .ok_or_else(|| "log: нет каталога".to_string())?;
    let stamp = Local::now().format("%Y-%m-%d_%H-%M-%S");
    for n in 1u32..=9999u32 {
        let name = format!("{}-{}.log.gz", stamp, n);
        let dst = dir.join(name);
        if dst.exists() {
            continue;
        }
        let in_f = std::fs::File::open(src).map_err(|e| e.to_string())?;
        let mut reader = BufReader::new(in_f);
        let out_f = std::fs::File::create(&dst).map_err(|e| e.to_string())?;
        let mut enc = GzEncoder::new(out_f, Compression::default());
        std::io::copy(&mut reader, &mut enc).map_err(|e| e.to_string())?;
        enc.finish().map_err(|e| e.to_string())?;
        return Ok(());
    }
    Err("log: не удалось выбрать имя архива".into())
}

fn archive_previous_latest_if_nonempty() -> Result<(), String> {
    let latest = paths::launcher_latest_log_path()?;
    let _ = std::fs::create_dir_all(
        latest
            .parent()
            .ok_or_else(|| "log: нет родителя".to_string())?,
    );
    if !latest.exists() {
        return Ok(());
    }
    let len = std::fs::metadata(&latest).map(|m| m.len()).unwrap_or(0);
    if len == 0 {
        return Ok(());
    }
    gzip_file_to_new_archive(&latest)?;
    std::fs::remove_file(&latest).map_err(|e| e.to_string())?;
    Ok(())
}

fn archive_stamp(name: &str) -> Option<NaiveDateTime> {
    let rest = name.strip_suffix(".log.gz")?;
    if rest.len() < 21 || !rest.is_char_boundary(19) {
        return None;
    }
    let (stamp, tail) = rest.split_at(19);
    let n = tail.strip_prefix('-')?;
    if n.is_empty() || !n.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    NaiveDateTime::parse_from_str(stamp, "%Y-%m-%d_%H-%M-%S").ok()
}

fn prune_archives() {
    let Ok(dir) = paths::launcher_logs_dir() else {
        return;
    };
    let Ok(entries) = std::fs::read_dir(&dir) else {
        return;
    };
    let mut archives: Vec<(String, NaiveDateTime, u64, std::path::PathBuf)> = entries
        .flatten()
        .filter(|e| e.file_type().map(|t| t.is_file()).unwrap_or(false))
        .filter_map(|e| {
            let name = e.file_name().to_str()?.to_string();
            let when = archive_stamp(&name)?;
            let size = e.metadata().ok()?.len();
            Some((name, when, size, e.path()))
        })
        .collect();
    archives.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| b.0.cmp(&a.0)));
    let now = Local::now().naive_local();
    let mut total = 0u64;
    for (i, (_, when, size, path)) in archives.iter().enumerate() {
        total += size;
        if i < KEEP_ALWAYS {
            continue;
        }
        let old = (now - *when).num_days() >= KEEP_DAYS;
        if old || i >= KEEP_ARCHIVES || total > MAX_ARCHIVE_BYTES {
            if path.parent() == Some(dir.as_path()) {
                let _ = std::fs::remove_file(path);
            }
        }
    }
}

struct Open {
    file: std::fs::File,
    size: u64,
}

static OPEN: Mutex<Option<Open>> = Mutex::new(None);

fn open_latest() -> Option<Open> {
    let latest = paths::launcher_latest_log_path().ok()?;
    let file = std::fs::OpenOptions::new().create(true).append(true).open(&latest).ok()?;
    let size = file.metadata().map(|m| m.len()).unwrap_or(0);
    Some(Open { file, size })
}

fn rotate(slot: &mut Option<Open>) {
    *slot = None;
    let rotated = paths::launcher_latest_log_path().and_then(|latest| {
        gzip_file_to_new_archive(&latest)?;
        std::fs::remove_file(&latest).map_err(|e| e.to_string())
    });
    match rotated {
        Ok(()) => prune_archives(),
        Err(e) => write_stderr_fallback(&format!("[launcher_log] rotate: {e}")),
    }
}

pub fn append_line(message: &str) {
    SESSION_PREP.call_once(|| {
        migrate_flat_launcher_log_once();
        let _ = archive_previous_latest_if_nonempty();
        prune_archives();
    });

    let ts = Local::now().format("%Y-%m-%d %H:%M:%S%.3f").to_string();
    let mut chunk = String::with_capacity(message.len() + 32);
    for line in message.lines() {
        chunk.push('[');
        chunk.push_str(&ts);
        chunk.push_str("] ");
        chunk.push_str(line);
        chunk.push('\n');
    }
    if chunk.is_empty() {
        return;
    }

    let Ok(_guard) = LOG_MUTEX.lock() else {
        return;
    };
    let Ok(mut slot) = OPEN.lock() else {
        return;
    };
    if slot.is_none() {
        *slot = open_latest();
    }
    let Some(open) = slot.as_mut() else {
        return;
    };
    if open.file.write_all(chunk.as_bytes()).is_err() {
        *slot = None;
        return;
    }
    open.size += chunk.len() as u64;
    if open.size >= MAX_LATEST_BYTES {
        rotate(&mut slot);
    }
}

pub fn catch_panics() {
    static HOOK: Once = Once::new();
    HOOK.call_once(|| {
        let previous = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |info| {
            let thread = std::thread::current();
            let name = thread.name().unwrap_or("без имени");
            write_without_lock(&format!("Сбой лаунчера в потоке «{name}»: {info}"));
            previous(info);
        }));
    });
}

fn write_without_lock(message: &str) {
    let Ok(latest) = paths::launcher_latest_log_path() else {
        return;
    };
    let Ok(mut file) = std::fs::OpenOptions::new().create(true).append(true).open(&latest) else {
        return;
    };
    let ts = Local::now().format("%Y-%m-%d %H:%M:%S%.3f");
    for line in message.lines() {
        let _ = writeln!(file, "[{ts}] {line}");
    }
    let _ = file.flush();
}

fn write_stderr_fallback(msg: &str) {
    use std::io::stderr;
    let _ = writeln!(stderr(), "{msg}");
}
