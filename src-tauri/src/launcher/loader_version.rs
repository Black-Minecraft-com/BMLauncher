use std::cmp::Ordering;
use std::io::{Cursor, Read};

use serde::Serialize;
use serde_json::Value;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LoaderKind {
    Fabric,
    Quilt,
    Forge,
    NeoForge,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LoaderNeed {
    pub loader: String,
    pub required: String,
    pub installed: Option<String>,
}

impl LoaderKind {
    pub fn from_id(id: Option<&str>) -> Option<Self> {
        match id? {
            "fabric" => Some(Self::Fabric),
            "quilt" => Some(Self::Quilt),
            "forge" => Some(Self::Forge),
            "neoforge" => Some(Self::NeoForge),
            _ => None,
        }
    }

    pub fn id(self) -> &'static str {
        match self {
            Self::Fabric => "fabric",
            Self::Quilt => "quilt",
            Self::Forge => "forge",
            Self::NeoForge => "neoforge",
        }
    }

    pub fn installed_version(self, profile: &Value) -> Option<String> {
        match self {
            Self::Fabric => library_version(profile, "net.fabricmc:fabric-loader:"),
            Self::Quilt => library_version(profile, "org.quiltmc:quilt-loader:"),
            Self::NeoForge => game_argument(profile, "--fml.neoForgeVersion")
                .or_else(|| library_version(profile, "net.neoforged:neoforge:")),
            Self::Forge => game_argument(profile, "--fml.forgeVersion").or_else(|| {
                ["net.minecraftforge:forge:", "net.minecraftforge:fmlcore:"]
                    .iter()
                    .find_map(|p| library_version(profile, p))
                    .map(|v| v.split_once('-').map(|(_, rest)| rest.to_string()).unwrap_or(v))
            }),
        }
    }

    pub fn required_by_jar(self, jar: &[u8]) -> Option<String> {
        let mut archive = zip::ZipArchive::new(Cursor::new(jar)).ok()?;
        let mut read = |name: &str| -> Option<String> {
            let mut entry = archive.by_name(name).ok()?;
            let mut out = String::new();
            entry.read_to_string(&mut out).ok()?;
            Some(out)
        };
        match self {
            Self::Fabric => {
                let json: Value = serde_json::from_str(&read("fabric.mod.json")?).ok()?;
                predicate_min(&json["depends"]["fabricloader"])
            }
            Self::Quilt => {
                let json: Value = serde_json::from_str(&read("quilt.mod.json")?).ok()?;
                json["quilt_loader"]["depends"]
                    .as_array()?
                    .iter()
                    .find(|d| d["id"].as_str() == Some("quilt_loader"))
                    .and_then(|d| predicate_min(&d["versions"]))
            }
            Self::Forge => toml_dependency_range(&read("META-INF/mods.toml")?, "forge").and_then(|r| maven_min(&r)),
            Self::NeoForge => read("META-INF/neoforge.mods.toml")
                .or_else(|| read("META-INF/mods.toml"))
                .and_then(|t| toml_dependency_range(&t, "neoforge"))
                .and_then(|r| maven_min(&r)),
        }
    }

    pub fn check(self, jar: &[u8], installed: Option<&str>) -> Option<LoaderNeed> {
        let required = self.required_by_jar(jar)?;
        let installed = installed?;
        (compare(installed, &required) == Ordering::Less).then(|| LoaderNeed {
            loader: self.id().to_string(),
            required,
            installed: Some(installed.to_string()),
        })
    }
}

fn library_version(profile: &Value, prefix: &str) -> Option<String> {
    profile["libraries"].as_array()?.iter().find_map(|lib| {
        let name = lib["name"].as_str()?;
        let rest = name.strip_prefix(prefix)?;
        let version = rest.split(':').next()?.trim();
        (!version.is_empty()).then(|| version.to_string())
    })
}

