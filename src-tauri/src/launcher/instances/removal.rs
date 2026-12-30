use std::fs;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

use crate::launcher::home;
use crate::launcher::official_vanilla;
use crate::launcher::paths;

use super::copies::copy_dest;
use super::manifest::{InstanceCopyRecord, InstancesManifest, open_manifest, save_manifest};

pub const FAVORITE_IS_KEPT: &str = "Эта сборка в избранном — сначала убери её оттуда";
pub const VERSION_IN_USE: &str = "Эту версию используют другие сборки — сначала удали их";

pub(super) fn inherited_parents(all: &[String], mc: Option<&str>) -> Option<HashSet<String>> {
    let mut out = HashSet::new();
    for v in all {
        let path = paths::version_json_path(v, mc).ok()?;
        let text = fs::read_to_string(path).ok()?;
        let json: serde_json::Value = serde_json::from_str(&text).ok()?;
        if let Some(p) = json.get("inheritsFrom").and_then(|x| x.as_str()) {
            out.insert(p.to_string());
        }
    }
    Some(out)
}

pub(super) fn version_in_use(rid: &str, all: &[String], man: &InstancesManifest, parents: Option<&HashSet<String>>) -> bool {
    let Some(parents) = parents else {
        return true;
    };
    let used = |c: &InstanceCopyRecord| {
        c.source_version_id == rid || official_vanilla::loader_base_game_id(&c.source_version_id) == Some(rid)
    };
    if man.copies.iter().any(used) || parents.contains(rid) {
        return true;
    }
    let set: HashSet<&str> = all.iter().map(String::as_str).collect();
    paths::installed_loader_leaf_for_base(rid, &set)
}

fn row_dirs(rid: &str, mc: Option<&str>, is_copy: bool) -> Result<Vec<PathBuf>, String> {
    if is_copy {
        return Ok(vec![copy_dest(mc, rid)?]);
    }
    let root = paths::resolve_minecraft_data_root(mc)?;
    let costume = format!("{rid}-fabric");
    let mut ids = vec![rid.to_string()];
    if paths::is_costume_version(&costume, mc) {
        ids.push(costume);
    }
    let all_paths = paths::MinecraftPaths::resolve(mc)?;
    Ok(ids.iter().flat_map(|id| [root.join("versions").join(id), all_paths.version_home_path(id)]).collect())
}

fn worlds_in(game: &Path) -> Result<usize, String> {
    let entries = match fs::read_dir(game.join("saves")) {
        Ok(entries) => entries,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(0),
        Err(e) => return Err(e.to_string()),
    };
    let mut count = 0;
    for entry in entries {
        let dir = entry.map_err(|e| e.to_string())?.path();
        if ["level.dat", "level.dat_old", "region"].iter().any(|name| dir.join(name).exists()) {
            count += 1;
        }
    }
    Ok(count)
}

pub fn world_counts(row_ids: &[String]) -> Result<HashMap<String, usize>, String> {
    let h = home::load_home()?;
    let mc = h.minecraft_directory.as_deref();
    let man = open_manifest()?;
    let mut out = HashMap::new();
    for id in row_ids {
        let rid = checked_id(id)?;
        let is_copy = man.copies.iter().any(|c| c.id == rid);
        let mut count = 0;
        for dir in row_dirs(rid, mc, is_copy)? {
            count += worlds_in(&dir)?;
        }
        out.insert(id.clone(), count);
    }
    Ok(out)
}

#[derive(Debug, PartialEq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NotDeleted {
    pub row_id: String,
    pub error: String,
}

pub fn delete_each(
    row_ids: Vec<String>,
    mut delete: impl FnMut(&str) -> Result<(), String>,
    mut ondone: impl FnMut(usize),
) -> Vec<NotDeleted> {
    let mut left = row_ids;
    let mut done = 0;
    loop {
        let before = left.len();
        let mut failed = Vec::new();
        for row_id in left {
            match delete(&row_id) {
                Ok(()) => {
                    done += 1;
                    ondone(done);
                }
                Err(error) => failed.push(NotDeleted { row_id, error }),
            }
        }
        let waits = failed.iter().any(|f| f.error == VERSION_IN_USE);
        if failed.len() == before || !waits {
            return failed;
        }
        left = failed.into_iter().map(|f| f.row_id).collect();
    }
}

