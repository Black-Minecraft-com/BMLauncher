use std::fs;
use std::path::{Path, PathBuf};

use rand::Rng;
use serde::{Deserialize, Serialize};

use crate::launcher::instances;

const FILE_NAME: &str = "blau-content-groups.json";
const NAME_MAX: usize = 40;
const GROUPS_MAX: usize = 100;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ContentGroup {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub collapsed: bool,
    #[serde(default)]
    pub paths: Vec<String>,
}

#[derive(Debug, Default, Serialize, Deserialize)]
struct Document {
    #[serde(default)]
    groups: Vec<ContentGroup>,
}

pub struct ContentGroupStore {
    file: PathBuf,
}

impl ContentGroupStore {
    pub fn for_row(row_id: &str) -> Result<Self, String> {
        let (_, game_dir) = instances::resolve_launch_target(row_id)?;
        Ok(Self::at(&game_dir))
    }

    fn at(game_dir: &Path) -> Self {
        Self { file: game_dir.join(FILE_NAME) }
    }

    pub fn load(&self) -> Vec<ContentGroup> {
        let Ok(raw) = fs::read_to_string(&self.file) else {
            return Vec::new();
        };
        serde_json::from_str::<Document>(&raw).map(|d| d.groups).unwrap_or_default()
    }

    pub fn save(&self, groups: Vec<ContentGroup>) -> Result<Vec<ContentGroup>, String> {
        let clean = Self::sanitize(groups)?;
        if clean.is_empty() {
            if self.file.exists() {
                fs::remove_file(&self.file).map_err(|e| e.to_string())?;
            }
            return Ok(clean);
        }
        let body = serde_json::to_vec_pretty(&Document { groups: clean.clone() }).map_err(|e| e.to_string())?;
        let tmp = self.file.with_extension("tmp.json");
        fs::write(&tmp, body).map_err(|e| e.to_string())?;
        fs::rename(&tmp, &self.file).map_err(|e| e.to_string())?;
        Ok(clean)
    }

    fn sanitize(groups: Vec<ContentGroup>) -> Result<Vec<ContentGroup>, String> {
        if groups.len() > GROUPS_MAX {
            return Err("Слишком много групп".into());
        }
        let mut taken = std::collections::HashSet::new();
        let mut out = Vec::new();
        for mut g in groups {
            let name = g.name.trim().to_string();
            if name.is_empty() || name.chars().count() > NAME_MAX {
                return Err(format!("Название группы: от 1 до {NAME_MAX} символов"));
            }
            if g.id.trim().is_empty() {
                g.id = Self::new_id();
            }
            g.name = name;
            g.paths.retain(|p| !p.contains("..") && taken.insert(p.clone()));
            out.push(g);
        }
        Ok(out)
    }

    fn new_id() -> String {
        let n: u64 = rand::thread_rng().gen();
        format!("k{:016x}", n)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("blau-groups-{tag}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn group(id: &str, name: &str, paths: &[&str]) -> ContentGroup {
        ContentGroup { id: id.into(), name: name.into(), collapsed: false, paths: paths.iter().map(|p| p.to_string()).collect() }
    }

    #[test]
    fn saved_groups_load_back_and_missing_file_is_empty() {
        let dir = temp_dir("roundtrip");
        let store = ContentGroupStore::at(&dir);
        assert!(store.load().is_empty());
        store.save(vec![group("g1", " Оптимизация ", &["mods/a.jar"])]).unwrap();
        let loaded = store.load();
        assert_eq!(loaded.len(), 1);
        assert_eq!(loaded[0].name, "Оптимизация");
        assert_eq!(loaded[0].paths, vec!["mods/a.jar".to_string()]);
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn saving_an_empty_list_removes_the_file() {
        let dir = temp_dir("empty");
        let store = ContentGroupStore::at(&dir);
        store.save(vec![group("g1", "A", &[])]).unwrap();
        assert!(dir.join(FILE_NAME).exists());
        store.save(Vec::new()).unwrap();
        assert!(!dir.join(FILE_NAME).exists());
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn bad_names_and_too_many_groups_are_refused() {
        assert!(ContentGroupStore::sanitize(vec![group("g", "  ", &[])]).is_err());
        assert!(ContentGroupStore::sanitize(vec![group("g", &"я".repeat(41), &[])]).is_err());
        let many: Vec<_> = (0..101).map(|i| group(&format!("g{i}"), "A", &[])).collect();
        assert!(ContentGroupStore::sanitize(many).is_err());
    }

    #[test]
    fn a_path_belongs_to_one_group_and_traversal_is_dropped() {
        let out = ContentGroupStore::sanitize(vec![
            group("g1", "A", &["mods/a.jar", "../evil.jar"]),
            group("g2", "B", &["mods/a.jar", "mods/b.jar"]),
        ])
        .unwrap();
        assert_eq!(out[0].paths, vec!["mods/a.jar".to_string()]);
        assert_eq!(out[1].paths, vec!["mods/b.jar".to_string()]);
    }

    #[test]
    fn a_group_without_id_gets_one() {
        let out = ContentGroupStore::sanitize(vec![group("", "A", &[])]).unwrap();
        assert!(out[0].id.starts_with('k') && out[0].id.len() > 4);
    }
}
