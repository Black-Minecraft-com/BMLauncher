use std::path::{Path, PathBuf};
use std::time::Duration;

use chrono::{DateTime, FixedOffset};
use serde::Serialize;
use serde_json::Value;

use crate::launcher::instance_prefs::{InstancePrefsStore, VersionTrack};
use crate::launcher::instances;
use crate::launcher::official_vanilla;
use crate::launcher::world_backup::WorldBackup;

const CHECK_TIMEOUT: Duration = Duration::from_secs(12);

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TrackOffer {
    pub row_id: String,
    pub current: String,
    pub latest: String,
    pub track: VersionTrack,
    pub has_mods: bool,
    pub backup_worlds: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TrackApplied {
    pub version: String,
    pub backup: Option<String>,
}

pub struct VersionTracker;

impl VersionTracker {
    async fn manifest() -> Result<Value, String> {
        let client = crate::launcher::net::client_builder(crate::launcher::net::Service::Minecraft)?
            .timeout(CHECK_TIMEOUT)
            .build()
            .map_err(|e| e.to_string())?;
        official_vanilla::load_or_fetch_manifest_v2(&client).await
    }

    fn released_at(root: &Value, id: &str) -> Option<DateTime<FixedOffset>> {
        root.get("versions")?
            .as_array()?
            .iter()
            .find(|v| v.get("id").and_then(Value::as_str) == Some(id))?
            .get("releaseTime")
            .and_then(Value::as_str)
            .and_then(|t| DateTime::parse_from_rfc3339(t).ok())
    }

    fn is_newer(root: &Value, candidate: &str, current: &str) -> bool {
        match (Self::released_at(root, candidate), Self::released_at(root, current)) {
            (Some(a), Some(b)) => a > b,
            (Some(_), None) => true,
            _ => false,
        }
    }

    async fn latest_for(track: VersionTrack) -> Result<String, String> {
        Self::latest_in(&Self::manifest().await?, track)
    }

    fn latest_in(root: &Value, track: VersionTrack) -> Result<String, String> {
        let key = match track {
            VersionTrack::Release => "release",
            VersionTrack::Snapshot => "snapshot",
        };
        root.get("latest")
            .and_then(|l| l.get(key))
            .and_then(|v| v.as_str())
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string)
            .ok_or_else(|| "В списке версий Mojang нет последней версии".to_string())
    }

    fn has_mods(game_dir: &Path) -> bool {
        std::fs::read_dir(game_dir.join("mods"))
            .map(|it| {
                it.flatten().any(|e| {
                    let name = e.file_name().to_string_lossy().to_lowercase();
                    name.ends_with(".jar") || name.ends_with(".jar.disabled")
                })
            })
            .unwrap_or(false)
    }

    pub async fn check(row_id: &str, current: &str, game_dir: &Path) -> Option<TrackOffer> {
        let prefs = InstancePrefsStore::get(row_id);
        let track = prefs.track?;
        let root = match Self::manifest().await {
            Ok(root) => root,
            Err(e) => {
                crate::launcher::launcher_log::append_line(&format!(
                    "Сборка {row_id}: не узнать последнюю версию ({e}) — запускаю {current}"
                ));
                return None;
            }
        };
        let latest = Self::latest_in(&root, track).ok()?;
        if latest == current
            || prefs.declined_version.as_deref() == Some(latest.as_str())
            || !Self::is_newer(&root, &latest, current)
        {
            return None;
        }
        Some(TrackOffer {
            row_id: row_id.to_string(),
            current: current.to_string(),
            latest,
            track,
            has_mods: Self::has_mods(game_dir),
            backup_worlds: track == VersionTrack::Snapshot && WorldBackup::new(game_dir).has_worlds(),
        })
    }

    pub async fn latest_version(track: VersionTrack) -> Result<String, String> {
        Self::latest_for(track)
            .await
            .map_err(|_| "Не получилось узнать последнюю версию — проверь интернет и попробуй ещё раз.".to_string())
    }

    pub async fn apply(row_id: &str, version: &str) -> Result<TrackApplied, String> {
        let version = version.trim();
        if version.is_empty() {
            return Err("Пустая версия".into());
        }
        let prefs = InstancePrefsStore::get(row_id);
        let track = prefs.track.ok_or_else(|| "Эта сборка не следит за новыми версиями".to_string())?;
        let (current, game_dir) = instances::resolve_launch_target(row_id)?;
        let backup = if track == VersionTrack::Snapshot && current != version {
            Self::backup_worlds(game_dir, current).await?
        } else {
            None
        };
        instances::set_copy_source(row_id, version)?;
        InstancePrefsStore::update(row_id, |p| p.declined_version = None)?;
        Ok(TrackApplied {
            version: version.to_string(),
            backup: backup.map(|p| crate::launcher::paths::path_for_display(&p)),
        })
    }

    async fn backup_worlds(game_dir: PathBuf, current: String) -> Result<Option<PathBuf>, String> {
        tokio::task::spawn_blocking(move || WorldBackup::new(&game_dir).create(&current))
            .await
            .map_err(|e| e.to_string())?
    }

    pub fn decline(row_id: &str, version: &str) -> Result<(), String> {
        let version = version.trim().to_string();
        if version.is_empty() {
            return Err("Пустая версия".into());
        }
        InstancePrefsStore::update(row_id, |p| p.declined_version = Some(version)).map(|_| ())
    }

    pub fn set_track(row_id: &str, track: Option<VersionTrack>) -> Result<(), String> {
        if track.is_some() {
            let source = instances::copy_source(row_id)?
                .ok_or_else(|| "Следить за новыми версиями может только своя сборка".to_string())?;
            if official_vanilla::loader_base_game_id(&source).is_some() {
                return Err("Следить за новыми версиями может только сборка без загрузчика модов".into());
            }
        }
        InstancePrefsStore::update(row_id, |p| {
            p.track = track;
            p.declined_version = None;
        })
        .map(|_| ())
    }
}
