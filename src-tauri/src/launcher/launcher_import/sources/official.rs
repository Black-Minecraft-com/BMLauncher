use std::path::{Path, PathBuf};

use serde_json::Value;

use super::{data_dir, dir_key, home_dir, read_json, LauncherSource};
use crate::launcher::launcher_import::found::{FoundInstance, LauncherKind};
use crate::launcher::launcher_import::profile::{GameDirProbe, GameProfile};

pub struct OfficialSource;

impl OfficialSource {
    fn newest_release(versions_dir: &Path, snapshot: bool) -> Option<String> {
        let wanted = if snapshot { "snapshot" } else { "release" };
        std::fs::read_dir(versions_dir)
            .ok()?
            .flatten()
            .filter_map(|e| {
                let id = e.file_name().to_string_lossy().into_owned();
                let json = read_json(&e.path().join(format!("{id}.json")))?;
                let fits = json["type"].as_str() == Some(wanted) && json.get("inheritsFrom").is_none();
                fits.then(|| (json["releaseTime"].as_str().unwrap_or_default().to_string(), id))
            })
            .max()
            .map(|(_, id)| id)
    }

    fn profile_of(root: &Path, kind: &str, last_version: Option<&str>) -> Option<GameProfile> {
        let versions = root.join("versions");
        match (kind, last_version) {
            ("latest-release", _) => Self::newest_release(&versions, false).map(|v| GameProfile::new(Some(v), None, None)),
            ("latest-snapshot", _) => Self::newest_release(&versions, true).map(|v| GameProfile::new(Some(v), None, None)),
            (_, Some(id)) if !id.trim().is_empty() => Some(GameProfile::from_version_id(id, &versions)),
            _ => None,
        }
    }

    fn game_dir_of(root: &Path, profile: &Value) -> PathBuf {
        profile["gameDir"]
            .as_str()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(PathBuf::from)
            .unwrap_or_else(|| root.to_path_buf())
    }

    fn display_name(raw: &Value, kind: &str, profile: &GameProfile) -> String {
        let name = raw["name"].as_str().unwrap_or_default().trim();
        if !name.is_empty() {
            return name.to_string();
        }
        let version = profile.game_version.clone().unwrap_or_default();
        match kind {
            "latest-snapshot" => format!("Minecraft {version} snapshot"),
            _ => format!("Minecraft {version}"),
        }
        .trim()
        .to_string()
    }
}

impl LauncherSource for OfficialSource {
    fn kind(&self) -> LauncherKind {
        LauncherKind::Official
    }

    fn default_roots(&self) -> Vec<PathBuf> {
        let mut out = Vec::new();
        if cfg!(windows) {
            out.extend(data_dir().map(|d| d.join(".minecraft")));
        } else if cfg!(target_os = "macos") {
            out.extend(data_dir().map(|d| d.join("minecraft")));
        } else {
            out.extend(home_dir().map(|d| d.join(".minecraft")));
        }
        out
    }

    fn read_instance(&self, _dir: &Path) -> Option<FoundInstance> {
        None
    }

    fn scan(&self, root: &Path) -> Vec<FoundInstance> {
        let profiles_file = root.join("launcher_profiles.json");
        if !profiles_file.is_file() {
            return Vec::new();
        }
        let json = read_json(&profiles_file).unwrap_or(Value::Null);
        let mut entries: Vec<(&String, &Value)> = json["profiles"].as_object().map(|m| m.iter().collect()).unwrap_or_default();
        entries.sort_by_key(|(_, p)| std::cmp::Reverse(p["lastUsed"].as_str().unwrap_or_default().to_string()));
        let mut out = Vec::new();
        for (pid, raw) in entries {
            let kind = raw["type"].as_str().unwrap_or("custom");
            let Some(profile) = Self::profile_of(root, kind, raw["lastVersionId"].as_str()) else { continue };
            let game_dir = Self::game_dir_of(root, raw);
            if !game_dir.is_dir() {
                continue;
            }
            let name = Self::display_name(raw, kind, &profile);
            out.push(FoundInstance::new(self.kind(), &format!("{}#{pid}", dir_key(&game_dir)), &name, &game_dir, profile));
        }
        if out.is_empty() && GameDirProbe::looks_like_game_dir(root) {
            out.push(FoundInstance::new(self.kind(), &dir_key(root), "Minecraft", root, GameProfile::default()));
        }
        out
    }
}
