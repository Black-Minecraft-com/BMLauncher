use std::fs::{self, OpenOptions};
use std::io::{Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use crate::launcher::instances;

const MAX_NAME: usize = 200;
const STALE_AFTER: Duration = Duration::from_secs(24 * 60 * 60);
const SWEEP_DEPTH: usize = 8;

pub const PART_SUFFIX: &str = ".blau-part";

pub struct UploadChunk {
    pub row_id: String,
    pub dir: String,
    pub name: String,
    pub offset: u64,
    pub last: bool,
}

#[derive(Debug, serde::Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct UploadReply {
    pub name: String,
    pub done: bool,
}

pub fn clean_name(raw: &str) -> Result<String, String> {
    let name = raw.trim();
    let bad = name.is_empty()
        || name.len() > MAX_NAME
        || name == "."
        || name == ".."
        || name.ends_with(PART_SUFFIX)
        || name.chars().any(|c| matches!(c, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|') || c.is_control());
    if bad {
        return Err("Некорректное имя файла".into());
    }
    Ok(name.to_string())
}

pub fn decode_header(raw: &str) -> Result<String, String> {
    let bytes = raw.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            let hex = std::str::from_utf8(&bytes[i + 1..i + 3]).map_err(|e| e.to_string())?;
            out.push(u8::from_str_radix(hex, 16).map_err(|e| e.to_string())?);
            i += 3;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    String::from_utf8(out).map_err(|e| e.to_string())
}

pub fn unique_name(name: &str, taken: impl Fn(&str) -> bool) -> String {
    if !taken(name) {
        return name.to_string();
    }
    let (stem, ext) = match name.rfind('.') {
        Some(i) if i > 0 => (&name[..i], &name[i..]),
        _ => (name, ""),
    };
    (1..)
        .map(|n| format!("{stem} ({n}){ext}"))
        .find(|candidate| !taken(candidate))
        .unwrap_or_else(|| name.to_string())
}

fn part_of(dir: &Path, name: &str) -> PathBuf {
    dir.join(format!("{name}{PART_SUFFIX}"))
}

fn write_part(part: &Path, offset: u64, bytes: &[u8]) -> Result<(), String> {
    let mut file = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(offset == 0)
        .open(part)
        .map_err(|e| e.to_string())?;
    file.seek(SeekFrom::Start(offset)).map_err(|e| e.to_string())?;
    file.write_all(bytes).map_err(|e| e.to_string())
}

fn finish(dir: &Path, name: &str) -> Result<String, String> {
    let part = part_of(dir, name);
    OpenOptions::new()
        .write(true)
        .open(&part)
        .and_then(|f| f.sync_all())
        .map_err(|e| e.to_string())?;
    let final_name = unique_name(name, |n| dir.join(n).exists());
    fs::rename(&part, dir.join(&final_name)).map_err(|e| e.to_string())?;
    Ok(final_name)
}

pub fn receive(dir: &Path, name: &str, offset: u64, last: bool, bytes: &[u8]) -> Result<UploadReply, String> {
    let name = clean_name(name)?;
    let name = if offset == 0 { unique_name(&name, |n| dir.join(n).exists()) } else { name };
    let part = part_of(dir, &name);
    if let Err(e) = write_part(&part, offset, bytes) {
        let _ = fs::remove_file(&part);
        return Err(e);
    }
    if !last {
        return Ok(UploadReply { name, done: false });
    }
    match finish(dir, &name) {
        Ok(final_name) => Ok(UploadReply { name: final_name, done: true }),
        Err(e) => {
            let _ = fs::remove_file(&part);
            Err(e)
        }
    }
}

pub fn abort(dir: &Path, name: &str) {
    if let Ok(name) = clean_name(name) {
        let _ = fs::remove_file(part_of(dir, &name));
    }
}

fn dir_of(row_id: &str, dir: &str) -> Result<PathBuf, String> {
    let path = instances::browse_target_path(row_id.trim(), Some(dir))?;
    if !path.is_dir() {
        return Err("Не является папкой".into());
    }
    Ok(path)
}

pub fn sweep(dir: &Path, now: SystemTime, depth: usize) -> usize {
    let Ok(read) = fs::read_dir(dir) else {
        return 0;
    };
    let mut removed = 0;
    for entry in read.flatten() {
        let Ok(kind) = entry.file_type() else {
            continue;
        };
        let path = entry.path();
        if kind.is_dir() {
            if depth > 0 {
                removed += sweep(&path, now, depth - 1);
            }
            continue;
        }
        let is_part = kind.is_file() && entry.file_name().to_string_lossy().ends_with(PART_SUFFIX);
        let old = entry
            .metadata()
            .and_then(|m| m.modified())
            .ok()
            .and_then(|m| now.duration_since(m).ok())
            .is_some_and(|age| age > STALE_AFTER);
        if is_part && old && fs::remove_file(&path).is_ok() {
            removed += 1;
        }
    }
    removed
}

pub fn sweep_all() {
    let Ok(snapshot) = instances::library_snapshot() else {
        return;
    };
    let now = SystemTime::now();
    for row in snapshot.rows {
        if let Ok(dir) = instances::browse_target_path(&row.row_id, None) {
            sweep(&dir, now, SWEEP_DEPTH);
        }
    }
}

pub fn upload(chunk: &UploadChunk, bytes: &[u8]) -> Result<UploadReply, String> {
    receive(&dir_of(&chunk.row_id, &chunk.dir)?, &chunk.name, chunk.offset, chunk.last, bytes)
}

pub fn cancel(row_id: &str, dir: &str, name: &str) -> Result<(), String> {
    abort(&dir_of(row_id, dir)?, name);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("blau-upload-{tag}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn names_with_separators_dots_or_part_suffix_are_refused() {
        for bad in ["", "..", ".", "a/b", "a\\b", "c:x", "x|y", "q?", "a.blau-part"] {
            assert!(clean_name(bad).is_err(), "{bad}");
        }
        assert_eq!(clean_name("  options.txt ").unwrap(), "options.txt");
    }

    #[test]
    fn headers_decode_percent_encoding() {
        assert_eq!(decode_header("a%20b%D0%B0%2E").unwrap(), "a bа.");
        assert_eq!(decode_header("plain").unwrap(), "plain");
    }

    #[test]
    fn unique_names_count_up_and_keep_the_extension() {
        let taken = ["level.dat", "level (1).dat", "notes", ".env"];
        let has = |n: &str| taken.contains(&n);
        assert_eq!(unique_name("fresh.dat", has), "fresh.dat");
        assert_eq!(unique_name("level.dat", has), "level (2).dat");
        assert_eq!(unique_name("notes", has), "notes (1)");
        assert_eq!(unique_name(".env", has), ".env (1)");
    }

    #[test]
    fn chunks_assemble_into_a_new_file_only_on_the_last_one() {
        let dir = temp_dir("chunks");
        let first = receive(&dir, "a.bin", 0, false, b"abc").unwrap();
        assert_eq!(first, UploadReply { name: "a.bin".into(), done: false });
        assert!(!dir.join("a.bin").exists());
        assert!(dir.join("a.bin.blau-part").exists());
        let end = receive(&dir, "a.bin", 3, true, b"def").unwrap();
        assert_eq!(end, UploadReply { name: "a.bin".into(), done: true });
        assert_eq!(fs::read(dir.join("a.bin")).unwrap(), b"abcdef");
        assert!(!dir.join("a.bin.blau-part").exists());
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn an_existing_file_is_never_touched_the_upload_gets_a_new_name() {
        let dir = temp_dir("existing");
        fs::write(dir.join("level.dat"), b"old world").unwrap();
        let reply = receive(&dir, "level.dat", 0, true, b"new").unwrap();
        assert_eq!(reply.name, "level (1).dat");
        assert_eq!(fs::read(dir.join("level.dat")).unwrap(), b"old world");
        assert_eq!(fs::read(dir.join("level (1).dat")).unwrap(), b"new");
        let again = receive(&dir, "level.dat", 0, true, b"newer").unwrap();
        assert_eq!(again.name, "level (2).dat");
        assert_eq!(fs::read(dir.join("level.dat")).unwrap(), b"old world");
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn sweep_removes_only_old_part_files() {
        let dir = temp_dir("sweep");
        let nested = dir.join("saves").join("World");
        fs::create_dir_all(&nested).unwrap();
        fs::write(nested.join("level.dat.blau-part"), b"x").unwrap();
        fs::write(nested.join("level.dat"), b"keep").unwrap();
        fs::write(dir.join("old.txt"), b"keep").unwrap();
        assert_eq!(sweep(&dir, SystemTime::now(), 8), 0);
        let later = SystemTime::now() + Duration::from_secs(2 * 24 * 60 * 60);
        assert_eq!(sweep(&dir, later, 8), 1);
        assert!(!nested.join("level.dat.blau-part").exists());
        assert!(nested.join("level.dat").exists());
        assert!(dir.join("old.txt").exists());
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn an_interrupted_upload_leaves_no_target_and_abort_removes_the_part() {
        let dir = temp_dir("abort");
        fs::write(dir.join("a.bin"), b"keep").unwrap();
        let reply = receive(&dir, "a.bin", 0, false, b"partial").unwrap();
        assert_eq!(reply.name, "a (1).bin");
        assert_eq!(fs::read(dir.join("a.bin")).unwrap(), b"keep");
        assert!(!dir.join("a (1).bin").exists());
        abort(&dir, &reply.name);
        assert!(!dir.join("a (1).bin.blau-part").exists());
        let _ = fs::remove_dir_all(dir);
    }
}
