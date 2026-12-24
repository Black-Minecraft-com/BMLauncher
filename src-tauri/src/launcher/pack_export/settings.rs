use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ExportTarget {
    #[default]
    Mrpack,
    Server,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ServerFormat {
    #[default]
    Zip,
    Folder,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ExportSettings {
    pub name: String,
    pub version: String,
    pub selected: Option<Vec<String>>,
    pub target: ExportTarget,
    pub server_format: ServerFormat,
    pub include_icon: Option<bool>,
    pub server_core: Option<bool>,
}

impl ExportSettings {
    fn path(game_dir: &Path) -> PathBuf {
        game_dir.join(".blau").join("export.json")
    }

    pub fn load(game_dir: &Path) -> Option<Self> {
        let raw = std::fs::read_to_string(Self::path(game_dir)).ok()?;
        serde_json::from_str(&raw).ok()
    }

    pub fn save(&self, game_dir: &Path) {
        let p = Self::path(game_dir);
        if let Some(parent) = p.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        if let Ok(body) = serde_json::to_vec_pretty(self) {
            let _ = std::fs::write(p, body);
        }
    }

    pub fn normalized(mut self, fallback_name: &str) -> Self {
        self.name = self.name.trim().chars().take(120).collect();
        if self.name.is_empty() {
            self.name = fallback_name.trim().to_string();
        }
        self.version = self.version.trim().chars().take(40).collect();
        if self.version.is_empty() {
            self.version = "1.0.0".into();
        }
        self
    }

    pub fn wants_icon(&self) -> bool {
        self.include_icon.unwrap_or(true)
    }

    pub fn wants_server_core(&self) -> bool {
        self.server_core.unwrap_or(true)
    }
}
