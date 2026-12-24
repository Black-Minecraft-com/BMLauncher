use std::path::{Path, PathBuf};

use super::{dir_key, LauncherSource};
use crate::launcher::launcher_import::found::{FoundInstance, LauncherKind};
use crate::launcher::launcher_import::profile::{GameDirProbe, GameProfile};

pub struct FolderSource;

impl FolderSource {
    fn game_dir_in(dir: &Path) -> Option<PathBuf> {
        if GameDirProbe::looks_like_game_dir(dir) {
            return Some(dir.to_path_buf());
        }
        [".minecraft", "minecraft"]
            .iter()
            .map(|n| dir.join(n))
            .find(|p| GameDirProbe::looks_like_game_dir(p))
    }
}

impl LauncherSource for FolderSource {
    fn kind(&self) -> LauncherKind {
        LauncherKind::Folder
    }

    fn default_roots(&self) -> Vec<PathBuf> {
        Vec::new()
    }

    fn read_instance(&self, dir: &Path) -> Option<FoundInstance> {
        let game_dir = Self::game_dir_in(dir)?;
        let name = dir.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        Some(FoundInstance::new(self.kind(), &dir_key(&game_dir), &name, &game_dir, GameProfile::default()))
    }
}
