use std::collections::HashMap;
use std::io::Read;
use std::path::Path;

use serde_json::Value;

const LOG_LIMIT: u64 = 512 * 1024;
const MOD_SAMPLE: usize = 48;
const YEAR_VERSIONS: u32 = 26;
const LAST_YEAR: u32 = 39;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Loader {
    Fabric,
    Quilt,
    Forge,
    NeoForge,
}

impl Loader {
    pub fn as_str(self) -> &'static str {
        match self {
            Loader::Fabric => "fabric",
            Loader::Quilt => "quilt",
            Loader::Forge => "forge",
            Loader::NeoForge => "neoforge",
        }
    }

    pub fn parse(raw: &str) -> Option<Self> {
        let s = raw.trim().to_ascii_lowercase().replace(['_', ' '], "");
        if s.contains("neoforge") || s == "neoforged" {
            Some(Loader::NeoForge)
        } else if s.contains("quilt") {
            Some(Loader::Quilt)
        } else if s.contains("fabric") {
            Some(Loader::Fabric)
        } else if s.contains("forge") {
            Some(Loader::Forge)
        } else {
            None
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct GameProfile {
    pub game_version: Option<String>,
    pub loader: Option<Loader>,
    pub loader_version: Option<String>,
    pub guessed: bool,
}

impl GameProfile {
    pub fn new(game_version: Option<String>, loader: Option<Loader>, loader_version: Option<String>) -> Self {
        Self {
            game_version: game_version.map(|v| v.trim().to_string()).filter(|v| !v.is_empty()),
            loader,
            loader_version: loader_version.map(|v| v.trim().to_string()).filter(|v| !v.is_empty()),
            guessed: false,
        }
    }

    pub fn launch_id(&self) -> Option<String> {
        let game = self.game_version.as_deref()?;
        Some(match self.loader {
            Some(l) => format!("{game}-{}", l.as_str()),
            None => game.to_string(),
        })
    }

    pub fn from_launch_id(id: &str) -> Self {
        let split = id.rsplit_once('-').and_then(|(game, tail)| {
            let loader = Loader::parse(tail).filter(|l| l.as_str() == tail)?;
            Some((game, loader))
        });
        match split {
            Some((game, loader)) => Self::new(Some(game.into()), Some(loader), None),
            None => Self::new(Some(id.into()), None, None),
        }
    }

    pub fn title(&self) -> String {
        let loader = match self.loader {
            Some(Loader::Fabric) => "Fabric",
            Some(Loader::Quilt) => "Quilt",
            Some(Loader::Forge) => "Forge",
            Some(Loader::NeoForge) => "NeoForge",
            None => "Minecraft",
        };
        format!("{loader} {}", self.game_version.as_deref().unwrap_or_default()).trim().to_string()
    }

    pub fn fill_from(mut self, game_dir: &Path) -> Self {
        if self.game_version.is_some() {
            return self;
        }
        let guess = GameDirProbe::new(game_dir).guess();
        self.game_version = guess.game_version;
        self.guessed = self.game_version.is_some();
        if self.loader.is_none() {
            self.loader = guess.loader;
            self.loader_version = self.loader_version.or(guess.loader_version);
        }
        self
    }

    pub fn from_version_id(id: &str, versions_dir: &Path) -> Self {
        let id = id.trim();
        if let Some(rest) = id.strip_prefix("fabric-loader-") {
            if let Some((lv, mc)) = rest.split_once('-') {
                return Self::new(Some(mc.into()), Some(Loader::Fabric), Some(lv.into()));
            }
        }
        if let Some(rest) = id.strip_prefix("quilt-loader-") {
            if let Some((lv, mc)) = rest.split_once('-') {
                return Self::new(Some(mc.into()), Some(Loader::Quilt), Some(lv.into()));
            }
        }
        let json = read_version_json(versions_dir, id);
        let parent = json.as_ref().and_then(|j| j["inheritsFrom"].as_str()).map(str::to_string);
        if let Some(nv) = id.strip_prefix("neoforge-") {
            let mc = parent.or_else(|| neoforge_game_version(nv));
            return Self::new(mc, Some(Loader::NeoForge), Some(nv.into()));
        }
        if let Some((mc, rest)) = id.split_once("-forge") {
            let fv = rest.trim_start_matches('-');
            let fv = fv.strip_prefix(mc).map(|s| s.trim_start_matches('-')).unwrap_or(fv);
            return Self::new(Some(parent.unwrap_or_else(|| mc.into())), Some(Loader::Forge), Some(fv.into()));
        }
        if let Some(json) = &json {
            if let Some((loader, version)) = loader_from_libraries(json) {
                let game = parent.or_else(|| merged_game_version(versions_dir, id)).unwrap_or_else(|| id.into());
                return Self::new(Some(game), Some(loader), Some(version));
            }
        }
        let Some(parent) = parent else {
            let merged = id.contains(' ').then(|| merged_game_version(versions_dir, id)).flatten();
            let loader = merged.as_ref().and_then(|_| Loader::parse(id));
            return Self::new(Some(merged.unwrap_or_else(|| id.into())), loader, None);
        };
        let above = read_version_json(versions_dir, &parent).is_some_and(|j| j["inheritsFrom"].as_str().is_some_and(|p| p != id && p != parent));
        if above {
            return Self::from_version_id(&parent, versions_dir);
        }
        Self::new(Some(parent), Loader::parse(id), None)
    }
}

fn read_version_json(versions_dir: &Path, id: &str) -> Option<Value> {
    let raw = std::fs::read_to_string(versions_dir.join(id).join(format!("{id}.json"))).ok()?;
    serde_json::from_str(&raw).ok()
}

pub fn loader_from_libraries(json: &Value) -> Option<(Loader, String)> {
    for lib in json["libraries"].as_array()? {
        let Some(name) = lib["name"].as_str() else { continue };
        let mut parts = name.split(':');
        let (Some(group), Some(artifact), Some(version)) = (parts.next(), parts.next(), parts.next()) else { continue };
        let loader = match (group, artifact) {
            ("net.fabricmc", "fabric-loader") => Loader::Fabric,
            ("org.quiltmc", "quilt-loader") => Loader::Quilt,
            ("net.neoforged", "neoforge") | ("net.neoforged.fancymodloader", _) => Loader::NeoForge,
            ("net.minecraftforge", "forge") | ("net.minecraftforge", "fmlloader") => Loader::Forge,
            _ => continue,
        };
        return Some((loader, version.to_string()));
    }
    None
}

fn neoforge_game_version(nv: &str) -> Option<String> {
    let mut it = nv.split('.');
    let major: u32 = it.next()?.parse().ok()?;
    let minor: u32 = it.next()?.parse().ok()?;
    if major >= YEAR_VERSIONS {
        let patch = it.next().and_then(|p| p.parse::<u32>().ok()).filter(|p| *p > 0);
        return Some(patch.map_or_else(|| format!("{major}.{minor}"), |p| format!("{major}.{minor}.{p}")));
    }
    Some(if minor == 0 { format!("1.{major}") } else { format!("1.{major}.{minor}") })
}

fn starts_with_year(bytes: &[u8]) -> bool {
    let [a, b, b'.', c, ..] = bytes else { return false };
    if !a.is_ascii_digit() || !b.is_ascii_digit() || !c.is_ascii_digit() {
        return false;
    }
    (YEAR_VERSIONS..=LAST_YEAR).contains(&(u32::from(a - b'0') * 10 + u32::from(b - b'0')))
}

fn merged_game_version(versions_dir: &Path, id: &str) -> Option<String> {
    jar_game_version(versions_dir, id).or_else(|| version_token(id))
}

pub fn jar_game_version(versions_dir: &Path, id: &str) -> Option<String> {
    let named = jar_version(versions_dir, id)?["id"].as_str()?.split(" / ").next()?.trim().to_string();
    (!named.is_empty()).then_some(named)
}

pub fn world_version(versions_dir: &Path, id: &str) -> Option<i64> {
    jar_version(versions_dir, id)?["world_version"].as_i64()
}

fn jar_version(versions_dir: &Path, id: &str) -> Option<Value> {
    let file = std::fs::File::open(versions_dir.join(id).join(format!("{id}.jar"))).ok()?;
    let mut archive = zip::ZipArchive::new(file).ok()?;
    serde_json::from_str(&read_entry(&mut archive, "version.json")?).ok()
}

pub fn legacy_mod_version(jar: &Path) -> Option<String> {
    let mut archive = zip::ZipArchive::new(std::fs::File::open(jar).ok()?).ok()?;
    let json: Value = serde_json::from_str(&read_entry(&mut archive, "mcmod.info")?).ok()?;
    let list = json.as_array().or_else(|| json["modList"].as_array())?;
    list.iter().filter_map(|m| m["mcversion"].as_str()).find_map(version_token)
}

pub fn version_token(s: &str) -> Option<String> {
    let bytes = s.as_bytes();
    let mut i = 0;
    while i + 2 < bytes.len() {
        let boundary = i == 0 || !bytes[i - 1].is_ascii_digit() && bytes[i - 1] != b'.';
        let classic = bytes[i] == b'1' && bytes[i + 1] == b'.' && bytes[i + 2].is_ascii_digit();
        if boundary && (classic || starts_with_year(&bytes[i..])) {
            let mut end = i + 1;
            while end < bytes.len() && (bytes[end].is_ascii_digit() || bytes[end] == b'.') {
                end += 1;
            }
            let token = s[i..end].trim_end_matches('.');
            if token.split('.').count() <= 3 {
                return Some(token.to_string());
            }
        }
        i += 1;
    }
    None
}

pub fn is_game_version(s: &str) -> bool {
    version_token(s).as_deref() == Some(s)
}

pub struct GameDirProbe<'a> {
    dir: &'a Path,
}

impl<'a> GameDirProbe<'a> {
    pub fn new(dir: &'a Path) -> Self {
        Self { dir }
    }

    pub fn looks_like_game_dir(dir: &Path) -> bool {
        ["mods", "saves", "options.txt", "config", "resourcepacks"]
            .iter()
            .any(|n| dir.join(n).exists())
    }

    pub fn guess(&self) -> GameProfile {
        let read_log = self.read_log();
        if read_log.game_version.is_some() {
            return read_log;
        }
        let read_mods = self.read_mods();
        GameProfile {
            game_version: read_mods.game_version,
            loader: read_log.loader.or(read_mods.loader),
            loader_version: read_log.loader_version,
            guessed: true,
        }
    }

    fn read_log(&self) -> GameProfile {
        let Ok(file) = std::fs::File::open(self.dir.join("logs").join("latest.log")) else {
            return GameProfile::default();
        };
        let mut raw = Vec::new();
        if file.take(LOG_LIMIT).read_to_end(&mut raw).is_err() {
            return GameProfile::default();
        }
        let text = String::from_utf8_lossy(&raw);
        for (marker, loader) in [(" with Fabric Loader ", Loader::Fabric), (" with Quilt Loader ", Loader::Quilt)] {
            if let Some(line) = text.lines().find(|l| l.contains("Loading Minecraft ") && l.contains(marker)) {
                let mc = after(line, "Loading Minecraft ");
                let lv = after(line, marker);
                return GameProfile::new(mc, Some(loader), lv);
            }
        }
        let mc = arg_value(&text, "--fml.mcVersion");
        if let Some(nv) = arg_value(&text, "--fml.neoForgeVersion") {
            return GameProfile::new(mc.or_else(|| neoforge_game_version(&nv)), Some(Loader::NeoForge), Some(nv));
        }
        if let Some(fv) = arg_value(&text, "--fml.forgeVersion") {
            return GameProfile::new(mc, Some(Loader::Forge), Some(fv));
        }
        GameProfile::default()
    }

    fn read_mods(&self) -> GameProfile {
        let Ok(entries) = std::fs::read_dir(self.dir.join("mods")) else {
            return GameProfile::default();
        };
        let mut loaders: HashMap<Loader, u32> = HashMap::new();
        let mut versions: HashMap<String, u32> = HashMap::new();
        let jars = entries
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.extension().is_some_and(|x| x.eq_ignore_ascii_case("jar")))
            .take(MOD_SAMPLE);
        for jar in jars {
            let Some((loader, version)) = inspect_mod(&jar) else { continue };
            *loaders.entry(loader).or_default() += 1;
            if let Some(v) = version {
                *versions.entry(v).or_default() += 1;
            }
        }
        GameProfile { game_version: most_common(versions), loader: most_common(loaders), loader_version: None, guessed: true }
    }
}

