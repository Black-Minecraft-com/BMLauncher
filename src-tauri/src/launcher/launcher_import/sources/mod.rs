mod atlauncher;
mod curseforge;
mod folder;
mod legacylauncher;
mod millida;
mod modrinth;
mod official;
mod prism;
mod tlauncher;

use std::path::{Path, PathBuf};

use super::found::{FoundInstance, LauncherKind};

pub use folder::FolderSource;

pub trait LauncherSource: Send + Sync {
    fn kind(&self) -> LauncherKind;

    fn default_roots(&self) -> Vec<PathBuf>;

    fn containers(&self, root: &Path) -> Vec<PathBuf> {
        vec![root.to_path_buf()]
    }

    fn read_instance(&self, dir: &Path) -> Option<FoundInstance>;

    fn scan(&self, root: &Path) -> Vec<FoundInstance> {
        if let Some(single) = self.read_instance(root) {
            return vec![single];
        }
        let mut out = Vec::new();
        for container in self.containers(root) {
            let Ok(entries) = std::fs::read_dir(&container) else { continue };
            let mut dirs: Vec<PathBuf> = entries.flatten().map(|e| e.path()).filter(|p| p.is_dir()).collect();
            dirs.sort();
            out.extend(dirs.iter().filter_map(|d| self.read_instance(d)));
            if !out.is_empty() {
                break;
            }
        }
        out
    }
}

pub fn all() -> Vec<Box<dyn LauncherSource>> {
    vec![
        Box::new(tlauncher::TLauncherSource),
        Box::new(legacylauncher::LegacyLauncherSource),
        Box::new(official::OfficialSource),
        Box::new(prism::PrismSource::prism()),
        Box::new(prism::PrismSource::multimc()),
        Box::new(curseforge::CurseForgeSource),
        Box::new(millida::MillidaSource),
        Box::new(modrinth::ModrinthSource),
        Box::new(atlauncher::AtLauncherSource),
    ]
}

pub(super) fn home_dir() -> Option<PathBuf> {
    dirs::home_dir()
}

pub(super) fn data_dir() -> Option<PathBuf> {
    dirs::data_dir()
}

pub(super) fn read_json(path: &Path) -> Option<serde_json::Value> {
    let raw = std::fs::read_to_string(path).ok()?;
    serde_json::from_str(raw.trim_start_matches('\u{feff}')).ok()
}

pub(super) fn dir_key(dir: &Path) -> String {
    std::fs::canonicalize(dir)
        .map(|p| crate::launcher::paths::path_for_display(&p))
        .unwrap_or_else(|_| crate::launcher::paths::path_for_display(dir))
}
