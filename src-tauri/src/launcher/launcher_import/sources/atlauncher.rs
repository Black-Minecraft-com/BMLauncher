use std::path::{Path, PathBuf};

use super::{data_dir, dir_key, read_json, LauncherSource};
use crate::launcher::launcher_import::found::{FoundInstance, LauncherKind};
use crate::launcher::launcher_import::profile::{GameProfile, Loader};

pub struct AtLauncherSource;

impl LauncherSource for AtLauncherSource {
    fn kind(&self) -> LauncherKind {
        LauncherKind::Atlauncher
    }

    fn default_roots(&self) -> Vec<PathBuf> {
        data_dir().map(|d| d.join("ATLauncher")).into_iter().collect()
    }

    fn containers(&self, root: &Path) -> Vec<PathBuf> {
        vec![root.join("instances"), root.to_path_buf()]
    }

    fn read_instance(&self, dir: &Path) -> Option<FoundInstance> {
        let json = read_json(&dir.join("instance.json"))?;
        let launcher = json.get("launcher")?;
        let loader = &launcher["loaderVersion"];
        let profile = GameProfile::new(
            json["id"].as_str().map(str::to_string),
            loader["type"].as_str().and_then(Loader::parse),
            loader["version"].as_str().map(str::to_string),
        );
        let name = launcher["name"].as_str().unwrap_or_default().to_string();
        Some(FoundInstance::new(self.kind(), &dir_key(dir), &name, dir, profile))
    }
}
