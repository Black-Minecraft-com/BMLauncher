use chrono::Utc;

use crate::launcher::home;
use crate::launcher::paths;

use super::library::InstanceCategoryDto;
use super::manifest::{
    CATEGORY_EMOJI_MAX, CATEGORY_NAME_MAX, InstancesManifest, LibraryCategoryRecord, open_manifest, new_category_id,
    row_exists_in_universe, save_manifest, trim_name,
};

fn category_label_taken_ci(man: &InstancesManifest, label: &str) -> bool {
    let key = label.to_lowercase();
    man.library_categories
        .iter()
        .any(|c| c.label.to_lowercase() == key)
}

fn is_emoji_char(c: char) -> bool {
    matches!(c as u32,
        0x00A9 | 0x00AE | 0x203C | 0x2049 | 0x2122 | 0x2139 | 0x2194..=0x2199 | 0x21A9 | 0x21AA
        | 0x231A | 0x231B | 0x2328 | 0x23CF | 0x23E9..=0x23F3 | 0x23F8..=0x23FA | 0x24C2
        | 0x25AA | 0x25AB | 0x25B6 | 0x25C0 | 0x25FB..=0x25FE | 0x2600..=0x27BF
        | 0x2934 | 0x2935 | 0x2B05..=0x2B07 | 0x2B1B | 0x2B1C | 0x2B50 | 0x2B55
        | 0x3030 | 0x303D | 0x3297 | 0x3299 | 0x1F000..=0x1FAFF)
        || matches!(c, '\u{200D}' | '\u{FE0F}' | '\u{20E3}')
}

fn normalize_emoji(raw: Option<String>) -> Result<Option<String>, String> {
    let Some(e) = raw.map(|s| s.trim().to_string()).filter(|s| !s.is_empty()) else {
        return Ok(None);
    };
    let joiners_only = e.chars().all(|c| matches!(c, '\u{200D}' | '\u{FE0F}' | '\u{20E3}'));
    if joiners_only || !e.chars().all(is_emoji_char) || e.chars().count() > CATEGORY_EMOJI_MAX {
        return Err("Значок категории — один эмодзи".into());
    }
    Ok(Some(e))
}

pub fn category_create(label: String, emoji: Option<String>) -> Result<InstanceCategoryDto, String> {
    let label = trim_name(&label, CATEGORY_NAME_MAX).ok_or_else(|| format!("Название категории: от 1 до {CATEGORY_NAME_MAX} символов"))?;
    let emoji = normalize_emoji(emoji)?;
    let mut man = open_manifest()?;
    if category_label_taken_ci(&man, &label) {
        return Err(format!("Категория «{}» уже есть", label));
    }
    if man.library_categories.len() >= 64 {
        return Err("Слишком много категорий".into());
    }
    let id = new_category_id();
    man.library_categories.push(LibraryCategoryRecord {
        id: id.clone(),
        label: label.clone(),
        row_ids: Vec::new(),
        emoji: emoji.clone(),
        icon: None,
    });
    save_manifest(&man)?;
    Ok(InstanceCategoryDto {
        category_id: id,
        label,
        row_ids: Vec::new(),
        emoji,
        icon: None,
    })
}

pub fn category_update(category_id: String, label: String, emoji: Option<String>) -> Result<(), String> {
    let cid = category_id.trim();
    let label = trim_name(&label, CATEGORY_NAME_MAX).ok_or_else(|| format!("Название категории: от 1 до {CATEGORY_NAME_MAX} символов"))?;
    let emoji = normalize_emoji(emoji)?;
    let mut man = open_manifest()?;
    if man
        .library_categories
        .iter()
        .any(|c| c.id != cid && c.label.to_lowercase() == label.to_lowercase())
    {
        return Err(format!("Категория «{}» уже есть", label));
    }
    let cat = man
        .library_categories
        .iter_mut()
        .find(|c| c.id == cid)
        .ok_or_else(|| "Категория не найдена".to_string())?;
    cat.label = label;
    cat.emoji = emoji;
    save_manifest(&man)
}

pub fn category_delete(category_id: String) -> Result<(), String> {
    let cid = category_id.trim();
    if cid.is_empty() {
        return Err("Пустой id категории".into());
    }
    let mut man = open_manifest()?;
    let pos = man
        .library_categories
        .iter()
        .position(|c| c.id == cid)
        .ok_or_else(|| "Категория не найдена".to_string())?;
    man.library_categories.remove(pos);
    save_manifest(&man)?;
    let _ = crate::launcher::instance_media::set_custom_icon(&category_icon_key(cid), None);
    Ok(())
}

pub fn category_icon_key(category_id: &str) -> String {
    format!("category_{category_id}")
}

pub fn category_icon_set(category_id: String, png: Option<Vec<u8>>) -> Result<(), String> {
    let cid = category_id.trim().to_string();
    let mut man = open_manifest()?;
    let stamp = png.is_some().then(|| Utc::now().timestamp_millis());
    let cat = man
        .library_categories
        .iter_mut()
        .find(|c| c.id == cid)
        .ok_or_else(|| "Категория не найдена".to_string())?;
    crate::launcher::instance_media::set_custom_icon(&category_icon_key(&cid), png)?;
    cat.icon = stamp;
    save_manifest(&man)
}

pub fn category_add_row(category_id: String, row_id: String) -> Result<(), String> {
    let cid = category_id.trim();
    let rid = row_id.trim();
    if cid.is_empty() || rid.is_empty() {
        return Err("Пустой id".into());
    }
    let h = home::load_home()?;
    let mc = h.minecraft_directory.as_deref();
    let installed = paths::list_installed_version_ids(mc)?;
    let mut man = open_manifest()?;
    if !row_exists_in_universe(rid, &installed, &man) {
        return Err("Сборка не найдена".into());
    }
    let cat = man
        .library_categories
        .iter_mut()
        .find(|c| c.id == cid)
        .ok_or_else(|| "Категория не найдена".to_string())?;
    if !cat.row_ids.iter().any(|s| s == rid) {
        cat.row_ids.push(rid.to_string());
    }
    save_manifest(&man)
}

pub fn category_remove_row(category_id: String, row_id: String) -> Result<(), String> {
    let cid = category_id.trim();
    let rid = row_id.trim();
    if cid.is_empty() || rid.is_empty() {
        return Err("Пустой id".into());
    }
    let mut man = open_manifest()?;
    let cat = man
        .library_categories
        .iter_mut()
        .find(|c| c.id == cid)
        .ok_or_else(|| "Категория не найдена".to_string())?;
    cat.row_ids.retain(|id| id != rid);
    save_manifest(&man)
}
