use std::path::{Path, PathBuf};

use serde_json::Value;

use super::legacylauncher::setting;
use super::{data_dir, dir_key, home_dir, read_json, LauncherSource};
use crate::launcher::launcher_import::found::{FoundInstance, LauncherKind};
use crate::launcher::launcher_import::pile::Pile;
use crate::launcher::launcher_import::profile::{is_game_version, jar_game_version, loader_from_libraries, version_token, GameDirProbe, GameProfile};

const PROFILES: &str = "TlauncherProfiles.json";
const DETAILS: &str = "TLauncherAdditional.json";

pub struct TLauncherSource;

struct Installed {
    id: String,
    dir: PathBuf,
    parent: Option<String>,
    profile: GameProfile,
}

impl Installed {
    fn all(versions: &Path) -> Vec<Self> {
        let mut dirs: Vec<PathBuf> = std::fs::read_dir(versions).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.is_dir()).collect();
        dirs.sort();
        dirs.into_iter()
            .filter_map(|dir| {
                let id = dir.file_name()?.to_string_lossy().into_owned();
                let json = read_json(&dir.join(format!("{id}.json"))).unwrap_or(Value::Null);
                if json.is_null() && !GameDirProbe::looks_like_game_dir(&dir) {
                    return None;
                }
                let parent = json["inheritsFrom"].as_str().map(str::to_string);
                let profile = match &parent {
                    Some(_) => GameProfile::from_version_id(&id, versions),
                    None => Self::flat_profile(&id, &dir, versions, &json),
                };
                Some(Self { id, dir, parent, profile })
            })
            .collect()
    }

    fn flat_profile(id: &str, dir: &Path, versions: &Path, json: &Value) -> GameProfile {
        let loader = loader_from_libraries(json);
        let named = || read_json(&dir.join(DETAILS))?["jar"].as_str().filter(|v| is_game_version(v)).map(str::to_string);
        let plain = || (!json.is_null() && loader.is_none() && !id.contains(' ')).then(|| id.to_string());
        let game = jar_game_version(versions, id)
            .or_else(named)
            .or_else(|| Self::version_in_libraries(json))
            .or_else(plain)
            .or_else(|| version_token(id));
        let Some((loader, version)) = loader else { return GameProfile::new(game, None, None) };
        let own = game.as_ref().and_then(|g| version.strip_prefix(&format!("{g}-")).map(str::to_string));
        GameProfile::new(game, Some(loader), Some(own.unwrap_or(version)))
    }

    fn version_in_libraries(json: &Value) -> Option<String> {
        json["libraries"].as_array()?.iter().filter_map(|l| l["name"].as_str()).find_map(|name| {
            let mut parts = name.split(':');
            let version = match (parts.next()?, parts.next()?, parts.next()?) {
                ("net.fabricmc", "intermediary", v) => v,
                ("net.minecraftforge", "forge" | "fmlloader", v) => v.split('-').next()?,
                _ => return None,
            };
            is_game_version(version).then(|| version.to_string())
        })
    }

    fn is_pack(&self) -> bool {
        GameDirProbe::looks_like_game_dir(&self.dir)
    }

    fn pack_name(&self) -> String {
        let half = self.id.len() / 2;
        let short = match (self.id.get(..half), self.id.get(half..)) {
            (Some(a), Some(b)) if b.strip_prefix(' ') == Some(a) => a,
            _ => self.id.as_str(),
        };
        std::fs::read_dir(&self.dir)
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|e| e.file_name().to_string_lossy().strip_suffix(".zip").map(str::to_string))
            .filter(|name| name.starts_with(short))
            .min()
            .unwrap_or_else(|| short.to_string())
    }
}

impl TLauncherSource {
    fn game_roots(root: &Path) -> Vec<PathBuf> {
        if root.join(PROFILES).is_file() {
            return vec![root.to_path_buf()];
        }
        let mut out: Vec<PathBuf> = std::fs::read_dir(root)
            .into_iter()
            .flatten()
            .flatten()
            .filter(|e| {
                let name = e.file_name().to_string_lossy().into_owned();
                name.starts_with("tlauncher-") && name.ends_with(".properties")
            })
            .filter_map(|e| std::fs::read(e.path()).ok())
            .filter_map(|raw| setting(&String::from_utf8_lossy(&raw), "minecraft.gamedir"))
            .map(PathBuf::from)
            .filter(|dir| dir.is_absolute() && dir.join("versions").is_dir())
            .collect();
        let mut seen = std::collections::HashSet::new();
        out.retain(|d| seen.insert(dir_key(d)));
        out
    }

    fn scan_game(&self, root: &Path) -> Vec<FoundInstance> {
        let (packs, installed): (Vec<_>, Vec<_>) = Installed::all(&root.join("versions")).into_iter().partition(Installed::is_pack);
        let is_parent = |id: &str| installed.iter().chain(&packs).any(|i| i.parent.as_deref() == Some(id));
        let shared = installed.iter().filter(|i| !is_parent(&i.id)).map(|i| i.profile.clone()).filter(|p| p.game_version.is_some()).collect();
        let sorted = Pile::sort(root, shared);
        let key = dir_key(root);
        let mut out: Vec<FoundInstance> =
            packs.iter().map(|p| FoundInstance::new(self.kind(), &dir_key(&p.dir), &p.pack_name(), &p.dir, p.profile.clone())).collect();
        out.extend(sorted.heaps.into_iter().map(|h| FoundInstance::from_heap(self.kind(), &key, root, h.profile, h.share)));
        if !sorted.unsure.is_empty() {
            out.push(FoundInstance::unsure(self.kind(), &key, root, sorted.unsure, sorted.homes));
        }
        out
    }
}

impl LauncherSource for TLauncherSource {
    fn kind(&self) -> LauncherKind {
        LauncherKind::Tlauncher
    }

    fn default_roots(&self) -> Vec<PathBuf> {
        let mut out: Vec<PathBuf> = Vec::new();
        for base in [data_dir(), home_dir()].into_iter().flatten() {
            out.extend([".minecraft", "minecraft", ".tlauncher", "tlauncher"].iter().map(|n| base.join(n)));
        }
        out
    }

    fn read_instance(&self, _dir: &Path) -> Option<FoundInstance> {
        None
    }

    fn scan(&self, root: &Path) -> Vec<FoundInstance> {
        Self::game_roots(root).iter().flat_map(|game| self.scan_game(game)).collect()
    }
}

#[cfg(test)]
#[path = "tlauncher_tests.rs"]
mod tests;
