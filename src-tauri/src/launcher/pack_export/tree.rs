use std::fs;
use std::path::Path;

use serde::Serialize;

use super::scan::{self, HIDDEN};

const DEFAULT_ON: &[&str] = &[
    "mods",
    "config",
    "defaultconfigs",
    "kubejs",
    "scripts",
    "resourcepacks",
    "shaderpacks",
    "datapacks",
    "global_packs",
    "options.txt",
    "servers.dat",
];

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportNode {
    pub path: String,
    pub name: String,
    pub is_dir: bool,
    pub size: u64,
    pub default_on: bool,
    pub children: Vec<ExportNode>,
}

fn entries(dir: &Path) -> Vec<(String, bool)> {
    let Ok(rd) = fs::read_dir(dir) else { return Vec::new() };
    let mut out: Vec<(String, bool)> = rd
        .filter_map(|e| e.ok())
        .filter_map(|e| {
            let name = e.file_name().into_string().ok()?;
            let ft = e.file_type().ok()?;
            let is_dir = if ft.is_symlink() { false } else { ft.is_dir() };
            Some((name, is_dir))
        })
        .filter(|(n, _)| !n.ends_with(".part"))
        .collect();
    out.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.to_lowercase().cmp(&b.0.to_lowercase())));
    out
}

fn node(root: &Path, path: String, name: String, is_dir: bool, default_on: bool, deep: bool) -> ExportNode {
    let abs = root.join(&path);
    let children = if is_dir && deep {
        entries(&abs)
            .into_iter()
            .map(|(n, d)| node(root, format!("{path}/{n}"), n, d, default_on, false))
            .collect()
    } else {
        Vec::new()
    };
    let size = if children.is_empty() { scan::measure(&abs) } else { children.iter().map(|c| c.size).sum() };
    ExportNode { path, name, is_dir, size, default_on, children }
}

pub fn build(root: &Path) -> Vec<ExportNode> {
    entries(root)
        .into_iter()
        .filter(|(n, _)| !HIDDEN.contains(&n.as_str()))
        .map(|(n, d)| {
            let on = DEFAULT_ON.contains(&n.as_str());
            node(root, n.clone(), n, d, on, true)
        })
        .collect()
}
