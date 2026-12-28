use std::collections::HashMap;
use std::io::Read;
use std::path::Path;

use fastnbt::Value;

use super::profile::Loader;

const LEVEL_LIMIT: u64 = 256 * 1024 * 1024;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Played {
    With(Loader),
    Vanilla,
    Modded,
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorldAge {
    pub version: Option<String>,
    pub played: Played,
}

impl WorldAge {
    pub fn read(world: &Path) -> Option<Self> {
        ["level.dat", "level.dat_old"].iter().find_map(|name| Self::read_level(&world.join(name)))
    }

    fn read_level(level: &Path) -> Option<Self> {
        let file = std::fs::File::open(level).ok()?;
        let mut raw = Vec::new();
        flate2::read::GzDecoder::new(file).take(LEVEL_LIMIT).read_to_end(&mut raw).ok()?;
        let Value::Compound(root) = fastnbt::from_bytes::<Value>(&raw).ok()? else { return None };
        let Some(Value::Compound(data)) = root.get("Data") else { return None };
        let version = match data.get("Version") {
            Some(Value::Compound(v)) => match v.get("Name") {
                Some(Value::String(name)) if !name.trim().is_empty() => Some(name.trim().to_string()),
                _ => return None,
            },
            _ => None,
        };
        Some(Self { version, played: Self::played(&root, data) })
    }

    fn played(root: &HashMap<String, Value>, data: &HashMap<String, Value>) -> Played {
        let brands: Vec<&str> = match data.get("ServerBrands") {
            Some(Value::List(list)) => list.iter().filter_map(|v| if let Value::String(s) = v { Some(s.as_str()) } else { None }).collect(),
            _ => Vec::new(),
        };
        if let Some(loader) = brands.iter().rev().find_map(|b| Loader::parse(b)) {
            return Played::With(loader);
        }
        let forged = ["FML", "fml", "Forge", "forge"].iter().any(|k| root.contains_key(*k));
        let modded = matches!(data.get("WasModded"), Some(Value::Byte(1)));
        if forged || modded {
            Played::Modded
        } else if brands.iter().any(|b| matches!(*b, "vanilla" | "optifine")) {
            Played::Vanilla
        } else {
            Played::Unknown
        }
    }
}
