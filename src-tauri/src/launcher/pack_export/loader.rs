use serde_json::{Map, Value};

use crate::launcher::content;
use crate::launcher::home;
use crate::launcher::paths;

#[derive(Debug, Clone)]
pub struct GameStack {
    pub minecraft: String,
    pub loader: Option<String>,
    pub loader_version: Option<String>,
}

const LIBRARY_PREFIXES: &[(&str, &str)] = &[
    ("fabric", "net.fabricmc:fabric-loader:"),
    ("quilt", "org.quiltmc:quilt-loader:"),
    ("neoforge", "net.neoforged:neoforge:"),
    ("neoforge", "net.neoforged:forge:"),
    ("forge", "net.minecraftforge:forge:"),
];

const ARG_FLAGS: &[(&str, &str)] = &[("neoforge", "--fml.neoForgeVersion"), ("forge", "--fml.forgeVersion")];

impl GameStack {
    pub fn for_version(version_id: &str) -> Self {
        let target = content::target_for_version(version_id);
        let loader_version = target.loader.as_deref().and_then(|l| {
            let h = home::load_home().ok()?;
            let path = paths::version_json_path(version_id, h.minecraft_directory.as_deref()).ok()?;
            let raw = std::fs::read_to_string(path).ok()?;
            let json: Value = serde_json::from_str(&raw).ok()?;
            loader_version_in(&json, l, &target.game_version)
        });
        Self { minecraft: target.game_version, loader: target.loader, loader_version }
    }

    pub fn index_key(&self) -> Option<&'static str> {
        match self.loader.as_deref()? {
            "fabric" => Some("fabric-loader"),
            "quilt" => Some("quilt-loader"),
            "forge" => Some("forge"),
            "neoforge" => Some("neoforge"),
            _ => None,
        }
    }

    pub fn dependencies(&self) -> Result<Map<String, Value>, String> {
        let mut deps = Map::new();
        deps.insert("minecraft".into(), Value::String(self.minecraft.clone()));
        if let Some(key) = self.index_key() {
            let v = self
                .loader_version
                .clone()
                .ok_or("Не нашёл версию загрузчика — запусти сборку один раз и попробуй снова")?;
            deps.insert(key.into(), Value::String(v));
        }
        Ok(deps)
    }
}

fn strip_game_prefix(v: &str, mc: &str) -> String {
    let v = v.split(':').next().unwrap_or(v);
    v.strip_prefix(&format!("{mc}-")).unwrap_or(v).to_string()
}

pub fn loader_version_in(json: &Value, loader: &str, mc: &str) -> Option<String> {
    let from_libs = json["libraries"].as_array().into_iter().flatten().find_map(|lib| {
        let name = lib["name"].as_str()?;
        LIBRARY_PREFIXES
            .iter()
            .filter(|(l, _)| *l == loader)
            .find_map(|(_, prefix)| name.strip_prefix(prefix))
            .map(|rest| strip_game_prefix(rest, mc))
    });
    let from_args = || {
        let args: Vec<&str> = json["arguments"]["game"].as_array()?.iter().filter_map(Value::as_str).collect();
        ARG_FLAGS
            .iter()
            .filter(|(l, _)| *l == loader)
            .find_map(|(_, flag)| args.windows(2).find(|w| w[0] == *flag).map(|w| w[1].to_string()))
    };
    from_libs.or_else(from_args).filter(|v| !v.trim().is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn reads_loader_versions() {
        let fabric = json!({ "libraries": [{ "name": "org.ow2.asm:asm:9.10" }, { "name": "net.fabricmc:fabric-loader:0.20.1" }] });
        assert_eq!(loader_version_in(&fabric, "fabric", "26.3").as_deref(), Some("0.20.1"));
        let forge = json!({ "libraries": [{ "name": "net.minecraftforge:forge:1.20.1-47.2.0:universal" }] });
        assert_eq!(loader_version_in(&forge, "forge", "1.20.1").as_deref(), Some("47.2.0"));
        let neo = json!({ "arguments": { "game": ["--fml.neoForgeVersion", "21.1.77"] } });
        assert_eq!(loader_version_in(&neo, "neoforge", "1.21.1").as_deref(), Some("21.1.77"));
        assert_eq!(loader_version_in(&json!({}), "quilt", "1.20.1"), None);
    }
}
