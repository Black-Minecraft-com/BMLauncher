use std::path::{Path, PathBuf};

use super::{data_dir, dir_key, home_dir, read_json, LauncherSource};
use crate::launcher::launcher_import::found::{FoundInstance, LauncherKind};
use crate::launcher::launcher_import::profile::{GameProfile, Loader};

pub struct PrismSource {
    kind: LauncherKind,
    app_names: &'static [&'static str],
    config_names: &'static [&'static str],
}

impl PrismSource {
    pub fn prism() -> Self {
        Self {
            kind: LauncherKind::Prism,
            app_names: &["PrismLauncher", "PolyMC"],
            config_names: &["prismlauncher.cfg", "polymc.cfg"],
        }
    }

    pub fn multimc() -> Self {
        Self {
            kind: LauncherKind::Multimc,
            app_names: &["MultiMC"],
            config_names: &["multimc.cfg"],
        }
    }

    fn cfg_value(raw: &str, key: &str) -> Option<String> {
        raw.lines()
            .filter_map(|l| l.split_once('='))
            .find(|(k, _)| k.trim() == key)
            .map(|(_, v)| v.trim().to_string())
            .filter(|v| !v.is_empty())
    }

    fn profile_of(instance_dir: &Path) -> GameProfile {
        let Some(pack) = read_json(&instance_dir.join("mmc-pack.json")) else {
            return GameProfile::default();
        };
        let mut game = None;
        let mut loader = None;
        let mut loader_version = None;
        for c in pack["components"].as_array().into_iter().flatten() {
            let uid = c["uid"].as_str().unwrap_or_default();
            let version = c["version"].as_str().or_else(|| c["cachedVersion"].as_str()).map(str::to_string);
            let found = match uid {
                "net.minecraft" => {
                    game = version;
                    continue;
                }
                "net.fabricmc.fabric-loader" => Loader::Fabric,
                "org.quiltmc.quilt-loader" => Loader::Quilt,
                "net.minecraftforge" => Loader::Forge,
                "net.neoforged" => Loader::NeoForge,
                _ => continue,
            };
            loader = Some(found);
            loader_version = version;
        }
        GameProfile::new(game, loader, loader_version)
    }
}

impl LauncherSource for PrismSource {
    fn kind(&self) -> LauncherKind {
        self.kind
    }

    fn default_roots(&self) -> Vec<PathBuf> {
        let mut out: Vec<PathBuf> = Vec::new();
        for name in self.app_names {
            out.extend(data_dir().map(|d| d.join(name)));
            if let Some(home) = home_dir() {
                for sub in ["", "Desktop", "Downloads", "Documents", "Games"] {
                    out.push(home.join(sub).join(name));
                }
            }
            if let Some(local) = dirs::data_local_dir() {
                out.push(local.join("Programs").join(name));
            }
            if cfg!(windows) {
                out.push(PathBuf::from(format!("C:\\{name}")));
            }
        }
        out
    }

    fn containers(&self, root: &Path) -> Vec<PathBuf> {
        let custom = self
            .config_names
            .iter()
            .find_map(|n| std::fs::read_to_string(root.join(n)).ok())
            .and_then(|raw| Self::cfg_value(&raw, "InstanceDir"))
            .map(|dir| {
                let p = PathBuf::from(&dir);
                if p.is_absolute() { p } else { root.join(p) }
            });
        let mut out: Vec<PathBuf> = custom.into_iter().collect();
        out.push(root.join("instances"));
        out.push(root.to_path_buf());
        out
    }

    fn read_instance(&self, dir: &Path) -> Option<FoundInstance> {
        let cfg = std::fs::read_to_string(dir.join("instance.cfg")).ok()?;
        let game_dir = [".minecraft", "minecraft"].iter().map(|n| dir.join(n)).find(|p| p.is_dir())?;
        let name = Self::cfg_value(&cfg, "name").unwrap_or_default();
        Some(FoundInstance::new(self.kind, &dir_key(dir), &name, &game_dir, Self::profile_of(dir)))
    }
}
