use std::path::PathBuf;
use std::sync::Mutex;

use serde::{Deserialize, Serialize};

use crate::launcher::paths;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TransferPrefs {
    #[serde(default)]
    pub copy_controls_to_new: bool,
    #[serde(default)]
    pub import_offer_seen: bool,
    #[serde(default)]
    pub new_game_lang: Option<String>,
    #[serde(default)]
    pub launcher_langs: Vec<String>,
    #[serde(default)]
    pub new_gui_scale: Option<u8>,
    #[serde(default = "yes")]
    pub skip_welcome: bool,
}

fn yes() -> bool {
    true
}

impl Default for TransferPrefs {
    fn default() -> Self {
        Self { copy_controls_to_new: false, import_offer_seen: false, new_game_lang: None, launcher_langs: Vec::new(), new_gui_scale: None, skip_welcome: true }
    }
}

pub const KEEP_LANG: &str = "keep";

static LOCK: Mutex<()> = Mutex::new(());

impl TransferPrefs {
    fn path() -> Result<PathBuf, String> {
        Ok(paths::launcher_settings_dir()?.join("transfer.json"))
    }

    pub fn load() -> Self {
        Self::path()
            .ok()
            .and_then(|p| std::fs::read_to_string(p).ok())
            .and_then(|raw| serde_json::from_str(&raw).ok())
            .unwrap_or_default()
    }

    pub fn update(change: impl FnOnce(&mut Self)) -> Result<Self, String> {
        let _guard = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut prefs = Self::load();
        change(&mut prefs);
        let path = Self::path()?;
        let tmp = path.with_extension("tmp.json");
        let body = serde_json::to_vec_pretty(&prefs).map_err(|e| e.to_string())?;
        std::fs::write(&tmp, body).map_err(|e| e.to_string())?;
        std::fs::rename(&tmp, &path).map_err(|e| e.to_string())?;
        Ok(prefs)
    }
}
