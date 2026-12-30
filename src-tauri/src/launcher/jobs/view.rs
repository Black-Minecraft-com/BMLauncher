use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::launcher::console_bus::{ProgressText, ProgressVariant};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) enum Kind {
    Version,
    Modpack,
    Mod,
    Resourcepack,
    Shader,
    Datapack,
    Update,
    Java,
    Backup,
    Export,
    Import,
    Launch,
}

impl Kind {
    pub(crate) fn of_project(project_type: &str) -> Self {
        match project_type.trim() {
            "resourcepack" => Kind::Resourcepack,
            "shader" => Kind::Shader,
            "datapack" => Kind::Datapack,
            "modpack" => Kind::Modpack,
            _ => Kind::Mod,
        }
    }

    pub(super) fn only_while_loading(self) -> bool {
        self == Kind::Launch
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) enum JobState {
    Queued,
    Running,
    Stopping,
    Done,
    Failed,
    Cancelled,
}

impl JobState {
    pub(crate) fn live(self) -> bool {
        matches!(self, JobState::Queued | JobState::Running | JobState::Stopping)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) enum Trouble {
    Offline,
    Network,
    Server,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct TroubleView {
    pub kind: Trouble,
    pub tries: u32,
    pub next_at: i64,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Words {
    pub message: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    #[serde(default, skip_serializing_if = "Value::is_null")]
    pub params: Value,
}

impl From<&ProgressText> for Words {
    fn from(t: &ProgressText) -> Self {
        Self { message: t.text.clone(), key: t.key.map(str::to_string), params: t.params.clone() }
    }
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Step {
    pub at: i64,
    pub words: Words,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct JobView {
    pub id: u64,
    pub rev: u64,
    pub kind: Kind,
    pub title: String,
    pub row_id: Option<String>,
    pub label: Option<String>,
    pub phase: String,
    pub state: JobState,
    pub waiting: bool,
    pub paused: bool,
    pub pausable: bool,
    pub restored: bool,
    pub trouble: Option<TroubleView>,
    pub stage: Option<Words>,
    pub variant: ProgressVariant,
    pub done: u64,
    pub total: u64,
    pub bytes: u64,
    pub size_all: u64,
    pub cancelable: bool,
    pub visible: bool,
    pub error: Option<String>,
    pub warn: Option<Words>,
    pub extras: Vec<String>,
    pub file: Option<String>,
    pub can_retry: bool,
    pub started_at: i64,
    pub finished_at: Option<i64>,
    #[serde(default)]
    pub breaks: u32,
    #[serde(default)]
    pub steps: Vec<Step>,
    #[serde(default)]
    pub past: bool,
}
