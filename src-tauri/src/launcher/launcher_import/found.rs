use std::path::{Path, PathBuf};

use serde::Serialize;

use super::profile::GameProfile;
use crate::launcher::file_copy;
use crate::launcher::paths;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum LauncherKind {
    Official,
    Prism,
    Multimc,
    Curseforge,
    Modrinth,
    Atlauncher,
    Folder,
}

impl LauncherKind {
    pub fn key(self) -> &'static str {
        match self {
            LauncherKind::Official => "official",
            LauncherKind::Prism => "prism",
            LauncherKind::Multimc => "multimc",
            LauncherKind::Curseforge => "curseforge",
            LauncherKind::Modrinth => "modrinth",
            LauncherKind::Atlauncher => "atlauncher",
            LauncherKind::Folder => "folder",
        }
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
    #[serde(skip)]
    pub game_dir: PathBuf,
    #[serde(skip)]
    pub launch_id: Option<String>,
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
            game_dir: game_dir.to_path_buf(),
        }
    }
}
