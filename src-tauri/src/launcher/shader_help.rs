use std::path::Path;

use serde::Serialize;
use serde_json::Value;

use crate::launcher::content::{self, InstanceTarget};
use crate::launcher::{crash_doctor, instances};

const OFF: &str = ".disabled";
const KNOWN: &[(&str, &str)] = &[("iris", "Iris"), ("oculus", "Oculus"), ("optifine", "OptiFine"), ("optifabric", "OptiFabric")];

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase", tag = "state")]
pub enum ShaderState {
    Fine { name: String },
    Off { name: String, file: String },
    #[serde(rename_all = "camelCase")]
    Missing { name: String, project_id: String },
    NoLoader,
    #[serde(rename_all = "camelCase")]
    NoMod { game_version: String },
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ShaderHelp {
    pub has_packs: bool,
    #[serde(flatten)]
    pub state: ShaderState,
}

fn has_packs(game_dir: &Path) -> bool {
    std::fs::read_dir(game_dir.join("shaderpacks")).into_iter().flatten().flatten().any(|e| {
        let name = e.file_name().to_string_lossy().to_ascii_lowercase();
        name.ends_with(".zip") || e.path().join("shaders").is_dir()
    })
}

fn shader_mod(path: &Path, lower: &str) -> Option<&'static str> {
    if let Some((_, name)) = KNOWN.iter().find(|(id, _)| id.starts_with("opti") && lower.starts_with(id)) {
        return Some(name);
    }
    crash_doctor::jar_mod_ids(path)
        .iter()
        .find_map(|(id, _)| KNOWN.iter().find(|(known, _)| known.eq_ignore_ascii_case(id)))
        .map(|(_, name)| *name)
}

fn installed(game_dir: &Path) -> Option<ShaderState> {
    let mut off = None;
    for e in std::fs::read_dir(game_dir.join("mods")).into_iter().flatten().flatten() {
        let file = e.file_name().to_string_lossy().to_string();
        let lower = file.to_ascii_lowercase();
        let disabled = lower.ends_with(OFF);
        if !lower.trim_end_matches(OFF).ends_with(".jar") {
            continue;
        }
        let Some(name) = shader_mod(&e.path(), &lower) else { continue };
        if !disabled {
            return Some(ShaderState::Fine { name: name.into() });
        }
        off = Some(ShaderState::Off { name: name.into(), file });
    }
    off
}

fn candidates(loader: &str) -> &'static [(&'static str, &'static str)] {
    match loader {
        "fabric" | "quilt" => &[("YL57xq9U", "Iris")],
        "neoforge" => &[("YL57xq9U", "Iris"), ("GchcoXML", "Oculus")],
        "forge" => &[("GchcoXML", "Oculus")],
        _ => &[],
    }
}

async fn suitable(target: &InstanceTarget, loader: &str) -> Result<ShaderState, String> {
    let client = content::http()?;
    let loaders = content::compatible_loaders(Some(loader));
    for (project_id, name) in candidates(loader) {
        let path = format!(
            "/project/{project_id}/version?game_versions={}&loaders={}",
            content::json_list(&[target.game_version.as_str()]),
            content::json_list(&loaders)
        );
        if content::api_get(&client, &path).await?.as_array().is_some_and(|v: &Vec<Value>| !v.is_empty()) {
            return Ok(ShaderState::Missing { name: name.to_string(), project_id: project_id.to_string() });
        }
    }
    Ok(ShaderState::NoMod { game_version: target.game_version.clone() })
}

fn on_disk(version_id: &str, game_dir: &Path) -> Option<ShaderState> {
    if version_id.to_ascii_lowercase().contains("optifine") {
        return Some(ShaderState::Fine { name: "OptiFine".into() });
    }
    if content::target_for_version(version_id).loader.is_none() {
        return Some(ShaderState::NoLoader);
    }
    installed(game_dir)
}

