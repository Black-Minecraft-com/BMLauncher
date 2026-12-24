use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::launcher::instances;

const FILE_NAME: &str = "blau-content-frozen.json";

#[derive(Debug, Default, Serialize, Deserialize)]
struct Document {
    #[serde(default)]
    paths: Vec<String>,
}

pub struct FrozenSet {
    file: PathBuf,
    paths: Vec<String>,
}

impl FrozenSet {
    pub fn for_row(row_id: &str) -> Result<Self, String> {
        let (_, game_dir) = instances::resolve_launch_target(row_id)?;
        Ok(Self::at(&game_dir))
    }

    pub fn at(game_dir: &Path) -> Self {
        let file = game_dir.join(FILE_NAME);
        let paths = fs::read_to_string(&file)
            .ok()
            .and_then(|raw| serde_json::from_str::<Document>(&raw).ok())
            .map(|d| d.paths)
            .unwrap_or_default();
        Self { file, paths }
    }

    pub fn key(rel: &str) -> String {
        rel.trim().replace('\\', "/").trim_end_matches(".disabled").to_string()
    }

    pub fn contains(&self, rel: &str) -> bool {
        let key = Self::key(rel);
        self.paths.iter().any(|p| *p == key)
    }

    pub fn set(&mut self, rel: &str, frozen: bool) -> Result<(), String> {
        let key = Self::key(rel);
        self.paths.retain(|p| *p != key);
        if frozen {
            self.paths.push(key);
        }
        self.save()
    }

    pub fn rename(&mut self, old_rel: &str, new_rel: &str) -> Result<(), String> {
        if !self.contains(old_rel) {
            return Ok(());
        }
        self.set(old_rel, false)?;
        self.set(new_rel, true)
    }

    fn save(&self) -> Result<(), String> {
        if self.paths.is_empty() {
            if self.file.exists() {
                fs::remove_file(&self.file).map_err(|e| e.to_string())?;
            }
            return Ok(());
        }
        let body = serde_json::to_vec_pretty(&Document { paths: self.paths.clone() }).map_err(|e| e.to_string())?;
        let tmp = self.file.with_extension("tmp.json");
        fs::write(&tmp, body).map_err(|e| e.to_string())?;
        fs::rename(&tmp, &self.file).map_err(|e| e.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("blau-freeze-{tag}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn key_ignores_disabled_suffix_and_backslashes() {
        assert_eq!(FrozenSet::key("mods\\a.jar.disabled"), "mods/a.jar");
        assert_eq!(FrozenSet::key(" mods/a.jar "), "mods/a.jar");
    }

    #[test]
    fn frozen_state_survives_a_reload_and_covers_the_disabled_name() {
        let dir = temp_dir("reload");
        let mut set = FrozenSet::at(&dir);
        set.set("mods/a.jar", true).unwrap();
        let again = FrozenSet::at(&dir);
        assert!(again.contains("mods/a.jar"));
        assert!(again.contains("mods/a.jar.disabled"));
        assert!(!again.contains("mods/b.jar"));
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn unfreezing_the_last_entry_removes_the_file() {
        let dir = temp_dir("remove");
        let mut set = FrozenSet::at(&dir);
        set.set("mods/a.jar", true).unwrap();
        assert!(dir.join(FILE_NAME).exists());
        set.set("mods/a.jar", false).unwrap();
        assert!(!dir.join(FILE_NAME).exists());
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn rename_moves_the_frozen_mark_and_ignores_unfrozen_files() {
        let dir = temp_dir("rename");
        let mut set = FrozenSet::at(&dir);
        set.rename("mods/x.jar", "mods/y.jar").unwrap();
        assert!(!set.contains("mods/y.jar"));
        set.set("mods/a.jar", true).unwrap();
        set.rename("mods/a.jar", "mods/b.jar").unwrap();
        let again = FrozenSet::at(&dir);
        assert!(again.contains("mods/b.jar"));
        assert!(!again.contains("mods/a.jar"));
        let _ = fs::remove_dir_all(dir);
    }
}
