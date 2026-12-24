use crate::launcher::home;
use crate::launcher::instance_prefs::InstancePrefsStore;
use crate::launcher::paths;

use super::manifest::{BUILD_NAME_MAX, open_manifest, row_exists_in_universe, save_manifest, trim_name};

pub fn favorite_add(row_id: String) -> Result<(), String> {
    let rid = row_id.trim();
    if rid.is_empty() {
        return Err("Пустой id".into());
    }
    let h = home::load_home()?;
    let mc = h.minecraft_directory.as_deref();
    let installed = paths::list_installed_version_ids(mc)?;
    let mut man = open_manifest()?;
    if !row_exists_in_universe(rid, &installed, &man) {
        return Err("Сборка не найдена".into());
    }
    if man.favorite_row_ids.iter().any(|s| s == rid) {
        return Ok(());
    }
    man.favorite_row_ids.push(rid.to_string());
    save_manifest(&man)
}

pub fn favorite_remove(row_id: String) -> Result<(), String> {
    let rid = row_id.trim();
    if rid.is_empty() {
        return Err("Пустой id".into());
    }
    let mut man = open_manifest()?;
    man.favorite_row_ids.retain(|id| id != rid);
    save_manifest(&man)
}

pub fn rename_row(row_id: String, label: String) -> Result<(), String> {
    let rid = row_id.trim();
    let label = trim_name(&label, BUILD_NAME_MAX).ok_or_else(|| format!("Название сборки: от 1 до {BUILD_NAME_MAX} символов"))?;
    if rid.is_empty() {
        return Err("Пустой id".into());
    }
    crate::launcher::instance_lock::guard_identity(rid)?;
    let h = home::load_home()?;
    let mc = h.minecraft_directory.as_deref();
    if paths::is_version_installed(rid, mc)? {
        let name = (label != rid).then_some(label);
        return InstancePrefsStore::update(rid, |p| p.custom_name = name).map(|_| ());
    }
    let mut man = open_manifest()?;
    let c = man
        .copies
        .iter_mut()
        .find(|c| c.id == rid)
        .ok_or_else(|| "Сборка не найдена".to_string())?;
    c.label = label;
    save_manifest(&man)
}
