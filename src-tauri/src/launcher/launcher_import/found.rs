use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use serde::Serialize;

use super::profile::GameProfile;
use crate::launcher::file_copy;
use crate::launcher::paths;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum LauncherKind {
    Tlauncher,
    Legacylauncher,
    Official,
    Prism,
    Multimc,
    Curseforge,
    Modrinth,
    Atlauncher,
    Millida,
    Folder,
}

impl LauncherKind {
    pub fn key(self) -> &'static str {
        match self {
            LauncherKind::Tlauncher => "tlauncher",
            LauncherKind::Legacylauncher => "legacylauncher",
            LauncherKind::Official => "official",
            LauncherKind::Prism => "prism",
            LauncherKind::Multimc => "multimc",
            LauncherKind::Curseforge => "curseforge",
            LauncherKind::Modrinth => "modrinth",
            LauncherKind::Atlauncher => "atlauncher",
            LauncherKind::Millida => "millida",
            LauncherKind::Folder => "folder",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Share {
    pub mods: BTreeSet<String>,
    pub worlds: BTreeSet<String>,
    pub extras: BTreeSet<String>,
}

impl Share {
    pub fn is_empty(&self) -> bool {
        self.mods.is_empty() && self.worlds.is_empty()
    }

    pub fn has_mod(&self, name: &str) -> bool {
        self.mods.contains(name) || self.extras.contains(name)
    }

    pub fn absorb(&mut self, other: &Share) {
        self.mods.extend(other.mods.iter().cloned());
        self.worlds.extend(other.worlds.iter().cloned());
        self.extras.extend(other.extras.iter().cloned());
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FoundInstance {
    pub id: String,
    pub launcher: LauncherKind,
    pub name: String,
    pub game_version: Option<String>,
    pub loader: Option<String>,
    pub loader_version: Option<String>,
    pub version_guessed: bool,
    pub mods: u32,
    pub worlds: u32,
    pub path: String,
    pub imported: bool,
    pub homes: Vec<String>,
    pub unsure: Vec<String>,
    #[serde(skip)]
    pub game_dir: PathBuf,
    #[serde(skip)]
    pub launch_id: Option<String>,
    #[serde(skip)]
    pub share: Option<Share>,
    #[serde(skip)]
    pub also: Vec<String>,
}

fn is_jar(p: &Path) -> bool {
    p.extension().is_some_and(|x| x.eq_ignore_ascii_case("jar"))
}

impl FoundInstance {
    pub fn new(launcher: LauncherKind, key: &str, name: &str, game_dir: &Path, profile: GameProfile) -> Self {
        let profile = profile.fill_from(game_dir);
        let fallback = game_dir
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| "Minecraft".into());
        let name = name.trim();
        let name: String = if name.is_empty() { fallback } else { name.to_string() };
        Self {
            id: format!("{}:{}", launcher.key(), key),
            launcher,
            name: name.chars().take(100).collect(),
            launch_id: profile.launch_id(),
            game_version: profile.game_version,
            loader: profile.loader.map(|l| l.as_str().to_string()),
            loader_version: profile.loader_version,
            version_guessed: profile.guessed,
            mods: file_copy::count_entries(&game_dir.join("mods"), is_jar),
            worlds: file_copy::count_entries(&game_dir.join("saves"), |p| p.join("level.dat").is_file()),
            path: paths::path_for_display(game_dir),
            imported: false,
            homes: Vec::new(),
            unsure: Vec::new(),
            game_dir: game_dir.to_path_buf(),
            share: None,
            also: Vec::new(),
        }
    }

    pub fn from_heap(launcher: LauncherKind, key: &str, game_dir: &Path, profile: GameProfile, share: Share) -> Self {
        let launch_id = profile.launch_id();
        Self {
            id: format!("{}:{key}#{}", launcher.key(), launch_id.as_deref().unwrap_or("?")),
            launcher,
            name: profile.title(),
            launch_id,
            game_version: profile.game_version,
            loader: profile.loader.map(|l| l.as_str().to_string()),
            loader_version: profile.loader_version,
            version_guessed: false,
            mods: share.mods.len() as u32,
            worlds: share.worlds.len() as u32,
            path: paths::path_for_display(game_dir),
            imported: false,
            homes: Vec::new(),
            unsure: Vec::new(),
            game_dir: game_dir.to_path_buf(),
            share: Some(share),
            also: Vec::new(),
        }
    }

    pub fn unsure(launcher: LauncherKind, key: &str, game_dir: &Path, share: Share, homes: Vec<String>) -> Self {
        let unsure = share.worlds.iter().chain(&share.mods).cloned().collect();
        Self { homes, unsure, ..Self::from_heap(launcher, key, game_dir, GameProfile::default(), share) }
    }

    pub fn placed(mut self, launch_id: &str) -> Self {
        let profile = GameProfile::from_launch_id(launch_id);
        self.name = profile.title();
        self.launch_id = profile.launch_id();
        self.game_version = profile.game_version;
        self.loader = profile.loader.map(|l| l.as_str().to_string());
        self
    }
}
