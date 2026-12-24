use std::fs::{self, File};
use std::io::{BufReader, BufWriter, Read, Write};
use std::path::{Component, Path, PathBuf};
use std::time::UNIX_EPOCH;

use md5::Md5;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

use super::config::{new_id, Compression};
use super::naming::hex;
use super::transfer::LocalFile;
use crate::launcher::file_copy::CancelToken;
use crate::launcher::instance_backup::check_space;

const META: &str = "bm-world.json";
const CACHES: [&str; 2] = ["DistantHorizons.sqlite", ".bobby"];
const DROPBOX_BLOCK: usize = 4 * 1024 * 1024;
pub const BROKEN: &str = "Копия мира повреждена";
pub const CHANGED: &str = "Мир изменился, пока я его копировал — попробую позже";

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Meta {
    pub world: String,
    pub instance: String,
    pub created: i64,
    pub files: u32,
    pub bytes: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Item {
    rel: String,
    dir: bool,
    size: u64,
    changed: u128,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Snapshot(Vec<Item>);

impl Snapshot {
    pub fn take(world: &Path, skip_caches: bool) -> Result<Self, String> {
        let mut items = Vec::new();
        walk(world, "", skip_caches, &mut items).map_err(|e| format!("Не удалось прочитать мир: {e}"))?;
        items.sort_by(|a, b| a.rel.cmp(&b.rel));
        Ok(Self(items))
    }

    pub fn bytes(&self) -> u64 {
        self.0.iter().map(|i| i.size).sum()
    }

    pub fn fingerprint(&self) -> String {
        let mut h = Sha256::new();
        for i in self.0.iter().filter(|i| !i.dir) {
            h.update(format!("{}\0{}\0{}\n", i.rel, i.size, i.changed));
        }
        hex(&h.finalize())
    }
}

fn walk(dir: &Path, prefix: &str, skip_caches: bool, out: &mut Vec<Item>) -> std::io::Result<()> {
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().to_string();
        if name == "session.lock" || (skip_caches && CACHES.iter().any(|c| name.starts_with(c))) {
            continue;
        }
        let rel = format!("{prefix}{name}");
        let kind = entry.file_type()?;
        if kind.is_dir() {
            out.push(Item { rel: rel.clone(), dir: true, size: 0, changed: 0 });
            walk(&entry.path(), &format!("{rel}/"), skip_caches, out)?;
        } else if kind.is_file() {
            let meta = fs::metadata(entry.path())?;
            let changed = meta.modified().ok().and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map_or(0, |d| d.as_nanos());
            out.push(Item { rel, dir: false, size: meta.len(), changed });
        }
    }
    Ok(())
}

pub fn world_names(game_dir: &Path) -> Vec<String> {
    let mut out: Vec<String> = fs::read_dir(game_dir.join("saves"))
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.path().join("level.dat").is_file())
        .map(|e| e.file_name().to_string_lossy().to_string())
        .filter(|n| !n.starts_with('.'))
        .collect();
    out.sort();
    out
}

#[cfg(windows)]
pub fn in_use(world: &Path) -> bool {
    let path = world.join("session.lock");
    let Ok(f) = File::options().read(true).write(true).open(&path) else {
        return path.is_file();
    };
    let free = f.try_lock().is_ok();
    if free {
        let _ = f.unlock();
    }
    !free
}

#[cfg(unix)]
pub fn in_use(world: &Path) -> bool {
    use std::os::fd::AsRawFd;
    let Ok(f) = File::options().read(true).write(true).open(world.join("session.lock")) else {
        return false;
    };
    let mut lock: libc::flock = unsafe { std::mem::zeroed() };
    lock.l_type = libc::F_WRLCK as libc::c_short;
    lock.l_whence = libc::SEEK_SET as libc::c_short;
    let asked = unsafe { libc::fcntl(f.as_raw_fd(), libc::F_GETLK, &mut lock) };
    asked == 0 && lock.l_type != libc::F_UNLCK as libc::c_short
}

pub struct PackJob<'a> {
    pub world: &'a Path,
    pub name: &'a str,
    pub instance: &'a str,
    pub at: i64,
    pub compression: Compression,
    pub skip_caches: bool,
    pub cancel: &'a CancelToken,
    pub step: &'a dyn Fn(u64, u64),
}

