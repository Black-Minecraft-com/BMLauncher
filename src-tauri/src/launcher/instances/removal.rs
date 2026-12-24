use std::fs;
use std::collections::HashSet;
use std::path::PathBuf;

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

pub fn delete_row(row_id: String) -> Result<(), String> {
    let rid = row_id.trim();
    if rid.is_empty() {
        return Err("Пустой id".into());
    }
    if rid.contains(['/', '\\']) || rid == "." || rid == ".." {
        return Err("Некорректный id сборки".into());
    }
    let h = home::load_home()?;
    let mc = h.minecraft_directory.as_deref();
    let mut man = open_manifest()?;
    if man.favorite_row_ids.iter().any(|id| id == rid) {
        return Err(FAVORITE_IS_KEPT.into());
    }
    let is_copy = man.copies.iter().any(|c| c.id == rid);
    let dirs: Vec<PathBuf> = if is_copy {
        vec![copy_dest(mc, rid)?]
    } else {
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
        let root = paths::resolve_minecraft_data_root(mc)?;
        let costume = format!("{rid}-fabric");
        let mut ids = vec![rid.to_string()];
        if paths::is_costume_version(&costume, mc) {
            ids.push(costume);
        }
        let all_paths = paths::MinecraftPaths::resolve(mc)?;
        ids.iter().flat_map(|id| [root.join("versions").join(id), all_paths.version_home_path(id)]).collect()
    };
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
