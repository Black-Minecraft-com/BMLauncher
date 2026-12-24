use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

use super::job::ExportJob;

pub const HIDDEN: &[&str] = &[".blau"];
const MAX_DEPTH: usize = 48;

#[derive(Debug, Clone)]
pub struct LocalFile {
    pub rel: String,
    pub abs: PathBuf,
    pub size: u64,
}

impl LocalFile {
    pub fn segments(&self) -> Vec<&str> {
        self.rel.split('/').collect()
    }

    pub fn top(&self) -> &str {
        self.rel.split('/').next().unwrap_or_default()
    }

    pub fn lower_name(&self) -> String {
        self.rel.rsplit('/').next().unwrap_or_default().to_lowercase()
    }
}

pub fn clean_segments(rel: &str) -> Option<Vec<String>> {
    let parts: Vec<String> = rel
        .split(['/', '\\'])
        .filter(|s| !s.is_empty() && *s != ".")
        .map(str::to_string)
        .collect();
    let bad = parts.is_empty() || parts.iter().any(|s| s == ".." || s.contains(':'));
    (!bad).then_some(parts)
}

fn resolved_meta(abs: &Path) -> Option<fs::Metadata> {
    let meta = fs::symlink_metadata(abs).ok()?;
    if !meta.file_type().is_symlink() {
        return Some(meta);
    }
    fs::metadata(abs).ok().filter(|m| m.is_file())
}

fn sorted_names(dir: &Path) -> Option<Vec<String>> {
    let mut names: Vec<String> = fs::read_dir(dir)
        .ok()?
        .filter_map(|e| e.ok())
        .filter_map(|e| e.file_name().into_string().ok())
        .collect();
    names.sort_by_key(|n| n.to_lowercase());
    Some(names)
}

pub fn measure(abs: &Path) -> u64 {
    fn walk(abs: &Path, depth: usize) -> u64 {
        let Some(meta) = resolved_meta(abs) else { return 0 };
        if meta.is_file() {
            return meta.len();
        }
        if depth > MAX_DEPTH {
            return 0;
        }
        sorted_names(abs)
            .unwrap_or_default()
            .iter()
            .map(|n| walk(&abs.join(n), depth + 1))
            .sum()
    }
    walk(abs, 0)
}

pub struct Collector {
    root: PathBuf,
    files: Vec<LocalFile>,
    seen: HashSet<String>,
    skipped: u32,
}

impl Collector {
    pub fn new(root: &Path) -> Self {
        Self { root: root.to_path_buf(), files: Vec::new(), seen: HashSet::new(), skipped: 0 }
    }

    pub fn include(&mut self, rel: &str) -> Result<(), String> {
        let Some(parts) = clean_segments(rel) else {
            self.skipped += 1;
            return Ok(());
        };
        if HIDDEN.contains(&parts[0].as_str()) {
            return Ok(());
        }
        let abs = parts.iter().fold(self.root.clone(), |acc, p| acc.join(p));
        self.walk(&abs, parts.join("/"), 0)
    }

    fn walk(&mut self, abs: &Path, rel: String, depth: usize) -> Result<(), String> {
        ExportJob::check()?;
        let Some(meta) = resolved_meta(abs) else {
            if fs::symlink_metadata(abs).is_ok() {
                self.skipped += 1;
            }
            return Ok(());
        };
        if meta.is_file() {
            if self.seen.insert(rel.clone()) {
                self.files.push(LocalFile { rel, abs: abs.to_path_buf(), size: meta.len() });
            }
            return Ok(());
        }
        if !meta.is_dir() || depth > MAX_DEPTH {
            self.skipped += 1;
            return Ok(());
        }
        let Some(names) = sorted_names(abs) else {
            self.skipped += 1;
            return Ok(());
        };
        for name in names {
            self.walk(&abs.join(&name), format!("{rel}/{name}"), depth + 1)?;
        }
        Ok(())
    }

    pub fn finish(self) -> (Vec<LocalFile>, u32) {
        (self.files, self.skipped)
    }
}
