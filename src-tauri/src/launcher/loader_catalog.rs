use std::fs;
use std::path::PathBuf;

use futures_util::future::BoxFuture;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::launcher::loader_version::{self, LoaderKind};
use crate::launcher::{forge_meta, home, neoforge_meta, paths};

const PIN_FILE: &str = "blau-loader-pin.json";
const FABRIC_META: &str = "https://meta.fabricmc.net/v2/versions/loader";
const QUILT_META: &str = "https://meta.quiltmc.org/v3/versions/loader";
const FORGE_MAVEN_META: &str = "https://maven.minecraftforge.net/net/minecraftforge/forge/maven-metadata.xml";

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct LoaderBuild {
    pub version: String,
    pub stable: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LoaderBuilds {
    pub loader: String,
    pub game: String,
    pub stable: Option<String>,
    pub latest: Option<String>,
    pub builds: Vec<LoaderBuild>,
}

pub trait LoaderSource: Sync {
    fn builds<'a>(&'a self, client: &'a reqwest::Client, game: &'a str) -> BoxFuture<'a, Result<Vec<LoaderBuild>, String>>;
}

struct FabricSource;
struct QuiltSource;
struct ForgeSource;
struct NeoForgeSource;

async fn get_json(client: &reqwest::Client, url: &str) -> Result<Value, String> {
    crate::launcher::haul::send(client.get(url))
        .await?
        .map_err(|e| e.to_string())?
        .error_for_status()
        .map_err(|e| e.to_string())?
        .json()
        .await
        .map_err(|e| e.to_string())
}

async fn get_text(client: &reqwest::Client, url: &str) -> Result<String, String> {
    crate::launcher::haul::send(client.get(url))
        .await?
        .map_err(|e| e.to_string())?
        .error_for_status()
        .map_err(|e| e.to_string())?
        .text()
        .await
        .map_err(|e| e.to_string())
}

fn meta_builds(list: &Value, stable_of: impl Fn(&Value, &str) -> bool) -> Vec<LoaderBuild> {
    list.as_array()
        .map(|items| {
            items
                .iter()
                .filter_map(|item| {
                    let loader = item.get("loader")?;
                    let version = loader.get("version")?.as_str()?.to_string();
                    let stable = stable_of(loader, &version);
                    Some(LoaderBuild { version, stable })
                })
                .collect()
        })
        .unwrap_or_default()
}

impl LoaderSource for FabricSource {
    fn builds<'a>(&'a self, client: &'a reqwest::Client, game: &'a str) -> BoxFuture<'a, Result<Vec<LoaderBuild>, String>> {
        Box::pin(async move {
            let list = get_json(client, &format!("{FABRIC_META}/{game}")).await?;
            Ok(meta_builds(&list, |loader, _| loader.get("stable").and_then(Value::as_bool).unwrap_or(false)))
        })
    }
}

impl LoaderSource for QuiltSource {
    fn builds<'a>(&'a self, client: &'a reqwest::Client, game: &'a str) -> BoxFuture<'a, Result<Vec<LoaderBuild>, String>> {
        Box::pin(async move {
            let list = get_json(client, &format!("{QUILT_META}/{game}")).await?;
            Ok(meta_builds(&list, |_, version| !version.contains('-')))
        })
    }
}

impl LoaderSource for ForgeSource {
    fn builds<'a>(&'a self, client: &'a reqwest::Client, game: &'a str) -> BoxFuture<'a, Result<Vec<LoaderBuild>, String>> {
        Box::pin(async move {
            let xml = get_text(client, FORGE_MAVEN_META).await?;
            let recommended = forge_meta::fetch_forge_promotions(client)
                .await
                .ok()
                .and_then(|p| p.get("promos")?.get(format!("{game}-recommended"))?.as_str().map(str::to_string));
            let prefix = format!("{game}-");
            Ok(neoforge_meta::parse_versions(&xml)
                .into_iter()
                .filter_map(|full| full.strip_prefix(&prefix).map(str::to_string))
                .map(|version| LoaderBuild { stable: recommended.as_deref() == Some(version.as_str()), version })
                .collect())
        })
    }
}

