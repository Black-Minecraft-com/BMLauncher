use std::ops::{Deref, DerefMut};
use std::path::PathBuf;
use std::sync::{Mutex, MutexGuard};

use rand::Rng;
use serde::{Deserialize, Serialize};

use crate::launcher::paths;

static TURN: Mutex<()> = Mutex::new(());

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InstanceCopyRecord {
    pub id: String,
    pub source_version_id: String,
    pub label: String,
    pub nick: Option<String>,
    pub created_at: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon_url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LibraryCategoryRecord {
    pub id: String,
    pub label: String,
    #[serde(default)]
    pub row_ids: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub emoji: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<i64>,
}

#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct InstancesManifest {
    #[serde(default)]
    pub(super) copies: Vec<InstanceCopyRecord>,
    #[serde(default)]
    pub(super) favorite_row_ids: Vec<String>,
    #[serde(default)]
    pub(super) library_categories: Vec<LibraryCategoryRecord>,
}

fn manifest_path() -> Result<PathBuf, String> {
    paths::launcher_instances_manifest_path()
}

pub(super) fn load_manifest() -> Result<InstancesManifest, String> {
    let p = manifest_path()?;
    if !p.exists() {
        return Ok(InstancesManifest::default());
    }
    let raw = std::fs::read_to_string(&p).map_err(|e| e.to_string())?;
    serde_json::from_str(&raw).map_err(|e| e.to_string())
}

pub(super) struct OpenManifest {
    data: InstancesManifest,
    _turn: MutexGuard<'static, ()>,
}

impl Deref for OpenManifest {
    type Target = InstancesManifest;

    fn deref(&self) -> &InstancesManifest {
        &self.data
    }
}

impl DerefMut for OpenManifest {
    fn deref_mut(&mut self) -> &mut InstancesManifest {
        &mut self.data
    }
}

pub(super) fn open_manifest() -> Result<OpenManifest, String> {
    let turn = TURN.lock().unwrap_or_else(|p| p.into_inner());
    Ok(OpenManifest { data: load_manifest()?, _turn: turn })
}

pub(super) fn save_manifest(m: &InstancesManifest) -> Result<(), String> {
    let p = manifest_path()?;
    if let Some(parent) = p.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let tmp = p.with_extension("tmp.json");
    let body = serde_json::to_vec_pretty(m).map_err(|e| e.to_string())?;
    std::fs::write(&tmp, body).map_err(|e| e.to_string())?;
    std::fs::rename(&tmp, &p).map_err(|e| e.to_string())
}

pub(super) fn game_home_dir(version_id: &str, mc: Option<&str>) -> Result<PathBuf, String> {
    Ok(paths::MinecraftPaths::resolve(mc)?.version_home_path(version_id))
}

pub(super) fn new_copy_id() -> String {
    let n: u64 = rand::thread_rng().gen();
    format!("c{:016x}", n)
}

pub(super) fn new_category_id() -> String {
    let n: u64 = rand::thread_rng().gen();
    format!("g{:016x}", n)
}

pub const BUILD_NAME_MAX: usize = 40;
pub const CATEGORY_NAME_MAX: usize = 16;
pub const CATEGORY_EMOJI_MAX: usize = 8;

pub(super) fn trim_name(s: &str, max_chars: usize) -> Option<String> {
    let t = s.trim();
    if t.is_empty() || t.chars().count() > max_chars {
        return None;
    }
    Some(t.to_string())
}

pub(super) fn trim_nick(s: Option<String>) -> Option<String> {
    let s = s?;
    let t = s.trim();
    if t.is_empty() {
        return None;
    }
    if t.len() > 32 {
        return None;
    }
    Some(t.to_string())
}

pub(super) fn row_exists_in_universe(rid: &str, installed: &[String], man: &InstancesManifest) -> bool {
    installed.iter().any(|s| s == rid) || man.copies.iter().any(|c| c.id == rid)
}
