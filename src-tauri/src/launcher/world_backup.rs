use std::fs::File;
use std::io::{BufReader, BufWriter, Write};
use std::path::{Path, PathBuf};

use serde::Serialize;
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

const COPIES_DIR: &str = "world-copies";
const KEEP_COPIES: usize = 5;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WorldCopy {
    pub file: String,
    pub created: i64,
    pub size: u64,
}

pub struct WorldBackup {
    game_dir: PathBuf,
}

impl WorldBackup {
    pub fn new(game_dir: &Path) -> Self {
        Self { game_dir: game_dir.to_path_buf() }
    }

    fn saves_dir(&self) -> PathBuf {
        self.game_dir.join("saves")
    }

    pub fn has_worlds(&self) -> bool {
        std::fs::read_dir(self.saves_dir())
            .map(|mut it| it.any(|e| e.map(|e| e.path().is_dir()).unwrap_or(false)))
            .unwrap_or(false)
    }

    pub fn create(&self, from_version: &str) -> Result<Option<PathBuf>, String> {
        if !self.has_worlds() {
            return Ok(None);
        }
        let dir = self.game_dir.join("backups");
        std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        let stamp = chrono::Local::now().format("%Y-%m-%d_%H-%M-%S");
        let safe_version: String = from_version
            .chars()
            .map(|c| if c.is_ascii_alphanumeric() || c == '.' || c == '-' { c } else { '_' })
            .collect();
        let target = dir.join(format!("worlds-{stamp}-{safe_version}.zip"));
        let root = self.saves_dir();
        Self::write_zip(&target, &root, "saves/").map_err(|e| format!("Не удалось сохранить копию миров: {e}"))?;
        Ok(Some(target))
    }

    fn world_dir(&self, world: &str) -> Result<PathBuf, String> {
        let w = world.trim();
        let bad = w.is_empty() || w == "." || w == ".." || w.contains(['/', '\\']);
        if bad {
            return Err("Непонятное имя мира".into());
        }
        Ok(self.saves_dir().join(w))
    }

    fn copies_dir(&self, world: &str) -> Result<PathBuf, String> {
        self.world_dir(world)?;
        Ok(self.game_dir.join("backups").join(COPIES_DIR).join(world.trim()))
    }

    pub fn copy_world(&self, world: &str) -> Result<PathBuf, String> {
        let src = self.world_dir(world)?;
        if !src.join("level.dat").is_file() {
            return Err(format!("Мира «{}» нет", world.trim()));
        }
        let dir = self.copies_dir(world)?;
        std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        let stamp = chrono::Local::now().format("%Y-%m-%d_%H-%M-%S");
        let mut target = dir.join(format!("{stamp}.zip"));
        let mut n = 2;
        while target.exists() {
            target = dir.join(format!("{stamp}-{n}.zip"));
            n += 1;
        }
        Self::write_zip(&target, &src, "").map_err(|e| format!("Не удалось сохранить копию мира: {e}"))?;
        self.prune(world);
        Ok(target)
    }

    pub fn copies(&self, world: &str) -> Vec<WorldCopy> {
        let Ok(dir) = self.copies_dir(world) else {
            return Vec::new();
        };
        let mut out: Vec<WorldCopy> = std::fs::read_dir(dir)
            .into_iter()
            .flatten()
            .filter_map(Result::ok)
            .filter_map(|e| {
                let file = e.file_name().to_string_lossy().to_string();
                if !file.ends_with(".zip") {
                    return None;
                }
                let meta = e.metadata().ok()?;
                let created = meta
                    .modified()
                    .ok()
                    .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                    .map(|d| d.as_secs() as i64)
                    .unwrap_or(0);
                Some(WorldCopy { file, created, size: meta.len() })
            })
            .collect();
        out.sort_by(|a, b| b.file.cmp(&a.file));
        out
    }

    fn prune(&self, world: &str) {
        let Ok(dir) = self.copies_dir(world) else { return };
        for old in self.copies(world).into_iter().skip(KEEP_COPIES) {
            let _ = std::fs::remove_file(dir.join(old.file));
        }
    }