#[tauri::command]
pub async fn shader_help(row_id: String) -> Result<ShaderHelp, String> {
    let (version_id, game_dir) = instances::resolve_launch_target(row_id.trim())?;
    let target = content::target_for_version(&version_id);
    let state = match (on_disk(&version_id, &game_dir), target.loader.as_deref()) {
        (Some(state), _) => state,
        (None, Some(loader)) => suitable(&target, loader).await?,
        (None, None) => ShaderState::NoLoader,
    };
    Ok(ShaderHelp { has_packs: has_packs(&game_dir), state })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn jar(path: &Path, inner: &str, text: &str) {
        let mut zip = zip::ZipWriter::new(std::fs::File::create(path).unwrap());
        zip.start_file(inner, zip::write::SimpleFileOptions::default()).unwrap();
        zip.write_all(text.as_bytes()).unwrap();
        zip.finish().unwrap();
    }

    #[test]
    fn sees_what_the_build_has() {
        let dir = std::env::temp_dir().join(format!("bm-shader-help-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("mods")).unwrap();
        assert!(!has_packs(&dir));
        std::fs::create_dir_all(dir.join("shaderpacks")).unwrap();
        std::fs::write(dir.join("shaderpacks").join("Pack.zip.txt"), b"").unwrap();
        assert!(!has_packs(&dir));
        std::fs::write(dir.join("shaderpacks").join("Pack.zip"), b"").unwrap();
        assert!(has_packs(&dir));

        jar(&dir.join("mods").join("irises-flowers.jar"), "fabric.mod.json", r#"{"id":"irises","name":"Irises"}"#);
        assert_eq!(on_disk("26.3-fabric", &dir), None);
        assert_eq!(on_disk("26.3", &dir), Some(ShaderState::NoLoader));

        jar(&dir.join("mods").join("renamed.jar.disabled"), "fabric.mod.json", r#"{"id":"iris","name":"Iris"}"#);
        assert_eq!(on_disk("26.3-fabric", &dir), Some(ShaderState::Off { name: "Iris".into(), file: "renamed.jar.disabled".into() }));

        jar(&dir.join("mods").join("oculus.jar"), "META-INF/mods.toml", "[[mods]]\nmodId=\"oculus\"\n");
        assert_eq!(on_disk("1.20.1-forge", &dir), Some(ShaderState::Fine { name: "Oculus".into() }));
        std::fs::remove_file(dir.join("mods").join("oculus.jar")).unwrap();
        std::fs::write(dir.join("mods").join("OptiFine_1.20.1_HD_U_I6.jar"), b"").unwrap();
        assert_eq!(on_disk("1.20.1-forge", &dir), Some(ShaderState::Fine { name: "OptiFine".into() }));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn answer_is_flat_for_the_window() {
        let v = serde_json::to_value(ShaderHelp { has_packs: true, state: ShaderState::Missing { name: "Iris".into(), project_id: "YL57xq9U".into() } }).unwrap();
        assert_eq!(v, serde_json::json!({ "hasPacks": true, "state": "missing", "name": "Iris", "projectId": "YL57xq9U" }));
        let v = serde_json::to_value(ShaderState::NoMod { game_version: "1.7.10".into() }).unwrap();
        assert_eq!(v, serde_json::json!({ "state": "noMod", "gameVersion": "1.7.10" }));
    }

    #[tokio::test]
    #[ignore]
    async fn live_picks_the_right_mod() {
        for (version, want) in [("26.3-fabric", "Iris"), ("1.20.1-forge", "Oculus"), ("1.21.1-neoforge", "Iris"), ("1.20.1-neoforge", "Oculus"), ("1.20.1-quilt", "Iris")] {
            let target = content::target_for_version(version);
            let got = suitable(&target, target.loader.as_deref().unwrap()).await.unwrap();
            assert!(matches!(&got, ShaderState::Missing { name, .. } if name == want), "{version}: {got:?}");
        }
        let target = content::target_for_version("1.7.10-forge");
        assert!(matches!(suitable(&target, "forge").await.unwrap(), ShaderState::NoMod { .. }));
    }
}
