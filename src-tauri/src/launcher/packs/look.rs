use std::io::Read;
use std::path::Path;

use super::meta::{self, Range};

const META: &str = "pack.mcmeta";
const META_LIMIT: u64 = 1024 * 1024;
const FOLDER_DEPTH: usize = 6;
const FOLDER_FILES: usize = 20_000;
const LAND: [&str; 3] = ["worldgen", "dimension", "dimension_type"];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Flaw {
    Corrupt,
    Missing,
}

#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub(crate) struct PackLook {
    pub(crate) root: Option<String>,
    pub(crate) range: Option<Range>,
    pub(crate) assets: bool,
    pub(crate) data: bool,
    pub(crate) land: bool,
    pub(crate) shaders: bool,
    pub(crate) shaders_on_top: bool,
}

impl PackLook {
    pub(crate) fn nested(&self) -> bool {
        self.root.as_deref().is_some_and(|r| !r.is_empty())
    }
}

fn root_of(names: &[String]) -> Option<String> {
    let mut roots: Vec<&str> = names
        .iter()
        .filter_map(|n| n.strip_suffix(META))
        .filter(|r| (r.is_empty() || r.ends_with('/')) && !r.starts_with("__MACOSX/"))
        .collect();
    roots.sort_by_key(|r| r.matches('/').count());
    let first = *roots.first()?;
    let depth = |r: &str| r.matches('/').count();
    let alone = roots.get(1).is_none_or(|second| depth(second) > depth(first));
    alone.then(|| first.to_string())
}

fn is_shader_folder(name: &str) -> bool {
    let mut parts = name.split('/').rev().skip(1);
    !name.contains("assets/") && parts.any(|p| p == "shaders")
}

fn read_names(names: &[String]) -> PackLook {
    let root = root_of(names);
    let top = root.clone().unwrap_or_default();
    let inside = |name: &String| name.strip_prefix(&top).map(str::to_string);
    let under = |folder: &str| names.iter().filter_map(inside).any(|n| n.strip_prefix(folder).is_some_and(|rest| !rest.is_empty()));
    let land = names.iter().filter_map(inside).any(|n| {
        let mut parts = n.split('/');
        parts.next() == Some("data") && parts.nth(1).is_some_and(|p| LAND.contains(&p)) && parts.next().is_some_and(|p| !p.is_empty())
    });
    PackLook {
        assets: under("assets/"),
        data: under("data/"),
        land,
        shaders: names.iter().any(|n| is_shader_folder(n)),
        shaders_on_top: names.iter().any(|n| n.starts_with("shaders/")),
        root,
        range: None,
    }
}

fn walk(dir: &Path, prefix: &str, depth: usize, out: &mut Vec<String>) {
    for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        if out.len() >= FOLDER_FILES {
            return;
        }
        let name = format!("{prefix}{}", e.file_name().to_string_lossy());
        match e.file_type() {
            Ok(t) if t.is_dir() && depth > 0 => walk(&e.path(), &format!("{name}/"), depth - 1, out),
            Ok(t) if t.is_file() => out.push(name),
            _ => {}
        }
    }
}

fn look_at_zip(path: &Path) -> Result<PackLook, Flaw> {
    let file = std::fs::File::open(path).map_err(|_| Flaw::Missing)?;
    let mut zip = zip::ZipArchive::new(file).map_err(|_| Flaw::Corrupt)?;
    let names: Vec<String> = zip.file_names().filter_map(Result::ok).map(|n| n.replace('\\', "/")).collect();
    let mut seen = read_names(&names);
    if let Some(root) = seen.root.clone() {
        let mut text = String::new();
        let read = zip.by_name(&format!("{root}{META}")).ok().map(|f| f.take(META_LIMIT).read_to_string(&mut text));
        seen.range = read.and_then(Result::ok).and_then(|_| meta::range(&text));
    }
    Ok(seen)
}

pub(crate) fn look(path: &Path) -> Result<PackLook, Flaw> {
    if !path.is_dir() {
        return look_at_zip(path);
    }
    let mut names = Vec::new();
    walk(path, "", FOLDER_DEPTH, &mut names);
    let mut seen = read_names(&names);
    seen.range = seen.root.as_ref().and_then(|r| std::fs::read_to_string(path.join(r).join(META)).ok()).and_then(|t| meta::range(&t));
    Ok(seen)
}