fn game_argument(profile: &Value, flag: &str) -> Option<String> {
    let game = profile["arguments"]["game"].as_array()?;
    game.windows(2)
        .find(|w| w[0].as_str() == Some(flag))
        .and_then(|w| w[1].as_str())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

fn numeric_parts(v: &str) -> Vec<u64> {
    let core = v.trim().trim_start_matches(['v', 'V']).split(['-', '+']).next().unwrap_or_default();
    let mut out = Vec::new();
    for part in core.split('.') {
        let digits: String = part.chars().take_while(|c| c.is_ascii_digit()).collect();
        let Ok(n) = digits.parse::<u64>() else {
            break;
        };
        out.push(n);
        if digits.len() != part.len() {
            break;
        }
    }
    out
}

pub fn compare(a: &str, b: &str) -> Ordering {
    let (x, y) = (numeric_parts(a), numeric_parts(b));
    for i in 0..x.len().max(y.len()) {
        let ord = x.get(i).copied().unwrap_or(0).cmp(&y.get(i).copied().unwrap_or(0));
        if ord != Ordering::Equal {
            return ord;
        }
    }
    Ordering::Equal
}

fn lowest(candidates: impl Iterator<Item = Option<String>>) -> Option<String> {
    let mut best: Option<String> = None;
    for c in candidates {
        let c = c?;
        if best.as_ref().is_none_or(|b| compare(&c, b) == Ordering::Less) {
            best = Some(c);
        }
    }
    best
}

fn predicate_min(v: &Value) -> Option<String> {
    match v {
        Value::String(s) => lowest(s.split("||").map(semver_min)),
        Value::Array(list) => lowest(list.iter().map(predicate_min)),
        _ => None,
    }
}

fn semver_min(expr: &str) -> Option<String> {
    let mut best: Option<String> = None;
    for token in expr.split_whitespace() {
        if token.starts_with('<') {
            continue;
        }
        let bare = token
            .trim_start_matches(['>', '=', '^', '~', 'v'])
            .trim_end_matches(".x")
            .trim_end_matches(".*");
        if !bare.starts_with(|c: char| c.is_ascii_digit()) {
            continue;
        }
        if best.as_ref().is_none_or(|b| compare(bare, b) == Ordering::Greater) {
            best = Some(bare.to_string());
        }
    }
    best
}

fn maven_min(range: &str) -> Option<String> {
    let r = range.trim();
    let inner = r.strip_prefix('[').or_else(|| r.strip_prefix('('))?;
    let low = inner.split(',').next()?.trim().trim_end_matches([']', ')']).trim();
    low.starts_with(|c: char| c.is_ascii_digit()).then(|| low.to_string())
}

fn toml_value(line: &str, key: &str) -> Option<String> {
    let (k, v) = line.split_once('=')?;
    if k.trim() != key {
        return None;
    }
    let v = v.trim();
    let quote = v.chars().next().filter(|c| *c == '"' || *c == '\'')?;
    let body = &v[1..];
    Some(body[..body.find(quote)?].to_string())
}

fn toml_dependency_range(toml: &str, mod_id: &str) -> Option<String> {
    let mut in_dependency = false;
    let mut current_id: Option<String> = None;
    let mut current_range: Option<String> = None;
    let mut found: Option<String> = None;
    let mut flush = |id: &mut Option<String>, range: &mut Option<String>| {
        if id.as_deref() == Some(mod_id) && found.is_none() {
            found = range.clone();
        }
        *id = None;
        *range = None;
    };
    for raw in toml.lines() {
        let line = raw.trim();
        if line.starts_with('[') {
            flush(&mut current_id, &mut current_range);
            in_dependency = line.starts_with("[[dependencies.");
            continue;
        }
        if !in_dependency {
            continue;
        }
        if let Some(v) = toml_value(line, "modId") {
            current_id = Some(v);
        } else if let Some(v) = toml_value(line, "versionRange") {
            current_range = Some(v);
        }
    }
    flush(&mut current_id, &mut current_range);
    found
}
