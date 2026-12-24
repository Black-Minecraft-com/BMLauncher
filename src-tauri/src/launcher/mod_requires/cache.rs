use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::UNIX_EPOCH;

use serde::{Deserialize, Serialize};

use crate::launcher::paths;

use super::jar::{ModJar, jar_info};
use super::model::JarInfo;

const FORMAT: &str = concat!("2/", env!("CARGO_PKG_VERSION"));

#[derive(Clone, Serialize, Deserialize)]
struct Seen {
    size: u64,
    modified: u64,
    info: JarInfo,
}

#[derive(Default, Serialize, Deserialize)]
pub(super) struct Shelf {
    format: String,
    jars: HashMap<String, Seen>,
}

static SHELF: Mutex<Option<Shelf>> = Mutex::new(None);

impl Shelf {
    fn path() -> Option<PathBuf> {
        if cfg!(test) {
            return None;
        }
        paths::launcher_cache_dir().ok().map(|d| d.join("mod-scan.json"))
    }

    fn load() -> Self {
        Self::path()
            .and_then(|p| std::fs::read(p).ok())
            .and_then(|raw| serde_json::from_slice::<Self>(&raw).ok())
            .filter(|s| s.format == FORMAT)
            .unwrap_or_else(|| Self { format: FORMAT.into(), jars: HashMap::new() })
    }

    fn save(&mut self) {
        self.jars.retain(|p, _| Path::new(p).is_file());
        let Some(path) = Self::path() else { return };
        let Ok(body) = serde_json::to_vec(self) else { return };
        let tmp = path.with_extension("part");
        if std::fs::write(&tmp, body).is_ok() {
            let _ = std::fs::rename(&tmp, &path);
        }
    }

    pub(super) fn scan(&mut self, mods: &Path, ending: &str, mut read: impl FnMut(&Path) -> JarInfo) -> (Vec<ModJar>, bool) {
        let Ok(rd) = std::fs::read_dir(mods) else {
            return (Vec::new(), false);
        };
        let mut names: Vec<String> = rd
            .flatten()
            .filter_map(|e| e.file_name().to_str().map(str::to_string))
            .filter(|n| n.to_ascii_lowercase().ends_with(ending))
            .collect();
        names.sort();
        let mut changed = false;
        let jars = names
            .into_iter()
            .map(|file| {
                let path = mods.join(&file);
                let key = path.to_string_lossy().into_owned();
                let stamp = stamp(&path);
                if let Some((size, modified)) = stamp {
                    if let Some(seen) = self.jars.get(&key).filter(|s| s.size == size && s.modified == modified) {
                        return ModJar { file, info: seen.info.clone() };
                    }
                }
                let info = read(&path);
                if let Some((size, modified)) = stamp {
                    self.jars.insert(key, Seen { size, modified, info: info.clone() });
                    changed = true;
                }
                ModJar { file, info }
            })
            .collect();
        (jars, changed)
    }
}

fn stamp(path: &Path) -> Option<(u64, u64)> {
    let meta = std::fs::metadata(path).ok()?;
    let modified = meta.modified().ok()?.duration_since(UNIX_EPOCH).ok()?.as_nanos();
    Some((meta.len(), u64::try_from(modified).ok()?))
}

fn look(game_dir: &Path, ending: &str) -> Vec<ModJar> {
    let mut guard = SHELF.lock().unwrap_or_else(|p| p.into_inner());
    let shelf = guard.get_or_insert_with(Shelf::load);
    let (jars, changed) = shelf.scan(&game_dir.join("mods"), ending, jar_info);
    if changed {
        shelf.save();
    }
    jars
}

pub(crate) fn scan(game_dir: &Path) -> Vec<ModJar> {
    look(game_dir, ".jar")
}

pub(super) fn scan_disabled(game_dir: &Path) -> Vec<ModJar> {
    look(game_dir, ".jar.disabled")
}
