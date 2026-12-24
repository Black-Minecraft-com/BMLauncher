use std::path::{Path, PathBuf};

use serde_json::Value;

use super::{dir_key, home_dir, read_json, LauncherSource};
use crate::launcher::launcher_import::found::{FoundInstance, LauncherKind};
use crate::launcher::launcher_import::profile::{is_game_version, GameProfile, Loader};

pub struct CurseForgeSource;

impl CurseForgeSource {
    fn profile_of(json: &Value) -> GameProfile {
        let base = &json["baseModLoader"];
        let game = base["minecraftVersion"]
            .as_str()
            .or_else(|| json["gameVersion"].as_str())
            .map(str::to_string);
        let raw = base["name"].as_str().unwrap_or_default();
        let Some((prefix, rest)) = raw.split_once('-') else {
            return GameProfile::new(game, None, None);
        };
        let loader = Loader::parse(prefix);
        let version = rest
            .split('-')
            .find(|part| !is_game_version(part))
            .map(str::to_string)
            .or_else(|| base["forgeVersion"].as_str().map(str::to_string));
        GameProfile::new(game, loader, version)
    }
}

impl LauncherSource for CurseForgeSource {
    fn kind(&self) -> LauncherKind {
        LauncherKind::Curseforge
    }

    fn default_roots(&self) -> Vec<PathBuf> {
        let Some(home) = home_dir() else { return Vec::new() };
        let mut out = vec![
            home.join("curseforge").join("minecraft").join("Instances"),
            home.join("Documents").join("Curse").join("Minecraft").join("Instances"),
        ];
        if let Some(docs) = dirs::document_dir() {
            out.push(docs.join("Curse").join("Minecraft").join("Instances"));
        }
        out
    }

    fn containers(&self, root: &Path) -> Vec<PathBuf> {
        vec![
            root.join("Instances"),
            root.join("minecraft").join("Instances"),
            root.to_path_buf(),
        ]
    }

    fn read_instance(&self, dir: &Path) -> Option<FoundInstance> {
        let json = read_json(&dir.join("minecraftinstance.json"))?;
        let name = json["name"].as_str().unwrap_or_default().to_string();
        Some(FoundInstance::new(self.kind(), &dir_key(dir), &name, dir, Self::profile_of(&json)))
    }
}
