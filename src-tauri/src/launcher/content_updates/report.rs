use serde::Serialize;

use crate::launcher::content_scan::ContentKind;
use crate::launcher::loader_version::LoaderNeed;

pub(super) const CHANGELOG_LIMIT: usize = 20;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Health {
    Fine,
    Archived,
    Abandoned,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VersionBrief {
    pub id: String,
    pub number: String,
    pub name: String,
    pub published: String,
    pub channel: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ContentItem {
    pub path: String,
    pub file_name: String,
    pub kind: ContentKind,
    pub world: Option<String>,
    pub enabled: bool,
    pub project_id: String,
    pub project_type: String,
    pub slug: String,
    pub title: String,
    pub icon_url: Option<String>,
    pub health: Health,
    pub current: VersionBrief,
    pub update: Option<VersionBrief>,
    pub frozen: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LoaderState {
    pub loader: String,
    pub installed: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdatesReport {
    pub items: Vec<ContentItem>,
    pub unknown: Vec<String>,
    pub curseforge: Vec<String>,
    pub game_version: String,
    pub loader: Option<LoaderState>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ChangelogEntry {
    pub number: String,
    pub name: String,
    pub published: String,
    pub channel: String,
    pub html: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Changelog {
    pub entries: Vec<ChangelogEntry>,
    pub more: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BlockedUpdate {
    pub path: String,
    pub title: String,
    pub need: LoaderNeed,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FailedUpdate {
    pub path: String,
    pub title: String,
    pub error: String,
}

#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ApplyReport {
    pub updated: u32,
    pub blocked: Vec<BlockedUpdate>,
    pub failed: Vec<FailedUpdate>,
}