fn unsaved(e: impl std::fmt::Display) -> String {
    format!("Не удалось сохранить копию мира: {e}")
}

impl PackJob<'_> {
    pub fn run(&self, target: &Path) -> Result<(LocalFile, String), String> {
        let before = Snapshot::take(self.world, self.skip_caches)?;
        if let Some(dir) = target.parent() {
            fs::create_dir_all(dir).map_err(|e| e.to_string())?;
            check_space(dir, before.bytes())?;
        }
        let out = self.write(&before, target).and_then(|()| {
            if Snapshot::take(self.world, self.skip_caches)? != before || in_use(self.world) {
                return Err(CHANGED.into());
            }
            measure(target)
        });
        if out.is_err() {
            let _ = fs::remove_file(target);
        }
        Ok((out?, before.fingerprint()))
    }

    fn write(&self, snapshot: &Snapshot, target: &Path) -> Result<(), String> {
        let total = snapshot.bytes();
        let level = match self.compression {
            Compression::Fast => 1,
            Compression::Normal => 6,
            Compression::Max => 9,
        };
        let options = SimpleFileOptions::default()
            .compression_method(CompressionMethod::Deflated)
            .compression_level(Some(level))
            .large_file(true);
        let mut zip = ZipWriter::new(BufWriter::new(File::create(target).map_err(unsaved)?));
        let meta = Meta {
            world: self.name.to_string(),
            instance: self.instance.to_string(),
            created: self.at,
            files: snapshot.0.iter().filter(|i| !i.dir).count() as u32,
            bytes: total,
        };
        zip.start_file(META, options).map_err(unsaved)?;
        zip.write_all(&serde_json::to_vec(&meta).map_err(unsaved)?).map_err(unsaved)?;
        let mut done = 0u64;
        let mut buf = vec![0u8; 256 * 1024];
        for item in &snapshot.0 {
            self.cancel.check()?;
            let inner = format!("{}/{}", self.name, item.rel);
            if item.dir {
                zip.add_directory(format!("{inner}/"), options).map_err(unsaved)?;
                continue;
            }
            let mut src = File::open(self.world.join(&item.rel)).map_err(|e| match e.kind() {
                std::io::ErrorKind::NotFound => CHANGED.to_string(),
                _ => unsaved(e),
            })?;
            zip.start_file(inner, options).map_err(unsaved)?;
            loop {
                self.cancel.check()?;
                let n = src.read(&mut buf).map_err(unsaved)?;
                if n == 0 {
                    break;
                }
                zip.write_all(&buf[..n]).map_err(unsaved)?;
                done += n as u64;
                (self.step)(done, total);
            }
        }
        zip.finish().map_err(unsaved)?.flush().map_err(unsaved)
    }
}

pub fn measure(path: &Path) -> Result<LocalFile, String> {
    let mut src = File::open(path).map_err(|e| e.to_string())?;
    let (mut sha, mut md5, mut outer) = (Sha256::new(), Md5::new(), Sha256::new());
    let mut size = 0u64;
    let mut block = Vec::with_capacity(DROPBOX_BLOCK);
    loop {
        block.clear();
        let n = (&mut src).take(DROPBOX_BLOCK as u64).read_to_end(&mut block).map_err(|e| e.to_string())?;
        if n == 0 {
            break;
        }
        size += n as u64;
        sha.update(&block);
        md5.update(&block);
        outer.update(Sha256::digest(&block));
    }
    Ok(LocalFile {
        path: path.to_path_buf(),
        size,
        sha256: hex(&sha.finalize()),
        md5: hex(&md5.finalize()),
        dropbox: hex(&outer.finalize()),
    })
}

fn bad_part(part: &str) -> bool {
    if part.chars().any(|c| c.is_control() || c == '/' || c == '\\') {
        return true;
    }
    if !cfg!(windows) {
        return false;
    }
    let stem = part.split('.').next().unwrap_or("").trim().to_ascii_uppercase();
    let numbered = stem.len() == 4 && (stem.starts_with("COM") || stem.starts_with("LPT")) && stem.ends_with(|c: char| c.is_ascii_digit());
    numbered || matches!(stem.as_str(), "CON" | "PRN" | "AUX" | "NUL") || part.ends_with(['.', ' ']) || part.contains(['<', '>', ':', '"', '|', '?', '*'])
}