impl LoaderSource for NeoForgeSource {
    fn builds<'a>(&'a self, client: &'a reqwest::Client, game: &'a str) -> BoxFuture<'a, Result<Vec<LoaderBuild>, String>> {
        Box::pin(async move {
            Ok(neoforge_meta::fetch_neoforge_versions(client)
                .await?
                .into_iter()
                .filter(|v| neoforge_meta::minecraft_id_for_neoforge(v).as_deref() == Some(game))
                .map(|version| LoaderBuild { stable: neoforge_meta::is_stable(&version), version })
                .collect())
        })
    }
}

pub fn source(kind: LoaderKind) -> &'static dyn LoaderSource {
    match kind {
        LoaderKind::Fabric => &FabricSource,
        LoaderKind::Quilt => &QuiltSource,
        LoaderKind::Forge => &ForgeSource,
        LoaderKind::NeoForge => &NeoForgeSource,
    }
}

pub fn arrange(mut builds: Vec<LoaderBuild>) -> Vec<LoaderBuild> {
    builds.sort_by(|a, b| loader_version::compare(&b.version, &a.version));
    builds.dedup_by(|a, b| a.version == b.version);
    builds
}

pub async fn list(client: &reqwest::Client, loader: &str, game: &str) -> Result<LoaderBuilds, String> {
    let kind = LoaderKind::from_id(Some(loader)).ok_or_else(|| format!("Неизвестный загрузчик: {loader}"))?;
    let builds = arrange(source(kind).builds(client, game).await?);
    if builds.is_empty() {
        return Err(format!("Для Minecraft {game} нет {loader}"));
    }
    let stable = builds.iter().find(|b| b.stable).or(builds.first()).map(|b| b.version.clone());
    let latest = builds.first().map(|b| b.version.clone());
    Ok(LoaderBuilds { loader: kind.id().to_string(), game: game.to_string(), stable, latest, builds })
}

#[derive(Debug, Serialize, Deserialize)]
struct PinFile {
    version: String,
}

pub struct LoaderPin;

impl LoaderPin {
    fn path(version_id: &str) -> Result<PathBuf, String> {
        let home = home::load_home()?;
        let json = paths::version_json_path(version_id, home.minecraft_directory.as_deref())?;
        Ok(json.with_file_name(PIN_FILE))
    }

    pub fn get(version_id: &str) -> Option<String> {
        let raw = fs::read_to_string(Self::path(version_id).ok()?).ok()?;
        let pin: PinFile = serde_json::from_str(&raw).ok()?;
        Some(pin.version).filter(|v| !v.trim().is_empty())
    }

    pub fn set(version_id: &str, version: Option<&str>) -> Result<(), String> {
        let path = Self::path(version_id)?;
        match version.map(str::trim).filter(|v| !v.is_empty()) {
            Some(v) => {
                if let Some(parent) = path.parent() {
                    fs::create_dir_all(parent).map_err(|e| e.to_string())?;
                }
                let body = serde_json::to_string(&PinFile { version: v.to_string() }).map_err(|e| e.to_string())?;
                fs::write(path, body).map_err(|e| e.to_string())
            }
            None => match fs::remove_file(path) {
                Ok(()) => Ok(()),
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
                Err(e) => Err(e.to_string()),
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn build(version: &str, stable: bool) -> LoaderBuild {
        LoaderBuild { version: version.to_string(), stable }
    }

    #[test]
    fn arrange_sorts_newest_first_and_drops_duplicates() {
        let out = arrange(vec![build("0.15.1", true), build("0.16.0", false), build("0.15.1", true)]);
        let versions: Vec<_> = out.iter().map(|b| b.version.as_str()).collect();
        assert_eq!(versions, ["0.16.0", "0.15.1"]);
    }

    #[test]
    fn meta_builds_reads_stable_flag() {
        let list = serde_json::json!([
            {"loader": {"version": "0.16.0", "stable": false}},
            {"loader": {"version": "0.15.1", "stable": true}},
            {"other": 1}
        ]);
        let out = meta_builds(&list, |l, _| l.get("stable").and_then(Value::as_bool).unwrap_or(false));
        assert_eq!(out, vec![build("0.16.0", false), build("0.15.1", true)]);
    }
}
