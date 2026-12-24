use serde_json::Value;

use super::api::strings;

pub const PREFIX: &str = "cf:";

pub fn is_cf(id: &str) -> bool {
    id.trim().starts_with(PREFIX)
}

pub(super) fn project_num(id: &str) -> Result<u64, String> {
    id.trim()
        .strip_prefix(PREFIX)
        .and_then(|rest| rest.split(':').next())
        .and_then(|n| n.parse::<u64>().ok())
        .ok_or_else(|| "Не похоже на проект CurseForge".to_string())
}

pub(super) fn version_nums(id: &str) -> Result<(u64, u64), String> {
    let bad = || "Не похоже на версию CurseForge".to_string();
    let rest = id.trim().strip_prefix(PREFIX).ok_or_else(bad)?;
    let (m, f) = rest.split_once(':').ok_or_else(bad)?;
    Ok((m.parse().map_err(|_| bad())?, f.parse().map_err(|_| bad())?))
}

pub(super) fn project_key(mod_id: u64) -> String {
    format!("{PREFIX}{mod_id}")
}

pub(super) fn version_key(mod_id: u64, file_id: u64) -> String {
    format!("{PREFIX}{mod_id}:{file_id}")
}

pub(super) fn class_id(project_type: &str) -> Result<u64, String> {
    match project_type {
        "mod" => Ok(6),
        "resourcepack" => Ok(12),
        "shader" => Ok(6552),
        "datapack" => Ok(6945),
        "modpack" => Ok(4471),
        other => Err(format!("На CurseForge такой тип не ищется: {other}")),
    }
}

pub(super) fn class_type(class: u64) -> &'static str {
    match class {
        12 => "resourcepack",
        6552 => "shader",
        6945 => "datapack",
        4471 => "modpack",
        _ => "mod",
    }
}

pub(super) fn class_slug(class: u64) -> &'static str {
    match class {
        12 => "texture-packs",
        6552 => "shaders",
        6945 => "data-packs",
        4471 => "modpacks",
        17 => "worlds",
        _ => "mc-mods",
    }
}

pub(super) fn class_folder(class: u64) -> Option<&'static str> {
    match class {
        6 => Some("mods"),
        12 => Some("resourcepacks"),
        6552 => Some("shaderpacks"),
        _ => None,
    }
}

pub(super) fn loader_type(loader: &str) -> Option<u32> {
    match loader {
        "forge" => Some(1),
        "fabric" => Some(4),
        "quilt" => Some(5),
        "neoforge" => Some(6),
        _ => None,
    }
}

fn loader_name(tag: &str) -> Option<&'static str> {
    match tag.to_ascii_lowercase().as_str() {
        "forge" => Some("forge"),
        "fabric" => Some("fabric"),
        "quilt" => Some("quilt"),
        "neoforge" => Some("neoforge"),
        _ => None,
    }
}

pub(super) fn is_game_version(tag: &str) -> bool {
    tag.starts_with(|c: char| c.is_ascii_digit()) && tag.contains('.') && !tag.contains(' ')
}

pub(super) fn file_game_versions(file: &Value) -> Vec<String> {
    strings(&file["gameVersions"]).into_iter().filter(|v| is_game_version(v)).collect()
}

pub(super) fn file_loaders(file: &Value) -> Vec<String> {
    strings(&file["gameVersions"]).iter().filter_map(|v| loader_name(v)).map(str::to_string).collect()
}