fn checked_id(row_id: &str) -> Result<&str, String> {
    let rid = row_id.trim();
    if rid.is_empty() {
        return Err("Пустой id".into());
    }
    if rid.contains(['/', '\\']) || rid == "." || rid == ".." {
        return Err("Некорректный id сборки".into());
    }
    Ok(rid)
}

pub fn delete_row(row_id: String) -> Result<(), String> {
    let rid = checked_id(&row_id)?;
    let h = home::load_home()?;
    let mc = h.minecraft_directory.as_deref();
    let mut man = open_manifest()?;
    if man.favorite_row_ids.iter().any(|id| id == rid) {
        return Err(FAVORITE_IS_KEPT.into());
    }
    let is_copy = man.copies.iter().any(|c| c.id == rid);
    if !is_copy {
        if !paths::is_version_installed(rid, mc)? {
            return Err("Сборка не найдена".into());
        }
        let all = paths::list_installed_version_ids(mc)?;
        let parents = inherited_parents(&all, mc);
        if version_in_use(rid, &all, &man, parents.as_ref()) {
            return Err(VERSION_IN_USE.into());
        }
        crate::launcher::install_control::version_idle(rid, "Удаление сборки")?;
        crate::launcher::jobs::version_free(rid)?;
    }
    let dirs = row_dirs(rid, mc, is_copy)?;
    crate::launcher::install_control::row_idle(rid, "Удаление сборки")?;
    for dir in &dirs {
        if dir.exists() {
            std::fs::remove_dir_all(dir).map_err(|e| e.to_string())?;
        }
    }
    if let Some(pos) = man.copies.iter().position(|c| c.id == rid) {
        man.copies.remove(pos);
    }
    let _ = crate::launcher::instance_media::set_custom_icon(rid, None);
    man.favorite_row_ids.retain(|id| id != rid);
    for cat in &mut man.library_categories {
        cat.row_ids.retain(|id| id != rid);
    }
    save_manifest(&man)?;
    crate::launcher::instance_prefs::InstancePrefsStore::remove(rid);
    crate::launcher::crash_doctor::forget(rid);
    crate::launcher::world_cloud::forget_row(rid);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ids(names: &[&str]) -> Vec<String> {
        names.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn a_base_version_goes_after_the_builds_that_need_it() {
        let mut gone: Vec<String> = Vec::new();
        let mut steps = Vec::new();
        let left = delete_each(
            ids(&["26.3", "26.3-fabric", "copy"]),
            |id| {
                let needs = match id {
                    "26.3" => "26.3-fabric",
                    "26.3-fabric" => "copy",
                    _ => "",
                };
                if !needs.is_empty() && !gone.iter().any(|g| g == needs) {
                    return Err(VERSION_IN_USE.into());
                }
                gone.push(id.into());
                Ok(())
            },
            |n| steps.push(n),
        );
        assert!(left.is_empty());
        assert_eq!(gone, ids(&["copy", "26.3-fabric", "26.3"]));
        assert_eq!(steps, [1, 2, 3]);
    }

    #[test]
    fn a_kept_build_stays_and_the_rest_goes() {
        let left = delete_each(
            ids(&["a", "star", "b"]),
            |id| if id == "star" { Err(FAVORITE_IS_KEPT.into()) } else { Ok(()) },
            |_| {},
        );
        assert_eq!(left, [NotDeleted { row_id: "star".into(), error: FAVORITE_IS_KEPT.into() }]);
    }

    #[test]
    fn a_version_still_in_use_does_not_loop_forever() {
        let left = delete_each(ids(&["a"]), |_| Err(VERSION_IN_USE.into()), |_| {});
        assert_eq!(left.len(), 1);
    }

    #[test]
    fn worlds_are_counted_even_when_half_broken() {
        let dir = std::env::temp_dir().join(format!("bm-worlds-{}", rand::random::<u64>()));
        assert_eq!(worlds_in(&dir), Ok(0));
        fs::create_dir_all(dir.join("saves/whole")).unwrap();
        fs::write(dir.join("saves/whole/level.dat"), b"x").unwrap();
        fs::create_dir_all(dir.join("saves/broken/region")).unwrap();
        fs::create_dir_all(dir.join("saves/empty")).unwrap();
        fs::write(dir.join("saves/note.txt"), b"x").unwrap();
        assert_eq!(worlds_in(&dir), Ok(2));
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn strange_ids_never_reach_the_disk() {
        for bad in ["", " ", ".", "..", "a/b", "a\\b"] {
            assert!(checked_id(bad).is_err());
        }
    }
}
