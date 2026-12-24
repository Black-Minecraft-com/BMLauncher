use std::path::{Path, PathBuf};

use super::diagnosis::{CrashKind, Finding, Sure};
use super::text::mod_token;

const PARSERS: &[&str] = &["nightconfig.core.io.ParsingException", "JsonSyntaxException", "MalformedJsonException", "JsonParseException", "ConfigLoadingException", "TomlParseException", "EOFException: End of input"];
const DEPTH: u8 = 4;
const MOST_FILES: usize = 3000;

fn walk(dir: &Path, depth: u8, out: &mut Vec<PathBuf>) {
    for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        if out.len() >= MOST_FILES {
            return;
        }
        let p = e.path();
        if p.is_dir() {
            if depth > 0 {
                walk(&p, depth - 1, out);
            }
        } else {
            out.push(p);
        }
    }
}

fn is_broken(p: &Path) -> bool {
    let ending = p.extension().map(|x| x.to_string_lossy().to_ascii_lowercase()).unwrap_or_default();
    if !matches!(ending.as_str(), "toml" | "json" | "json5" | "cfg") {
        return false;
    }
    let Ok(raw) = std::fs::read(p) else { return false };
    if raw.iter().all(|b| *b == 0 || b.is_ascii_whitespace()) {
        return ending != "cfg";
    }
    ending == "json" && serde_json::from_slice::<serde_json::Value>(&raw).is_err_and(|e| e.is_eof())
}

fn relative(game_dir: &Path, p: &Path) -> Option<String> {
    Some(p.strip_prefix(game_dir).ok()?.to_string_lossy().replace('\\', "/"))
}

fn belongs(game_dir: &Path, p: &Path, id: &str) -> bool {
    let id = id.to_ascii_lowercase().replace('-', "_");
    relative(game_dir, p).is_some_and(|r| r.to_ascii_lowercase().replace('-', "_").split('/').skip(1).any(|part| part.starts_with(&id)))
}

fn named(lines: &[String]) -> Option<(String, Option<String>)> {
    const KEY: &str = "Failed loading config file ";
    lines.iter().find_map(|l| {
        let rest = &l[l.find(KEY)? + KEY.len()..];
        let file = rest.split(" of type").next()?.trim().replace('\\', "/");
        let id = rest.split("for modid ").nth(1).and_then(mod_token);
        Some((file.rsplit('/').next()?.to_string(), id))
    })
}

pub(super) fn find_config(game_dir: &Path, lines: &[String], blamed: Option<&Finding>) -> Option<Finding> {
    if !lines.iter().any(|l| PARSERS.iter().any(|p| l.contains(p))) {
        return None;
    }
    let mut files = Vec::new();
    walk(&game_dir.join("config"), DEPTH, &mut files);
    if let Some((file, id)) = named(lines) {
        let path = files.iter().find(|p| p.file_name().is_some_and(|n| n.to_string_lossy().eq_ignore_ascii_case(&file)));
        let mut f = Finding::of(CrashKind::BrokenConfig);
        f.mod_id = id;
        f.path = Some(path.and_then(|p| relative(game_dir, p)).unwrap_or(file));
        return Some(f);
    }
    let blamed_id = blamed.and_then(|b| b.mod_id.as_deref());
    let mut broken = files.iter().filter(|p| is_broken(p)).filter(|p| blamed_id.is_none_or(|id| belongs(game_dir, p, id)));
    let first = broken.next()?;
    if broken.next().is_some() {
        return None;
    }
    let mut f = Finding::with(CrashKind::BrokenConfig, Sure::Likely);
    f.mod_id = blamed.and_then(|b| b.mod_id.clone());
    f.path = relative(game_dir, first);
    Some(f)
}
