use std::path::{Path, PathBuf};

use serde::Serialize;

use crate::launcher::install_control;
use crate::launcher::java_resolve;
use crate::launcher::paths;
use crate::launcher::shell_open;

use super::rosetta::{INTEL_SUFFIX, is_intel_key};
use super::vendors::JAVA_VENDORS;

pub(super) const PACKAGE_MARK: &str = ".bm-package";

pub(super) fn runtime_key(vendor: &str, major: u32, intel: bool) -> String {
    format!("{vendor}-java{major}{}", if intel { INTEL_SUFFIX } else { "" })
}

pub fn parse_runtime_key(name: &str) -> Option<(Option<&str>, u32)> {
    let name = name.strip_suffix(INTEL_SUFFIX).unwrap_or(name);
    let (vendor, rest) = match name.split_once('-') {
        Some((v, r)) => (Some(v), r),
        None => (None, name),
    };
    if let Some(v) = vendor {
        if !JAVA_VENDORS.iter().any(|(id, _, _)| *id == v) {
            return None;
        }
    }
    let n = rest.strip_prefix("java")?;
    if n.is_empty() || n.len() > 3 || !n.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    Some((vendor, n.parse().ok()?))
}

pub fn installed_checksum(dir: &Path) -> Option<String> {
    std::fs::read_to_string(dir.join(PACKAGE_MARK)).ok().map(|s| s.trim().to_string())
}

pub fn installed_version(dir: &Path) -> Option<String> {
    let text = std::fs::read_to_string(dir.join("release")).ok()?;
    let field = |name: &str| {
        text.lines()
            .find_map(|l| l.strip_prefix(name)?.strip_prefix('='))
            .map(|v| v.trim().trim_matches('"').to_string())
            .filter(|v| !v.is_empty())
    };
    field("JAVA_RUNTIME_VERSION").or_else(|| field("JAVA_VERSION"))
}

pub struct VendorRuntime {
    pub vendor: String,
    pub major: u32,
    pub intel: bool,
    pub dir: PathBuf,
}

pub fn vendor_runtimes() -> Vec<VendorRuntime> {
    let Ok(root) = paths::launcher_java_vers_root() else { return Vec::new() };
    let Ok(rd) = std::fs::read_dir(&root) else { return Vec::new() };
    rd.flatten()
        .filter(|e| e.path().join("bin").join(paths::java_bin_filename()).is_file())
        .filter_map(|e| {
            let key = e.file_name().to_string_lossy().to_string();
            let (vendor, major) = parse_runtime_key(&key)?;
            Some(VendorRuntime { vendor: vendor?.to_string(), major, intel: is_intel_key(&key), dir: e.path() })
        })
        .collect()
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BundledJavaRow {
    pub meta_key: String,
    pub vendor: String,
    pub major: u32,
    pub java_executable: String,
    pub version: Option<String>,
}

fn valid_meta_key(s: &str) -> bool {
    parse_runtime_key(s).is_some()
}

pub fn list_bundled_runtimes() -> Result<Vec<BundledJavaRow>, String> {
    let root = paths::launcher_java_vers_root()?;
    if !root.exists() {
        return Ok(Vec::new());
    }
    let mut rows = Vec::new();
    for e in std::fs::read_dir(&root).map_err(|e| e.to_string())? {
        let e = e.map_err(|e| e.to_string())?;
        let Ok(ft) = e.file_type() else {
            continue;
        };
        if !ft.is_dir() {
            continue;
        }
        let meta_key = e.file_name().to_string_lossy().to_string();
        if !valid_meta_key(&meta_key) {
            continue;
        }
        let exe = e.path().join("bin").join(paths::java_bin_filename());
        if !exe.is_file() {
            continue;
        }
        let Some(major) = java_resolve::probe_java_major(&exe) else {
            continue;
        };
        let vendor = parse_runtime_key(&meta_key)
            .and_then(|(v, _)| v)
            .and_then(|v| JAVA_VENDORS.iter().find(|(id, _, _)| *id == v))
            .map(|(_, name, _)| (*name).to_string())
            .unwrap_or_else(|| "Eclipse Temurin".into());
        let vendor = if is_intel_key(&meta_key) { format!("{vendor} · Intel") } else { vendor };
        rows.push(BundledJavaRow {
            meta_key: meta_key.clone(),
            vendor,
            major,
            java_executable: paths::path_for_display(&exe),
            version: installed_version(&e.path()),
        });
    }
    rows.sort_by(|a, b| b.major.cmp(&a.major).then_with(|| a.meta_key.cmp(&b.meta_key)));
    Ok(rows)
}

pub fn remove_bundled_runtime(meta_key: &str) -> Result<(), String> {
    let key = meta_key.trim();
    if !valid_meta_key(key) {
        return Err("Некорректный ключ рантайма".into());
    }
    let dir = paths::launcher_java_vers_root()?.join(key);
    if dir.exists() {
        install_control::java_idle(&dir, "Удаление Java")?;
        std::fs::remove_dir_all(&dir).map_err(|e| e.to_string())?;
    }
    Ok(())
}

pub fn open_bundled_runtime_folder(meta_key: &str) -> Result<(), String> {
    let key = meta_key.trim();
    if !valid_meta_key(key) {
        return Err("Некорректный ключ рантайма".into());
    }
    let dir = paths::launcher_java_vers_root()?.join(key);
    if !dir.is_dir() {
        return Err("Папка рантайма не найдена".into());
    }
    shell_open::reveal_path(dir.as_path())
}
