use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};

use crate::launcher::launcher_log;

use super::install::to_trash;
use super::manifest::{InstalledEntry, load_manifest, manifest_path, save_manifest};

static NEXT: AtomicU32 = AtomicU32::new(0);

pub(crate) struct Staged {
    pub(crate) key: String,
    pub(crate) path: PathBuf,
    pub(crate) entry: InstalledEntry,
    pub(crate) replaces: Vec<String>,
}

pub(crate) struct Staging {
    game_dir: PathBuf,
    dir: PathBuf,
    slots: u32,
    pub(crate) items: Vec<Staged>,
    pub(crate) enable: Vec<String>,
    pub(crate) twins: Vec<(String, String)>,
}

struct Moved {
    from: PathBuf,
    to: PathBuf,
}

#[derive(Default)]
struct Undo {
    moved: Vec<Moved>,
}

impl Undo {
    fn rename(&mut self, from: &Path, to: &Path) -> Result<(), String> {
        if let Some(parent) = to.parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        std::fs::rename(from, to).map_err(|e| format!("Не получилось переложить {}: {e}", from.display()))?;
        self.moved.push(Moved { from: from.to_path_buf(), to: to.to_path_buf() });
        Ok(())
    }

    fn roll_back(self) {
        for m in self.moved.into_iter().rev() {
            if let Err(e) = std::fs::rename(&m.to, &m.from) {
                launcher_log::append_line(&format!("Установка: не вернул {} на место, файл лежит в {}: {e}", m.from.display(), m.to.display()));
            }
        }
    }
}

impl Staging {
    pub(crate) fn open(game_dir: &Path) -> Result<Self, String> {
        let name = format!("install-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed));
        let dir = game_dir.join(".blau").join(name);
        std::fs::create_dir_all(dir.join("new")).map_err(|e| e.to_string())?;
        Ok(Self { game_dir: game_dir.to_path_buf(), dir, slots: 0, items: Vec::new(), enable: Vec::new(), twins: Vec::new() })
    }

    pub(crate) fn slot(&mut self, file_name: &str) -> Result<PathBuf, String> {
        self.slots += 1;
        let dir = self.dir.join("new").join(self.slots.to_string());
        std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        Ok(dir.join(file_name))
    }

    pub(crate) fn holds(&self, key: &str) -> bool {
        self.items.iter().any(|i| i.key == key) || self.enable.iter().any(|k| k == key) || self.twins.iter().any(|(k, _)| k == key)
    }

    pub(crate) fn commit(self) -> Result<Vec<String>, String> {
        let path = manifest_path(&self.game_dir);
        let before = std::fs::read(&path).ok();
        let mut undo = Undo::default();
        let mut old: Vec<PathBuf> = Vec::new();
        if let Err(e) = self.put_all(&mut undo, &mut old) {
            undo.roll_back();
            let restored = match &before {
                Some(raw) => std::fs::write(&path, raw),
                None if path.exists() => std::fs::remove_file(&path),
                None => Ok(()),
            };
            if let Err(e) = restored {
                launcher_log::append_line(&format!("Установка: не вернул список модов: {e}"));
            }
            return Err(e);
        }
        for file in &old {
            if let Err(e) = to_trash(file) {
                launcher_log::append_line(&format!("Установка: старый файл остался в {}: {e}", file.display()));
            }
        }
        Ok(self.items.iter().map(|i| i.key.clone()).collect())
    }

    fn put_all(&self, undo: &mut Undo, old: &mut Vec<PathBuf>) -> Result<(), String> {
        let mut manifest = load_manifest(&self.game_dir);
        for key in self.enable.iter().chain(self.twins.iter().map(|(k, _)| k)) {
            let twin = self.twins.iter().find(|(k, _)| k == key).map(|(_, f)| f);
            if let Some(file) = twin {
                manifest.projects.remove(key);
                manifest.aliases.insert(key.clone(), file.clone());
            }
            let Some(path) = manifest.dependency_file(key, &self.game_dir) else { continue };
            if let Some(on) = path.to_str().and_then(|p| p.strip_suffix(".disabled")) {
                undo.rename(&path, Path::new(on))?;
            }
        }
        for item in &self.items {
            let folder = self.game_dir.join(&item.entry.folder);
            let dest = folder.join(&item.entry.file_name);
            let mut leaving = vec![dest.clone()];
            leaving.extend(item.replaces.iter().map(|f| folder.join(f)));
            if let Some(entry) = manifest.projects.get(&item.key) {
                leaving.extend(entry.both_paths(&self.game_dir));
            }
            for path in leaving {
                if !path.is_file() {
                    continue;
                }
                let name = path.file_name().unwrap_or_default().to_os_string();
                let aside = self.dir.join("old").join(old.len().to_string()).join(name);
                undo.rename(&path, &aside)?;
                old.push(aside);
            }
            undo.rename(&item.path, &dest)?;
            for file in &item.replaces {
                manifest.forget_file(&item.entry.folder, file, Some(&item.key));
            }
            manifest.put(item.key.clone(), item.entry.clone());
        }
        save_manifest(&self.game_dir, &manifest)
    }
}

impl Drop for Staging {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(self.dir.join("new"));
        let old = self.dir.join("old");
        for slot in std::fs::read_dir(&old).into_iter().flatten().flatten() {
            let _ = std::fs::remove_dir(slot.path());
        }
        let _ = std::fs::remove_dir(&old);
        let _ = std::fs::remove_dir(&self.dir);
    }
}
