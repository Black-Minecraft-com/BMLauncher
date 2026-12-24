use std::path::Path;

use serde::Serialize;

use crate::launcher::{instance_lock, launcher_log};

use super::manifest::{ContentManifest, load_manifest, save_manifest};

const MODS: &str = "mods";

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct GoneMod {
    pub(crate) project: String,
    pub(crate) version: String,
    pub(crate) name: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GoneOffer {
    pub row_id: String,
    pub names: Vec<String>,
}

fn plain_name(file: &str) -> String {
    let stem = file.strip_suffix(".jar").unwrap_or(file);
    let bytes = stem.as_bytes();
    let version = (1..bytes.len()).find(|&i| bytes[i].is_ascii_digit() && matches!(bytes[i - 1], b'-' | b'_' | b' ' | b'+'));
    let name = version.map_or(stem, |i| &stem[..i - 1]).trim_matches(['-', '_', ' ', '+']);
    if name.is_empty() { stem.to_string() } else { name.to_string() }
}

fn jars(game_dir: &Path) -> Vec<String> {
    let Ok(dir) = std::fs::read_dir(game_dir.join(MODS)) else { return Vec::new() };
    dir.flatten().map(|e| e.file_name().to_string_lossy().trim_end_matches(".disabled").to_string()).collect()
}

fn missing(manifest: &ContentManifest, game_dir: &Path) -> Vec<GoneMod> {
    let here: Vec<String> = jars(game_dir).iter().map(|f| plain_name(f).to_lowercase()).collect();
    let mut gone: Vec<GoneMod> = manifest
        .projects
        .iter()
        .filter(|(_, e)| e.folder == MODS && !e.dependency && e.file_on_disk(game_dir).is_none())
        .map(|(key, e)| GoneMod { project: key.clone(), version: e.version_id.clone(), name: plain_name(&e.file_name) })
        .filter(|g| !here.contains(&g.name.to_lowercase()))
        .collect();
    gone.sort_by(|a, b| a.name.cmp(&b.name));
    gone
}

pub(crate) fn gone_mods(game_dir: &Path) -> Vec<GoneMod> {
    missing(&load_manifest(game_dir), game_dir)
}

pub(crate) fn gone_offer(row_id: &str, game_dir: &Path) -> Option<GoneOffer> {
    if instance_lock::is_locked(row_id) {
        return None;
    }
    let names: Vec<String> = gone_mods(game_dir).into_iter().map(|g| g.name).collect();
    if names.is_empty() {
        return None;
    }
    launcher_log::append_line(&format!("Сборка {row_id}: из папки модов пропало то, что ставил лаунчер: {}", names.join(", ")));
    Some(GoneOffer { row_id: row_id.to_string(), names })
}

pub(crate) fn forget_gone(game_dir: &Path) -> Result<(), String> {
    let mut manifest = load_manifest(game_dir);
    for gone in missing(&manifest, game_dir) {
        manifest.projects.remove(&gone.project);
    }
    save_manifest(game_dir, &manifest)
}

#[cfg(test)]
mod tests {
    use super::super::manifest::InstalledEntry;
    use std::path::PathBuf;

    use super::*;

    struct Build(PathBuf);

    impl Build {
        fn path(&self) -> &Path {
            &self.0
        }
    }

    impl Drop for Build {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn build(tag: &str, files: &[&str]) -> Build {
        let dir = Build(std::env::temp_dir().join(format!("bm-gone-{tag}-{}", std::process::id())));
        std::fs::create_dir_all(dir.path().join(MODS)).unwrap();
        for f in files {
            std::fs::write(dir.path().join(MODS).join(f), b"jar").unwrap();
        }
        let mut manifest = ContentManifest::default();
        for (key, file, dependency) in [("pack", "MTS Official Pack-1.21.1-V30.jar", false), ("core", "Immersive-Vehicles-1.21.1-25.0.0.jar", true)] {
            let entry = InstalledEntry {
                version_id: "v".into(),
                file_name: file.into(),
                folder: MODS.into(),
                dependency,
                requires: None,
                game_version: None,
                loader: None,
            };
            manifest.put(key.into(), entry);
        }
        save_manifest(dir.path(), &manifest).unwrap();
        dir
    }

    #[test]
    fn a_mod_the_player_installed_is_missed_when_its_file_is_gone() {
        let dir = build("core", &["Immersive-Vehicles-1.21.1-25.0.0.jar"]);
        let gone = gone_mods(dir.path());
        assert_eq!(gone.len(), 1);
        assert_eq!((gone[0].project.as_str(), gone[0].name.as_str()), ("pack", "MTS Official Pack"));
    }

    #[test]
    fn a_disabled_or_hand_updated_mod_is_not_missed() {
        assert!(gone_mods(build("off", &["MTS Official Pack-1.21.1-V30.jar.disabled"]).path()).is_empty());
        assert!(gone_mods(build("new", &["MTS Official Pack-1.21.1-V31.jar"]).path()).is_empty());
    }

    #[test]
    fn a_no_is_remembered_and_other_mods_stay_known() {
        let dir = build("no", &[]);
        forget_gone(dir.path()).unwrap();
        assert!(gone_mods(dir.path()).is_empty());
        assert!(load_manifest(dir.path()).projects.contains_key("core"));
    }
}
