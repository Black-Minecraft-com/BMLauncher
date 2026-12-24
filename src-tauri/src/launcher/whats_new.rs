use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::launcher::paths;

const NOTES: &str = include_str!(concat!(env!("OUT_DIR"), "/release_notes.json"));
const VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WhatsNew {
    pub build: String,
    pub changes: BTreeMap<String, Vec<String>>,
}

#[derive(Debug, Default, Serialize, Deserialize)]
struct SeenState {
    #[serde(default)]
    seen: String,
}

fn embedded(raw: &str) -> BTreeMap<String, Vec<String>> {
    let parsed: BTreeMap<String, Vec<String>> = serde_json::from_str(raw).unwrap_or_default();
    parsed
        .into_iter()
        .map(|(lang, items)| (lang, items.into_iter().map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect::<Vec<_>>()))
        .filter(|(_, items)| !items.is_empty())
        .collect()
}

fn state_path() -> Result<PathBuf, String> {
    Ok(paths::launcher_settings_dir()?.join("whats_new.json"))
}

fn read_seen() -> Option<String> {
    let raw = fs::read_to_string(state_path().ok()?).ok()?;
    let state: SeenState = serde_json::from_str(&raw).ok()?;
    Some(state.seen).filter(|s| !s.is_empty())
}

fn write_seen(build: &str) -> Result<(), String> {
    let body = serde_json::to_vec(&SeenState { seen: build.to_string() }).map_err(|e| e.to_string())?;
    fs::write(state_path()?, body).map_err(|e| e.to_string())
}

fn existing_player() -> bool {
    !paths::DataLayout::current().is_fresh_install()
}

pub fn pending() -> Result<Option<WhatsNew>, String> {
    let seen = read_seen();
    if seen.as_deref() == Some(VERSION) {
        return Ok(None);
    }
    let changes = embedded(NOTES);
    if changes.is_empty() || (seen.is_none() && !existing_player()) {
        write_seen(VERSION)?;
        return Ok(None);
    }
    Ok(Some(WhatsNew {
        build: VERSION.to_string(),
        changes,
    }))
}

pub fn dismiss(build: &str) -> Result<(), String> {
    let build = build.trim();
    if build.is_empty() || build.len() > 64 {
        return Err("Странная сборка лаунчера".into());
    }
    write_seen(build)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn notes_keep_only_filled_languages() {
        let n = embedded(r#"{"ru":["  Первое ",""],"en":[],"de":["Erstes"]}"#);
        assert_eq!(n.get("ru"), Some(&vec!["Первое".to_string()]));
        assert!(!n.contains_key("en"));
        assert_eq!(n.get("de"), Some(&vec!["Erstes".to_string()]));
        assert!(embedded("").is_empty());
        assert!(embedded("не json").is_empty());
    }
}