pub fn clean_world_name(raw: &str) -> Result<String, String> {
    let name = raw.trim();
    if name.is_empty() || name.starts_with('.') || name.chars().count() > 100 || bad_part(name) {
        return Err("Такое имя папки мира не подойдёт".into());
    }
    Ok(name.to_string())
}

fn safe_rel(name: &str, world: &str) -> Result<PathBuf, String> {
    let rel = name.strip_prefix(world).and_then(|r| r.strip_prefix('/')).ok_or(BROKEN)?;
    let path = PathBuf::from(rel);
    let fine = !rel.contains('\\') && path.components().all(|c| matches!(c, Component::Normal(p) if !bad_part(&p.to_string_lossy())));
    if fine { Ok(path) } else { Err(BROKEN.into()) }
}

fn open_zip(path: &Path) -> Result<ZipArchive<BufReader<File>>, String> {
    let file = File::open(path).map_err(|_| BROKEN.to_string())?;
    ZipArchive::new(BufReader::new(file)).map_err(|_| BROKEN.to_string())
}

pub fn read_meta(zip_path: &Path) -> Result<Meta, String> {
    let mut zip = open_zip(zip_path)?;
    let mut raw = Vec::new();
    zip.by_name(META).map_err(|_| BROKEN.to_string())?.take(64 * 1024).read_to_end(&mut raw).map_err(|_| BROKEN.to_string())?;
    serde_json::from_slice(&raw).map_err(|_| BROKEN.to_string())
}

pub fn unpack(zip_path: &Path, saves: &Path, name: &str, cancel: &CancelToken) -> Result<String, String> {
    let name = clean_world_name(name)?;
    let world = read_meta(zip_path)?.world;
    fs::create_dir_all(saves).map_err(|e| e.to_string())?;
    let staging = saves.join(format!(".bm-restore-{}", new_id()));
    let out = extract(zip_path, &staging, &world, cancel).and_then(|()| settle(&staging, saves, &name));
    if out.is_err() {
        let _ = fs::remove_dir_all(&staging);
    }
    out
}

fn settle(staging: &Path, saves: &Path, name: &str) -> Result<String, String> {
    let mut target = name.to_string();
    let mut n = 2;
    while saves.join(&target).symlink_metadata().is_ok() {
        target = format!("{name} ({n})");
        n += 1;
    }
    fs::rename(staging, saves.join(&target)).map_err(|e| format!("Не получилось вернуть мир: {e}"))?;
    Ok(target)
}

fn extract(zip_path: &Path, dest: &Path, world: &str, cancel: &CancelToken) -> Result<(), String> {
    let broken = || BROKEN.to_string();
    let mut zip = open_zip(zip_path)?;
    let mut need = 0u64;
    for i in 0..zip.len() {
        need = need.saturating_add(zip.by_index(i).map_err(|_| broken())?.size());
    }
    fs::create_dir_all(dest).map_err(|e| e.to_string())?;
    check_space(dest, need)?;
    let mut buf = vec![0u8; 256 * 1024];
    for i in 0..zip.len() {
        cancel.check()?;
        let mut entry = zip.by_index(i).map_err(|_| broken())?;
        let inner = entry.name().map_err(|_| broken())?.into_owned();
        if inner == META {
            continue;
        }
        if entry.is_symlink() {
            return Err(broken());
        }
        let out = dest.join(safe_rel(&inner, world)?);
        if entry.is_dir() {
            fs::create_dir_all(&out).map_err(|e| e.to_string())?;
            continue;
        }
        if let Some(parent) = out.parent() {
            fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let limit = entry.size();
        let mut written = 0u64;
        let mut target = File::options().write(true).create_new(true).open(&out).map_err(|e| e.to_string())?;
        loop {
            cancel.check()?;
            let n = entry.read(&mut buf).map_err(|_| broken())?;
            if n == 0 {
                break;
            }
            written += n as u64;
            if written > limit {
                return Err(broken());
            }
            target.write_all(&buf[..n]).map_err(|e| e.to_string())?;
        }
    }
    if dest.join("level.dat").is_file() { Ok(()) } else { Err(broken()) }
}
