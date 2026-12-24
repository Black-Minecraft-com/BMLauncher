use std::hash::{DefaultHasher, Hash, Hasher};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use flate2::read::MultiGzDecoder;

use crate::launcher::{game_log, paths};

const LAUNCHER: &str = "launcher";
const LIVE: &str = "live";
const LATEST: &str = "logs/latest.log";
const UNPACKED_MAX: u64 = 1 << 30;
const UNPACKED_KEEP: Duration = Duration::from_secs(3 * 24 * 60 * 60);
const GONE: &str = "Файла лога больше нет";

pub fn readable_file(row_id: &str, source: &str) -> Result<PathBuf, String> {
    let path = match source {
        LAUNCHER => paths::launcher_latest_log_path()?,
        LIVE => game_log::file_path(row_id, LATEST)?,
        rel => game_log::file_path(row_id, rel)?,
    };
    if !path.is_file() {
        return Err(GONE.into());
    }
    if !is_gz(&path) {
        return Ok(path);
    }
    let dir = paths::launcher_cache_dir()?.join("opened-logs");
    forget_old(&dir);
    unpack(&path, &dir, UNPACKED_MAX)
}

fn is_gz(path: &Path) -> bool {
    path.extension().is_some_and(|e| e.eq_ignore_ascii_case("gz"))
}

fn unpack(archive: &Path, dir: &Path, max: u64) -> Result<PathBuf, String> {
    let name = archive.file_stem().ok_or(GONE)?;
    let mut hasher = DefaultHasher::new();
    archive.hash(&mut hasher);
    let dir = dir.join(format!("{:016x}", hasher.finish()));
    let target = dir.join(name);
    let part = dir.join("unpacking.part");
    let done = std::fs::create_dir_all(&dir)
        .map_err(|e| e.to_string())
        .and_then(|()| copy_unpacked(archive, &part, max))
        .and_then(|()| std::fs::rename(&part, &target).map_err(|e| e.to_string()));
    if let Err(e) = done {
        let _ = std::fs::remove_file(&part);
        return Err(format!("Не получилось распаковать лог: {e}"));
    }
    Ok(target)
}

fn copy_unpacked(archive: &Path, part: &Path, max: u64) -> Result<(), String> {
    let input = std::fs::File::open(archive).map_err(|e| e.to_string())?;
    let mut output = std::io::BufWriter::new(std::fs::File::create(part).map_err(|e| e.to_string())?);
    let size = std::io::copy(&mut MultiGzDecoder::new(input).take(max + 1), &mut output).map_err(|e| e.to_string())?;
    if size > max {
        return Err("он слишком большой".into());
    }
    output.flush().map_err(|e| e.to_string())
}

fn forget_old(dir: &Path) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let old = entry
            .metadata()
            .and_then(|m| m.modified())
            .is_ok_and(|at| SystemTime::now().duration_since(at).is_ok_and(|age| age > UNPACKED_KEEP));
        if old {
            let _ = std::fs::remove_dir_all(entry.path());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::Scratch;
    use super::*;

    fn pack(path: &Path, text: &[u8]) {
        let mut gz = flate2::write::GzEncoder::new(std::fs::File::create(path).unwrap(), flate2::Compression::default());
        gz.write_all(text).unwrap();
        gz.finish().unwrap();
    }

    #[test]
    fn paths_outside_the_logs_are_refused() {
        for bad in ["", "options.txt", "logs", "logs/../options.txt", "logs\\..\\options.txt", "mods/a.jar", "logs/run.exe", "C:/Windows/win.ini", "../launcher"] {
            assert_eq!(readable_file("any-row", bad), Err("Этот файл не лог".into()), "{bad}");
        }
    }

    #[test]
    fn archive_is_unpacked_next_to_nothing_else() {
        let dir = Scratch::new("unpack");
        let archive = dir.path().join("2026-12-01-1.log.gz");
        pack(&archive, "привет\n".as_bytes());
        let out = unpack(&archive, &dir.path().join("out"), 1024).unwrap();
        assert_eq!(out.file_name().unwrap(), "2026-12-01-1.log");
        assert_eq!(std::fs::read_to_string(&out).unwrap(), "привет\n");
        assert_eq!(std::fs::read_dir(out.parent().unwrap()).unwrap().count(), 1);
        assert_eq!(unpack(&archive, &dir.path().join("out"), 1024).unwrap(), out);
    }

    #[test]
    fn same_names_from_two_builds_do_not_clash() {
        let dir = Scratch::new("clash");
        let archives = ["a", "b"].map(|build| {
            std::fs::create_dir_all(dir.path().join(build)).unwrap();
            let archive = dir.path().join(build).join("1.log.gz");
            pack(&archive, build.as_bytes());
            archive
        });
        let out = archives.map(|a| unpack(&a, &dir.path().join("out"), 1024).unwrap());
        assert_eq!(std::fs::read_to_string(&out[0]).unwrap(), "a");
        assert_eq!(std::fs::read_to_string(&out[1]).unwrap(), "b");
    }

    #[test]
    fn broken_and_huge_archives_leave_no_file() {
        let dir = Scratch::new("broken");
        let broken = dir.path().join("broken.log.gz");
        std::fs::write(&broken, b"not gzip").unwrap();
        let huge = dir.path().join("huge.log.gz");
        pack(&huge, &[b'a'; 2048]);
        for archive in [broken, huge] {
            let out = dir.path().join("out");
            assert!(unpack(&archive, &out, 1024).unwrap_err().starts_with("Не получилось распаковать лог"));
            for folder in std::fs::read_dir(&out).unwrap().flatten() {
                assert_eq!(std::fs::read_dir(folder.path()).unwrap().count(), 0);
            }
        }
    }
}
