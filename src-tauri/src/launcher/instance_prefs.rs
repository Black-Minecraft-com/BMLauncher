use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Mutex;

use serde::{Deserialize, Serialize};

use crate::launcher::paths;
use crate::launcher::retreat::Retreat;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum VersionTrack {
    Release,
    Snapshot,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum UpdateChannel {
    #[default]
    Release,
    Beta,
    Alpha,
}

impl UpdateChannel {
    fn rank(version_type: &str) -> u8 {
        match version_type {
            "alpha" => 2,
            "beta" => 1,
            _ => 0,
        }
    }

    pub fn allows(self, version_type: &str) -> bool {
        let limit = match self {
            Self::Release => 0,
            Self::Beta => 1,
            Self::Alpha => 2,
        };
        Self::rank(version_type) <= limit
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InstancePrefs {
    #[serde(default)]
    pub discord_hidden: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub track: Option<VersionTrack>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub declined_version: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub java_path: Option<String>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub java_auto: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub java_min: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub custom_icon: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub update_channel: Option<UpdateChannel>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub custom_name: Option<String>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub locked: bool,
    #[serde(default, skip_serializing_if = "InstanceOverrides::is_empty")]
    pub overrides: InstanceOverrides,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct WindowOverride {
    pub fullscreen: bool,
    pub width: Option<u32>,
    pub height: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub while_gaming: Option<Retreat>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub hide_while_gaming: bool,
    pub quit_when_game_closed: bool,
}

impl WindowOverride {
    pub fn while_gaming(&self, common: Retreat) -> Retreat {
        self.while_gaming.unwrap_or(if self.hide_while_gaming { Retreat::Tray } else { common })
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct JavaOverride {
    pub memory_mb: Option<u32>,
    pub gc: String,
    pub prealloc: bool,
    pub utf8: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ArgsOverride {
    pub custom_enabled: bool,
    pub jvm_args: String,
    pub game_args: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", tag = "kind", content = "value")]
pub enum JoinTarget {
    Server(String),
    World(String),
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct CommandsOverride {
    pub pre_launch: String,
    pub wrapper: String,
    pub post_exit: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct EnvVar {
    pub name: String,
    pub value: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct NativesOverride {
    pub glfw: Option<String>,
    pub openal: Option<String>,
    pub sdl: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct InstanceOverrides {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub window: Option<WindowOverride>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub java: Option<JavaOverride>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub args: Option<ArgsOverride>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub join: Option<JoinTarget>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub play_time_off: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub commands: Option<CommandsOverride>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub env: Option<Vec<EnvVar>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub natives: Option<NativesOverride>,
}

impl InstanceOverrides {
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }
}

impl InstancePrefs {
    fn is_default(&self) -> bool {
        !self.discord_hidden
            && self.track.is_none()
            && self.declined_version.is_none()
            && self.java_path.is_none()
            && !self.java_auto
            && self.java_min.is_none()
            && self.custom_icon.is_none()
            && self.update_channel.is_none()
            && self.custom_name.is_none()
            && !self.locked
            && self.overrides.is_empty()
    }
}

pub struct InstancePrefsStore;

static LOCK: Mutex<()> = Mutex::new(());

impl InstancePrefsStore {
    fn path() -> Result<PathBuf, String> {
        Ok(paths::launcher_instances_dir()?.join("prefs.json"))
    }

    pub(crate) fn read_all() -> HashMap<String, InstancePrefs> {
        Self::path()
            .ok()
            .and_then(|p| std::fs::read_to_string(p).ok())
            .and_then(|raw| serde_json::from_str(&raw).ok())
            .unwrap_or_default()
    }

    fn write_all(map: &HashMap<String, InstancePrefs>) -> Result<(), String> {
        let p = Self::path()?;
        let tmp = p.with_extension("tmp.json");
        let body = serde_json::to_vec_pretty(map).map_err(|e| e.to_string())?;
        std::fs::write(&tmp, body).map_err(|e| e.to_string())?;
        std::fs::rename(&tmp, &p).map_err(|e| e.to_string())
    }

    pub fn get(row_id: &str) -> InstancePrefs {
        let _guard = LOCK.lock();
        Self::read_all().remove(row_id).unwrap_or_default()
    }

    pub fn update(row_id: &str, change: impl FnOnce(&mut InstancePrefs)) -> Result<InstancePrefs, String> {
        let rid = row_id.trim();
        if rid.is_empty() {
            return Err("Пустой id".into());
        }
        let _guard = LOCK.lock();
        let mut map = Self::read_all();
        let mut prefs = map.remove(rid).unwrap_or_default();
        change(&mut prefs);
        if !prefs.is_default() {
            map.insert(rid.to_string(), prefs.clone());
        }
        Self::write_all(&map)?;
        Ok(prefs)
    }

    pub fn remove(row_id: &str) {
        let _guard = LOCK.lock();
        let mut map = Self::read_all();
        if map.remove(row_id).is_some() {
            let _ = Self::write_all(&map);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::UpdateChannel;

    #[test]
    fn release_channel_takes_only_releases() {
        assert!(UpdateChannel::Release.allows("release"));
        assert!(!UpdateChannel::Release.allows("beta"));
        assert!(!UpdateChannel::Release.allows("alpha"));
    }

    #[test]
    fn beta_channel_takes_releases_and_betas() {
        assert!(UpdateChannel::Beta.allows("release"));
        assert!(UpdateChannel::Beta.allows("beta"));
        assert!(!UpdateChannel::Beta.allows("alpha"));
    }

    #[test]
    fn alpha_channel_takes_everything() {
        assert!(UpdateChannel::Alpha.allows("alpha"));
        assert!(UpdateChannel::Alpha.allows("beta"));
        assert!(UpdateChannel::Alpha.allows("release"));
    }
}
