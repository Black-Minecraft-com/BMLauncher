use std::fs;
use std::collections::HashSet;
use std::path::Path;
use std::time::UNIX_EPOCH;

use serde::Serialize;

use crate::launcher::home;
use crate::launcher::instance_prefs::InstancePrefsStore;
use crate::launcher::paths;
use crate::launcher::play_stats::{self, PlayStat};

use super::copies::copy_dest;
use super::manifest::{InstancesManifest, game_home_dir, load_manifest};
use super::removal::{inherited_parents, version_in_use};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InstanceListRow {
    pub row_id: String,
    pub kind: String,
    pub source_version_id: String,
    pub label: String,
    pub nick: Option<String>,
    pub deletable: bool,
    pub is_favorite: bool,
    pub last_played: Option<i64>,
    pub total_seconds: u64,
    pub icon_url: Option<String>,
    pub custom_icon: Option<i64>,
    pub custom_name: Option<String>,
    pub locked: bool,
    pub created_at: Option<i64>,
    pub modified_at: Option<i64>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InstanceCategoryDto {
    pub category_id: String,
    pub label: String,
    pub row_ids: Vec<String>,
    pub emoji: Option<String>,
    pub icon: Option<i64>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InstanceLibrarySnapshot {
    pub rows: Vec<InstanceListRow>,
    pub categories: Vec<InstanceCategoryDto>,
}

struct DirTimes {
    created: Option<i64>,
    modified: Option<i64>,
}

impl DirTimes {
    fn of(dir: &Path) -> Self {
        let meta = fs::metadata(dir).ok();
        let secs = |t: std::io::Result<std::time::SystemTime>| {
            t.ok()
                .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                .map(|d| d.as_secs() as i64)
        };
        Self {
            created: meta.as_ref().and_then(|m| secs(m.created())),
            modified: meta.as_ref().and_then(|m| secs(m.modified())),
        }
    }
}

fn build_rows(installed: Vec<String>, all: &[String], man: &InstancesManifest, mc: Option<&str>) -> Vec<InstanceListRow> {
    let stats = play_stats::load_all();
    let primary_times = |vid: &str| game_home_dir(vid, mc).map(|d| DirTimes::of(&d)).unwrap_or(DirTimes { created: None, modified: None });
    let copy_times = |id: &str| copy_dest(mc, id).map(|d| DirTimes::of(&d)).unwrap_or(DirTimes { created: None, modified: None });
    let stat = |id: &str| stats.get(id).copied().unwrap_or_default();
    let last = |s: PlayStat| (s.last_played > 0).then_some(s.last_played);
    let fav: HashSet<&str> = man
        .favorite_row_ids
        .iter()
        .map(String::as_str)
        .collect();
    let prefs = InstancePrefsStore::read_all();
    let custom = |id: &str| prefs.get(id).and_then(|p| p.custom_icon);
    let named = |id: &str| prefs.get(id).and_then(|p| p.custom_name.clone());
    let locked = |id: &str| prefs.get(id).is_some_and(|p| p.locked);
    let parents = inherited_parents(all, mc);
    let blocked: HashSet<String> = installed
        .iter()
        .filter(|vid| version_in_use(vid, all, man, parents.as_ref()))
        .cloned()
        .collect();
    let mut rows: Vec<InstanceListRow> = installed
        .into_iter()
        .map(|vid| {
            let times = primary_times(&vid);
            InstanceListRow {
                created_at: times.created,
                modified_at: times.modified,
                last_played: last(stat(&vid)),
                total_seconds: stat(&vid).total_seconds,
                is_favorite: fav.contains(vid.as_str()),
                custom_icon: custom(&vid),
                custom_name: named(&vid),
                locked: locked(&vid),
                row_id: vid.clone(),
                kind: "primary".into(),
                source_version_id: vid.clone(),
                label: vid.clone(),
                nick: None,
                deletable: !blocked.contains(&vid),
                icon_url: None,
            }
        })
        .collect();
    for c in &man.copies {
        let times = copy_times(&c.id);
        rows.push(InstanceListRow {
            created_at: Some(c.created_at),
            modified_at: times.modified.or(Some(c.created_at)),
            last_played: last(stat(&c.id)),
            total_seconds: stat(&c.id).total_seconds,
            is_favorite: fav.contains(c.id.as_str()),
            custom_icon: custom(&c.id),
            custom_name: None,
            locked: locked(&c.id),
            row_id: c.id.clone(),
            kind: "copy".into(),
            source_version_id: c.source_version_id.clone(),
            label: c.label.clone(),
            nick: c.nick.clone(),
            deletable: true,
            icon_url: c.icon_url.clone(),
        });
    }
    rows.sort_by(|a, b| {
        let pa = a.kind == "primary";
        let pb = b.kind == "primary";
        match (pa, pb) {
            (true, false) => std::cmp::Ordering::Less,
            (false, true) => std::cmp::Ordering::Greater,
            _ => a
                .label
                .to_lowercase()
                .cmp(&b.label.to_lowercase())
                .then_with(|| a.row_id.cmp(&b.row_id)),
        }
    });
    rows
}

fn categories_to_dto(man: &InstancesManifest) -> Vec<InstanceCategoryDto> {
    man.library_categories
        .iter()
        .map(|c| InstanceCategoryDto {
            category_id: c.id.clone(),
            label: c.label.clone(),
            row_ids: c.row_ids.clone(),
            emoji: c.emoji.clone(),
            icon: c.icon,
        })
        .collect()
}

pub fn library_snapshot() -> Result<InstanceLibrarySnapshot, String> {
    let h = home::load_home()?;
    let mc = h.minecraft_directory.as_deref();
    let installed = paths::list_installed_version_ids_for_instances(mc)?;
    let man = load_manifest()?;
    let all = paths::list_installed_version_ids(mc)?;
    let rows = build_rows(installed, &all, &man, mc);
    let categories = categories_to_dto(&man);
    Ok(InstanceLibrarySnapshot { rows, categories })
}
