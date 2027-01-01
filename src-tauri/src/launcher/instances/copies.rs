use std::path::{Path, PathBuf};

use chrono::Utc;

use crate::launcher::home;
use crate::launcher::paths;

use super::browse::resolve_launch_target;
use super::library::{InstanceListRow, library_snapshot};
use super::manifest::{
    BUILD_NAME_MAX, InstanceCopyRecord, game_home_dir, load_manifest, open_manifest, new_copy_id, save_manifest, trim_name,
    trim_nick,
};

fn copy_instance_dir(src: &Path, dst: &Path) -> Result<(), String> {
    if dst.exists() {
        return Err("Папка назначения уже существует".into());
    }
    std::fs::create_dir_all(dst).map_err(|e| e.to_string())?;
    for entry in std::fs::read_dir(src).map_err(|e| e.to_string())? {
        let entry = entry.map_err(|e| e.to_string())?;
        let p = entry.path();
        let name = entry.file_name();
        let t = dst.join(&name);
        if p.is_dir() {
            copy_instance_dir(&p, &t)?;
        } else {
            std::fs::copy(&p, &t).map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}

pub(super) fn copy_dest(mc: Option<&str>, id: &str) -> Result<PathBuf, String> {
    let root = paths::resolve_minecraft_data_root(mc)?.join("home").join("_instances");
    Ok(root.join(id))
}

pub fn create_copy(
    source_version_id: String,
    label: String,
    nick: Option<String>,
) -> Result<InstanceListRow, String> {
    let src_id = source_version_id.trim();
    if src_id.is_empty() {
        return Err("Пустая версия".into());
    }
    let label = trim_name(&label, BUILD_NAME_MAX).ok_or_else(|| format!("Название сборки: от 1 до {BUILD_NAME_MAX} символов"))?;
    let nick = trim_nick(nick);
    let h = home::load_home()?;
    let mc = h.minecraft_directory.as_deref();
    if !paths::is_version_installed(src_id, mc)? {
        return Err("Версия не установлена".into());
    }
    let from = game_home_dir(src_id, mc)?;
    if !from.exists() {
        return Err("Нет папки игры для этой версии".into());
    }
    add_copy(src_id, &from, label, nick, None, mc)
}

pub fn duplicate_row(row_id: &str, label: String, nick: Option<String>) -> Result<InstanceListRow, String> {
    let label = trim_name(&label, BUILD_NAME_MAX).ok_or_else(|| format!("Название сборки: от 1 до {BUILD_NAME_MAX} символов"))?;
    let nick = trim_nick(nick);
    let row_id = row_id.trim();
    let (version_id, from) = resolve_launch_target(row_id)?;
    let icon_url = load_manifest()?.copies.into_iter().find(|c| c.id == row_id).and_then(|c| c.icon_url);
    let h = home::load_home()?;
    add_copy(&version_id, &from, label, nick, icon_url, h.minecraft_directory.as_deref())
}

fn add_copy(
    src_id: &str,
    from: &Path,
    label: String,
    nick: Option<String>,
    icon_url: Option<String>,
    mc: Option<&str>,
) -> Result<InstanceListRow, String> {
    let id = new_copy_id();
    let to = copy_dest(mc, &id)?;
    if to.exists() {
        return Err("Конфликт имени папки".into());
    }
    if let Some(parent) = to.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    if let Err(e) = copy_instance_dir(from, &to) {
        let _ = std::fs::remove_dir_all(&to);
        return Err(e);
    }
    let mut man = open_manifest()?;
    let rec = InstanceCopyRecord {
        id: id.clone(),
        source_version_id: src_id.to_string(),
        label: label.clone(),
        nick: nick.clone(),
        created_at: Utc::now().timestamp(),
        icon_url: icon_url.clone(),
    };
    man.copies.push(rec);
    save_manifest(&man)?;
    let now = Utc::now().timestamp();
    Ok(InstanceListRow {
        created_at: Some(now),
        modified_at: Some(now),
        is_favorite: false,
        custom_icon: None,
        custom_name: None,
        locked: false,
        row_id: id,
        kind: "copy".into(),
        source_version_id: src_id.to_string(),
        label,
        nick,
        deletable: true,
        last_played: None,
        total_seconds: 0,
        icon_url,
    })
}

pub fn create_empty_copy(
    source_version_id: &str,
    label: &str,
    icon_url: Option<String>,
) -> Result<(String, PathBuf), String> {
    let label = trim_name(label, BUILD_NAME_MAX).ok_or_else(|| format!("Название сборки: от 1 до {BUILD_NAME_MAX} символов"))?;
    let h = home::load_home()?;
    let mc = h.minecraft_directory.as_deref();
    let mut man = open_manifest()?;
    let id = new_copy_id();
    let to = copy_dest(mc, &id)?;
    if to.exists() {
        return Err("Конфликт имени папки".into());
    }
    std::fs::create_dir_all(&to).map_err(|e| e.to_string())?;
    man.copies.push(InstanceCopyRecord {
        id: id.clone(),
        source_version_id: source_version_id.to_string(),
        label,
        nick: None,
        created_at: Utc::now().timestamp(),
        icon_url,
    });
    save_manifest(&man)?;
    Ok((id, to))
}

pub fn create_tracking_copy(
    version_id: &str,
    label: &str,
    nick: Option<String>,
) -> Result<InstanceListRow, String> {
    let (id, _) = create_empty_copy(version_id, label, None)?;
    let nick = trim_nick(nick);
    if nick.is_some() {
        update_copy(&id, |c| c.nick = nick.clone())?;
    }
    library_snapshot()?
        .rows
        .into_iter()
        .find(|r| r.row_id == id)
        .ok_or_else(|| "Сборка не найдена".to_string())
}

fn update_copy(row_id: &str, change: impl FnOnce(&mut InstanceCopyRecord)) -> Result<(), String> {
    let mut man = open_manifest()?;
    let c = man
        .copies
        .iter_mut()
        .find(|c| c.id == row_id)
        .ok_or_else(|| "Сборка не найдена".to_string())?;
    change(c);
    save_manifest(&man)
}

pub fn set_copy_source(row_id: &str, version_id: &str) -> Result<(), String> {
    update_copy(row_id, |c| c.source_version_id = version_id.to_string())
}

pub fn copy_info(row_id: &str) -> Result<Option<(String, String)>, String> {
    Ok(load_manifest()?
        .copies
        .into_iter()
        .find(|c| c.id == row_id)
        .map(|c| (c.source_version_id, c.label)))
}

pub fn copy_source(row_id: &str) -> Result<Option<String>, String> {
    Ok(copy_info(row_id)?.map(|(source, _)| source))
}

pub fn row_label(row_id: &str) -> String {
    load_manifest()
        .ok()
        .and_then(|m| m.copies.into_iter().find(|c| c.id == row_id).map(|c| c.label))
        .unwrap_or_else(|| row_id.to_string())
}

pub fn copies_missing_icon() -> Result<Vec<(String, PathBuf)>, String> {
    let h = home::load_home()?;
    let mc = h.minecraft_directory.as_deref();
    let man = load_manifest()?;
    Ok(man
        .copies
        .iter()
        .filter(|c| c.icon_url.is_none())
        .filter_map(|c| copy_dest(mc, &c.id).ok().map(|p| (c.id.clone(), p)))
        .collect())
}

pub fn copy_dirs() -> Vec<PathBuf> {
    let Ok(h) = home::load_home() else { return Vec::new() };
    let mc = h.minecraft_directory.as_deref();
    let Ok(man) = load_manifest() else { return Vec::new() };
    man.copies.iter().filter_map(|c| copy_dest(mc, &c.id).ok()).collect()
}

pub fn existing_game_dir(row_id: &str) -> Option<PathBuf> {
    let h = home::load_home().ok()?;
    let mc = h.minecraft_directory.as_deref();
    let man = load_manifest().ok()?;
    let dir = if man.copies.iter().any(|c| c.id == row_id) {
        copy_dest(mc, row_id).ok()?
    } else if paths::is_version_installed(row_id, mc).ok()? {
        game_home_dir(row_id, mc).ok()?
    } else {
        return None;
    };
    dir.is_dir().then_some(dir)
}

pub fn set_copy_icon(row_id: &str, icon_url: &str) -> Result<(), String> {
    let mut man = open_manifest()?;
    if let Some(c) = man.copies.iter_mut().find(|c| c.id == row_id) {
        c.icon_url = Some(icon_url.to_string());
        save_manifest(&man)?;
    }
    Ok(())
}