    pub fn restore(&self, world: &str, file: &str) -> Result<(), String> {
        let bad_file = file.is_empty() || file.contains(['/', '\\']) || !file.ends_with(".zip");
        if bad_file {
            return Err("Непонятная копия мира".into());
        }
        let zip_path = self.copies_dir(world)?.join(file);
        let target = self.world_dir(world)?;
        let staging = self.saves_dir().join(format!(".{}.restore", world.trim()));
        let _ = std::fs::remove_dir_all(&staging);
        if let Err(e) = Self::unpack(&zip_path, &staging) {
            let _ = std::fs::remove_dir_all(&staging);
            return Err(e);
        }
        if target.join("level.dat").is_file() {
            self.copy_world(world)?;
        }
        if target.exists() {
            std::fs::remove_dir_all(&target).map_err(|e| format!("Не получилось убрать текущий мир: {e}"))?;
        }
        std::fs::rename(&staging, &target).map_err(|e| format!("Не получилось вернуть мир: {e}"))
    }

    fn unpack(zip_path: &Path, dest: &Path) -> Result<(), String> {
        let broken = || "Копия мира повреждена".to_string();
        let file = File::open(zip_path).map_err(|_| "Такой копии мира больше нет".to_string())?;
        let mut zip = ZipArchive::new(BufReader::new(file)).map_err(|_| broken())?;
        for i in 0..zip.len() {
            let mut entry = zip.by_index(i).map_err(|_| broken())?;
            let Some(rel) = entry.enclosed_name() else { continue };
            let out = dest.join(rel);
            if entry.is_dir() {
                std::fs::create_dir_all(&out).map_err(|e| e.to_string())?;
                continue;
            }
            if let Some(parent) = out.parent() {
                std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
            }
            let mut target = File::create(&out).map_err(|e| e.to_string())?;
            std::io::copy(&mut entry, &mut target).map_err(|e| e.to_string())?;
        }
        if !dest.join("level.dat").is_file() {
            return Err(broken());
        }
        Ok(())
    }

    fn write_zip(target: &Path, root: &Path, prefix: &str) -> Result<(), String> {
        let tmp = target.with_extension("zip.part");
        let written = (|| {
            let file = File::create(&tmp).map_err(|e| e.to_string())?;
            let mut zip = ZipWriter::new(BufWriter::new(file));
            let options = SimpleFileOptions::default()
                .compression_method(CompressionMethod::Deflated)
                .large_file(true);
            Self::add_dir(&mut zip, root, root, prefix, options)?;
            let mut inner = zip.finish().map_err(|e| e.to_string())?;
            inner.flush().map_err(|e| e.to_string())
        })();
        if let Err(e) = written {
            let _ = std::fs::remove_file(&tmp);
            return Err(e);
        }
        std::fs::rename(&tmp, target).map_err(|e| e.to_string())
    }

    fn add_dir(
        zip: &mut ZipWriter<BufWriter<File>>,
        root: &Path,
        dir: &Path,
        prefix: &str,
        options: SimpleFileOptions,
    ) -> Result<(), String> {
        for entry in std::fs::read_dir(dir).map_err(|e| e.to_string())? {
            let entry = entry.map_err(|e| e.to_string())?;
            let path = entry.path();
            let rel = path
                .strip_prefix(root)
                .map_err(|e| e.to_string())?
                .to_string_lossy()
                .replace('\\', "/");
            let name = format!("{prefix}{rel}");
            let kind = entry.file_type().map_err(|e| e.to_string())?;
            if kind.is_dir() {
                zip.add_directory(format!("{name}/"), options).map_err(|e| e.to_string())?;
                Self::add_dir(zip, root, &path, prefix, options)?;
            } else if kind.is_file() {
                if rel.ends_with("session.lock") {
                    continue;
                }
                zip.start_file(name, options).map_err(|e| e.to_string())?;
                let mut src = File::open(&path).map_err(|e| e.to_string())?;
                std::io::copy(&mut src, zip).map_err(|e| e.to_string())?;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn copy_and_restore_world() {
        let game = std::env::temp_dir().join(format!("bm-world-copy-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&game);
        let world = game.join("saves").join("Мой мир");
        std::fs::create_dir_all(world.join("region")).unwrap();
        std::fs::write(world.join("level.dat"), b"v1").unwrap();
        std::fs::write(world.join("region").join("r.0.0.mca"), b"chunks").unwrap();
        let backup = WorldBackup::new(&game);
        backup.copy_world("Мой мир").unwrap();
        let first = backup.copies("Мой мир");
        assert_eq!(first.len(), 1);
        std::fs::write(world.join("level.dat"), b"v2").unwrap();
        backup.restore("Мой мир", &first[0].file).unwrap();
        assert_eq!(std::fs::read(world.join("level.dat")).unwrap(), b"v1");
        assert_eq!(std::fs::read(world.join("region").join("r.0.0.mca")).unwrap(), b"chunks");
        assert!(backup.restore("../x", "a.zip").is_err());
        let _ = std::fs::remove_dir_all(&game);
    }
}
