use serde::Serialize;

use crate::launcher::instances;

const LOADERS: &[&str] = &["neoforge", "fabric", "quilt", "forge"];

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InstanceTarget {
    pub game_version: String,
    pub loader: Option<String>,
}

impl InstanceTarget {
    pub(crate) fn label(&self) -> String {
        let loader = match self.loader.as_deref() {
            Some("neoforge") => " NeoForge",
            Some("forge") => " Forge",
            Some("fabric") => " Fabric",
            Some("quilt") => " Quilt",
            _ => "",
        };
        format!("{}{loader}", self.game_version)
    }
}

pub fn target_for_version(version_id: &str) -> InstanceTarget {
    for loader in LOADERS {
        if let Some(base) = version_id.strip_suffix(&format!("-{loader}")) {
            return InstanceTarget {
                game_version: base.to_string(),
                loader: Some((*loader).to_string()),
            };
        }
    }
    InstanceTarget {
        game_version: version_id.to_string(),
        loader: None,
    }
}

pub(crate) fn compatible_loaders(loader: Option<&str>) -> Vec<&'static str> {
    match loader {
        Some("quilt") => vec!["quilt", "fabric"],
        Some("fabric") => vec!["fabric"],
        Some("forge") => vec!["forge"],
        Some("neoforge") => vec!["neoforge"],
        _ => vec![],
    }
}

pub(crate) fn folder_for(project_type: &str) -> Result<&'static str, String> {
    match project_type {
        "mod" => Ok("mods"),
        "resourcepack" => Ok("resourcepacks"),
        "shader" => Ok("shaderpacks"),
        other => Err(format!("Такой тип пока не ставится: {other}")),
    }
}

pub fn instance_target(row_id: &str) -> Result<InstanceTarget, String> {
    let (vid, _) = instances::resolve_launch_target(row_id)?;
    Ok(target_for_version(&vid))
}
