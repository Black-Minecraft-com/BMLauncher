use std::path::{Path, PathBuf};

use super::{data_dir, dir_key, home_dir, read_json, LauncherSource};
use crate::launcher::launcher_import::found::{FoundInstance, LauncherKind};
use crate::launcher::launcher_import::pile::{Heap, Pile};
use crate::launcher::launcher_import::profile::{world_version, GameDirProbe, GameProfile};

const PROFILES: &str = "tlauncher_profiles.json";
const SETTINGS: &[&str] = &["tl.properties", "legacy.properties", "legacy/Minecraft/tl.properties"];

pub struct LegacyLauncherSource;

struct Installed {
    id: String,
    family: Option<String>,
    parent: Option<String>,
    profile: GameProfile,
}

impl Installed {
    fn all(versions: &Path) -> Vec<Self> {
        let mut dirs: Vec<PathBuf> = std::fs::read_dir(versions).into_iter().flatten().flatten().map(|e| e.path()).collect();
        dirs.sort();
        dirs.iter()
            .filter_map(|dir| {
                let id = dir.file_name()?.to_string_lossy().into_owned();
                let json = read_json(&dir.join(format!("{id}.json")))?;
                Some(Self {
                    family: json["family"].as_str().map(str::to_string),
                    parent: json["inheritsFrom"].as_str().map(str::to_string),
                    profile: GameProfile::from_version_id(&id, versions),
                    id,
                })
            })
            .collect()
    }
}

pub(super) fn setting(text: &str, key: &str) -> Option<String> {
    let line = text.lines().map(str::trim_start).find(|l| l.strip_prefix(key).is_some_and(|r| r.trim_start().starts_with('=')))?;
    let raw = line.split_once('=')?.1.trim_start();
    let mut out: Vec<u16> = Vec::new();
    let mut chars = raw.chars();
    while let Some(c) = chars.next() {
        if c != '\\' {
            out.extend(c.encode_utf16(&mut [0; 2]).iter());
            continue;
        }
        match chars.next()? {
            'u' => {
                let code: String = chars.by_ref().take(4).collect();
                out.push(u16::from_str_radix(&code, 16).ok()?);
            }
            other => out.extend(other.encode_utf16(&mut [0; 2]).iter()),
        }
    }
    let value = String::from_utf16(&out).ok()?;
    (!value.trim().is_empty()).then_some(value)
}

impl LegacyLauncherSource {
    fn is_game_root(dir: &Path) -> bool {
        dir.join(PROFILES).is_file()
    }

    fn game_roots(root: &Path) -> Vec<PathBuf> {
        if Self::is_game_root(root) {
            return vec![root.to_path_buf()];
        }
        let mut out: Vec<PathBuf> = Vec::new();
        for file in SETTINGS {
            let path = root.join(file);
            let Ok(raw) = std::fs::read(&path) else { continue };
            let near = path.parent().unwrap_or(root).to_path_buf();
            if let Some(dir) = setting(&String::from_utf8_lossy(&raw), "minecraft.gamedir") {
                out.push(near.join(dir));
            }
            out.push(near.join("game"));
        }
        let mut seen = std::collections::HashSet::new();
        out.retain(|d| Self::is_game_root(d) && seen.insert(dir_key(d)));
        out
    }

    fn last_played(dir: &Path, versions: &Path, heaps: &[Heap]) -> usize {
        let played = std::fs::read_to_string(dir.join("options.txt"))
            .ok()
            .and_then(|text| text.lines().find_map(|l| l.strip_prefix("version:")?.trim().parse::<i64>().ok()));
        let Some(played) = played else { return 0 };
        heaps
            .iter()
            .position(|h| h.profile.game_version.as_deref().and_then(|v| world_version(versions, v)) == Some(played))
            .unwrap_or(0)
    }

    fn sorted(&self, dir: &Path, installed: Vec<GameProfile>, family_of: Option<&Path>) -> Vec<FoundInstance> {
        let sorted = Pile::sort(dir, installed);
        let key = dir_key(dir);
        let filled = sorted.heaps.iter().any(|h| !h.share.is_empty());
        let last = family_of.map_or(0, |versions| Self::last_played(dir, versions, &sorted.heaps));
        let mut out: Vec<FoundInstance> = sorted
            .heaps
            .into_iter()
            .enumerate()
            .filter(|(i, h)| family_of.is_none() || if filled { !h.share.is_empty() } else { *i == last })
            .map(|(_, h)| FoundInstance::from_heap(self.kind(), &key, dir, h.profile, h.share))
            .collect();
        if !sorted.unsure.is_empty() {
            out.push(FoundInstance::unsure(self.kind(), &key, dir, sorted.unsure, sorted.homes));
        }
        out
    }

    fn separate(&self, dir: &Path, versions: &Path, installed: &[Installed]) -> Vec<FoundInstance> {
        if !GameDirProbe::looks_like_game_dir(dir) {
            return Vec::new();
        }
        let name = dir.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        if let Some(own) = installed.iter().find(|i| i.id == name && i.family.as_ref() != Some(&name)) {
            return vec![FoundInstance::new(self.kind(), &dir_key(dir), &own.profile.title(), dir, own.profile.clone())];
        }
        let family: Vec<&Installed> = installed.iter().filter(|i| i.family.as_ref() == Some(&name) || i.id == name).collect();
        let found = self.sorted(dir, Self::profiles(&family), Some(versions));
        if found.is_empty() {
            return vec![FoundInstance::new(self.kind(), &dir_key(dir), &name, dir, GameProfile::default())];
        }
        found
    }

    fn profiles(list: &[&Installed]) -> Vec<GameProfile> {
        list.iter()
            .filter(|i| !list.iter().any(|other| other.parent.as_ref() == Some(&i.id)))
            .map(|i| i.profile.clone())
            .collect()
    }

    fn scan_game(&self, root: &Path) -> Vec<FoundInstance> {
        let versions = root.join("versions");
        let installed = Installed::all(&versions);
        let mut homes: Vec<PathBuf> =
            std::fs::read_dir(root.join("home")).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.is_dir()).collect();
        homes.sort();
        let separate: Vec<FoundInstance> = homes.iter().flat_map(|dir| self.separate(dir, &versions, &installed)).collect();
        let shared = self.sorted(root, Self::profiles(&installed.iter().collect::<Vec<_>>()), (!separate.is_empty()).then_some(versions.as_path()));
        let filled = shared.iter().any(|f| f.mods > 0 || f.worlds > 0);
        if separate.is_empty() || filled || root.join("options.txt").is_file() {
            shared.into_iter().chain(separate).collect()
        } else {
            separate
        }
    }
}

impl LauncherSource for LegacyLauncherSource {
    fn kind(&self) -> LauncherKind {
        LauncherKind::Legacylauncher
    }

    fn default_roots(&self) -> Vec<PathBuf> {
        let mut out: Vec<PathBuf> = Vec::new();
        for base in [data_dir(), home_dir()].into_iter().flatten() {
            out.extend([".tlauncher", "tlauncher", ".minecraft", "minecraft"].iter().map(|n| base.join(n)));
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
#[path = "legacylauncher_tests.rs"]
mod tests;
