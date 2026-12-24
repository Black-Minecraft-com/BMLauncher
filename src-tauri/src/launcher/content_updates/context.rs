use std::fs;
use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::Mutex;

use crate::launcher::content::{self, InstanceTarget};
use crate::launcher::content_scan::{ContentFile, ContentKind, ContentScanner};
use crate::launcher::home;
use crate::launcher::instance_prefs::{InstancePrefsStore, UpdateChannel};
use crate::launcher::instances;
use crate::launcher::loader_version::LoaderKind;
use crate::launcher::paths;

pub struct InstanceContext {
    pub version_id: String,
    pub game_dir: PathBuf,
    pub target: InstanceTarget,
    pub loader: Option<LoaderKind>,
    pub channel: UpdateChannel,
}

impl InstanceContext {
    pub fn load(row_id: &str) -> Result<Self, String> {
        let (version_id, game_dir) = instances::resolve_launch_target(row_id)?;
        let target = content::target_for_version(&version_id);
        let loader = LoaderKind::from_id(target.loader.as_deref());
        Ok(Self {
            version_id,
            game_dir,
            target,
            loader,
            channel: InstancePrefsStore::get(row_id).update_channel.unwrap_or_default(),
        })
    }

    pub fn profile_path(&self) -> Result<PathBuf, String> {
        let home = home::load_home()?;
        paths::version_json_path(&self.version_id, home.minecraft_directory.as_deref())
    }

    pub fn installed_loader_version(&self) -> Option<String> {
        let kind = self.loader?;
        let raw = fs::read_to_string(self.profile_path().ok()?).ok()?;
        kind.installed_version(&serde_json::from_str(&raw).ok()?)
    }

    pub(super) fn loader_filter(&self, kind: ContentKind, current: &[String]) -> Vec<String> {
        match kind {
            ContentKind::Datapack => vec!["datapack".into()],
            ContentKind::Mod => {
                let compatible = content::compatible_loaders(self.target.loader.as_deref());
                let shared: Vec<String> = current
                    .iter()
                    .filter(|l| compatible.contains(&l.as_str()) || l.as_str() == "datapack")
                    .cloned()
                    .collect();
                if shared.is_empty() {
                    compatible.iter().map(|l| l.to_string()).collect()
                } else {
                    shared
                }
            }
            ContentKind::Resourcepack if current.is_empty() => vec!["minecraft".into()],
            ContentKind::Resourcepack | ContentKind::Shader => current.to_vec(),
        }
    }

    pub(super) async fn scan_all(&self) -> Result<Vec<ContentFile>, String> {
        let dir = self.game_dir.clone();
        tokio::task::spawn_blocking(move || ContentScanner::new(&dir).scan_all())
            .await
            .map_err(|e| e.to_string())
    }

    pub(super) async fn scan_paths(&self, rels: Vec<String>) -> Result<Vec<ContentFile>, String> {
        let dir = self.game_dir.clone();
        tokio::task::spawn_blocking(move || ContentScanner::new(&dir).scan_some(&rels))
            .await
            .map_err(|e| e.to_string())
    }
}

pub(crate) struct RowLock(String);

static BUSY_ROWS: Mutex<Option<HashSet<String>>> = Mutex::new(None);

impl RowLock {
    pub(crate) fn acquire(row_id: &str) -> Result<Self, String> {
        let mut guard = BUSY_ROWS.lock().map_err(|_| "Не удалось начать обновление".to_string())?;
        if !guard.get_or_insert_with(HashSet::new).insert(row_id.to_string()) {
            return Err("Эта сборка уже обновляется — подожди немного".into());
        }
        Ok(Self(row_id.to_string()))
    }
}

impl Drop for RowLock {
    fn drop(&mut self) {
        if let Ok(mut guard) = BUSY_ROWS.lock() {
            if let Some(set) = guard.as_mut() {
                set.remove(&self.0);
            }
        }
    }
}