fn most_common<K>(votes: HashMap<K, u32>) -> Option<K> {
    votes.into_iter().max_by_key(|(_, n)| *n).map(|(k, _)| k)
}

fn after(line: &str, marker: &str) -> Option<String> {
    let rest = &line[line.find(marker)? + marker.len()..];
    rest.split_whitespace().next().map(str::to_string)
}

fn arg_value(text: &str, key: &str) -> Option<String> {
    let pos = text.find(key)?;
    let rest = text[pos + key.len()..].trim_start_matches([',', ' ', '=']);
    let token: String = rest.chars().take_while(|c| !matches!(c, ',' | ' ' | ']' | '\n' | '\r')).collect();
    (!token.is_empty()).then_some(token)
}

fn read_entry(archive: &mut zip::ZipArchive<std::fs::File>, name: &str) -> Option<String> {
    let mut entry = archive.by_name(name).ok()?;
    let mut raw = String::new();
    entry.read_to_string(&mut raw).ok()?;
    Some(raw)
}

fn exact_bound(range: &str) -> Option<String> {
    let s = range.trim();
    let starts_ok = s.starts_with(['~', '=', '[', '1', '2', '3']) || s.starts_with(">=");
    starts_ok.then(|| version_token(s)).flatten()
}

fn inspect_mod(jar: &Path) -> Option<(Loader, Option<String>)> {
    let file = std::fs::File::open(jar).ok()?;
    let mut archive = zip::ZipArchive::new(file).ok()?;
    if read_entry(&mut archive, "quilt.mod.json").is_some() {
        return Some((Loader::Quilt, None));
    }
    if let Some(raw) = read_entry(&mut archive, "fabric.mod.json") {
        let json: Value = serde_json::from_str(&raw).unwrap_or(Value::Null);
        let dep = &json["depends"]["minecraft"];
        let range = dep.as_str().map(str::to_string).or_else(|| dep.as_array()?.first()?.as_str().map(str::to_string));
        return Some((Loader::Fabric, range.as_deref().and_then(exact_bound)));
    }
    for (name, loader) in [("META-INF/neoforge.mods.toml", Loader::NeoForge), ("META-INF/mods.toml", Loader::Forge)] {
        if let Some(raw) = read_entry(&mut archive, name) {
            let flat: String = raw.chars().filter(|c| !c.is_whitespace()).collect();
            let loader = if loader == Loader::Forge && flat.contains("modId=\"neoforge\"") { Loader::NeoForge } else { loader };
            let version = flat
                .find("modId=\"minecraft\"")
                .and_then(|pos| {
                    let rest = &flat[pos..];
                    let start = rest.find("versionRange=\"")? + "versionRange=\"".len();
                    let end = rest[start..].find('"')?;
                    exact_bound(&rest[start..start + end])
                });
            return Some((loader, version));
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_version_ids() {
        let none = Path::new("Z:/nope");
        let p = GameProfile::from_version_id("fabric-loader-0.15.7-1.20.1", none);
        assert_eq!(p.launch_id().as_deref(), Some("1.20.1-fabric"));
        let p = GameProfile::from_version_id("1.20.1-forge-47.2.0", none);
        assert_eq!(p.launch_id().as_deref(), Some("1.20.1-forge"));
        assert_eq!(p.loader_version.as_deref(), Some("47.2.0"));
        let p = GameProfile::from_version_id("1.12.2-forge1.12.2-14.23.5.2860", none);
        assert_eq!(p.loader_version.as_deref(), Some("14.23.5.2860"));
        let p = GameProfile::from_version_id("neoforge-21.1.77", none);
        assert_eq!(p.launch_id().as_deref(), Some("1.21.1-neoforge"));
        let p = GameProfile::from_version_id("1.21.4", none);
        assert_eq!(p.launch_id().as_deref(), Some("1.21.4"));
    }

    #[test]
    fn finds_version_tokens() {
        assert_eq!(version_token("~1.20.1").as_deref(), Some("1.20.1"));
        assert_eq!(version_token("[1.20.1,1.21)").as_deref(), Some("1.20.1"));
        assert_eq!(version_token("0.15.7"), None);
        assert_eq!(version_token("~26.4.1").as_deref(), Some("26.4.1"));
        assert_eq!(version_token("47.2.0"), None);
        assert_eq!(version_token("26.1.0.5"), None);
        assert!(is_game_version("1.21"));
        assert!(!is_game_version("21.1.77"));
        assert_eq!(exact_bound("<1.20"), None);
    }
}
