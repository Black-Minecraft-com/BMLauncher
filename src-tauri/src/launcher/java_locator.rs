use std::collections::HashSet;
use std::path::PathBuf;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::launcher::java_resolve;
use crate::launcher::paths;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JavaInstallation {
    pub path: String,
    pub major: u32,
    pub label: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct JavaSystemInstallationsSnapshot {
    pub installations: Vec<JavaInstallation>,
    pub scanned_at: Option<DateTime<Utc>>,
}

fn push_java_home(
    java_home: PathBuf,
    label: &str,
    seen: &mut HashSet<PathBuf>,
    out: &mut Vec<JavaInstallation>,
) {
    let normalized = match java_home.canonicalize() {
        Ok(p) => p,
        Err(_) => java_home.clone(),
    };
    if !normalized.is_dir() {
        return;
    }
    if !seen.insert(normalized.clone()) {
        return;
    }
    let exe = normalized.join("bin").join(paths::java_bin_filename());
    if !exe.is_file() {
        return;
    }
    let Some(major) = java_resolve::probe_java_major(&exe) else {
        return;
    };
    if major == 0 {
        return;
    }
    out.push(JavaInstallation {
        path: paths::path_for_display(&exe),
        major,
        label: format!("Java {} ({})", major, label),
    });
}

#[cfg(windows)]
fn scan_windows_common_dirs(seen: &mut HashSet<PathBuf>, out: &mut Vec<JavaInstallation>) {
    let mut bases: Vec<PathBuf> = vec![
        PathBuf::from(r"C:\Program Files\Java"),
        PathBuf::from(r"C:\Program Files (x86)\Java"),
        PathBuf::from(r"C:\Program Files\Eclipse Adoptium"),
        PathBuf::from(r"C:\Program Files\AdoptOpenJDK"),
        PathBuf::from(r"C:\Program Files\Microsoft"),
        PathBuf::from(r"C:\Program Files\Zulu"),
    ];
    if let Ok(ld) = std::env::var("LOCALAPPDATA") {
        bases.push(
            PathBuf::from(ld.clone())
                .join("Programs")
                .join("Eclipse Adoptium"),
        );
        bases.push(PathBuf::from(ld).join("Microsoft").join("jdk"));
    }
    for dir in bases {
        if !dir.is_dir() {
            continue;
        }
        let Ok(rd) = std::fs::read_dir(&dir) else {
            continue;
        };
        for e in rd.flatten() {
            let Ok(ft) = e.file_type() else {
                continue;
            };
            if ft.is_dir() {
                let name = e.file_name().to_string_lossy().to_string();
                push_java_home(e.path(), &name, seen, out);
            }
        }
    }
}

#[cfg(windows)]
fn scan_path_env(seen: &mut HashSet<PathBuf>, out: &mut Vec<JavaInstallation>) {
    let Ok(path_env) = std::env::var("PATH") else {
        return;
    };
    for piece in path_env.split(';') {
        let dir = PathBuf::from(piece.trim());
        let exe = dir.join(paths::java_bin_filename());
        if exe.is_file() {
            let Some(parent) = exe.parent().and_then(|b| b.parent()) else {
                continue;
            };
            push_java_home(
                parent.to_path_buf(),
                &format!(
                    "PATH: {}",
                    parent.file_name().unwrap_or_default().to_string_lossy()
                ),
                seen,
                out,
            );
        }
    }
}

#[cfg(not(windows))]
use std::path::Path;

#[cfg(not(windows))]
fn scan_unix_jvm(seen: &mut HashSet<PathBuf>, out: &mut Vec<JavaInstallation>) {
    let jvm = Path::new("/usr/lib/jvm");
    if !jvm.is_dir() {
        return;
    }
    let Ok(rd) = std::fs::read_dir(jvm) else {
        return;
    };
    for e in rd.flatten() {
        let Ok(ft) = e.file_type() else {
            continue;
        };
        if ft.is_dir() {
            let name = e.file_name().to_string_lossy().to_string();
            push_java_home(e.path(), &name, seen, out);
        }
    }
}

#[cfg(target_os = "macos")]
fn scan_macos_jvms(seen: &mut HashSet<PathBuf>, out: &mut Vec<JavaInstallation>) {
    let root = Path::new("/Library/Java/JavaVirtualMachines");
    if !root.is_dir() {
        return;
    }
    let Ok(rd) = std::fs::read_dir(root) else {
        return;
    };
    for e in rd.flatten() {
        let name = e.file_name().to_string_lossy().to_string();
        if !name.ends_with(".jdk") {
            continue;
        }
        let home = e.path().join("Contents").join("Home");
        push_java_home(home, &name, seen, out);
    }
    let hb = Path::new("/opt/homebrew/opt");
    if hb.is_dir() {
        let Ok(rd) = std::fs::read_dir(hb) else {
            return;
        };
        for e in rd.flatten() {
            let n = e.file_name().to_string_lossy().to_string();
            if n.starts_with("openjdk") || n.starts_with("temurin") {
                push_java_home(e.path(), &n, seen, out);
            }
        }
    }
}

#[cfg(not(windows))]
fn scan_path_env_unix(seen: &mut HashSet<PathBuf>, out: &mut Vec<JavaInstallation>) {
    let Ok(path_env) = std::env::var("PATH") else {
        return;
    };
    let sep = if cfg!(windows) { ';' } else { ':' };
    for piece in path_env.split(sep) {
        let dir = PathBuf::from(piece.trim());
        let exe = dir.join(paths::java_bin_filename());
        if exe.is_file() {
            let Some(parent) = exe.parent().and_then(|b| b.parent()) else {
                continue;
            };
            push_java_home(
                parent.to_path_buf(),
                &format!(
                    "PATH: {}",
                    parent.file_name().unwrap_or_default().to_string_lossy()
                ),
                seen,
                out,
            );
        }
    }
}

pub fn find_all_java_installations() -> Vec<JavaInstallation> {
    let mut seen = HashSet::new();
    let mut out = Vec::new();

    if let Ok(home) = std::env::var("JAVA_HOME") {
        push_java_home(PathBuf::from(home.trim()), "JAVA_HOME", &mut seen, &mut out);
    }

    #[cfg(windows)]
    {
        scan_windows_common_dirs(&mut seen, &mut out);
        scan_path_env(&mut seen, &mut out);
    }

    #[cfg(all(not(windows), not(target_os = "macos")))]
    {
        scan_unix_jvm(&mut seen, &mut out);
        scan_path_env_unix(&mut seen, &mut out);
    }

    #[cfg(target_os = "macos")]
    {
        scan_macos_jvms(&mut seen, &mut out);
        scan_unix_jvm(&mut seen, &mut out);
        scan_path_env_unix(&mut seen, &mut out);
    }

    out.sort_by(|a, b| b.major.cmp(&a.major));
    out
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SystemJavaInstallationsCacheFile<'a> {
    installations: &'a [JavaInstallation],
    scanned_at: DateTime<Utc>,
}

fn parse_cache_raw(raw: &str) -> Option<(Vec<JavaInstallation>, Option<DateTime<Utc>>)> {
    let trim = raw.trim_start();
    if trim.starts_with('[') {
        let list = serde_json::from_str::<Vec<JavaInstallation>>(raw).ok()?;
        return Some((list, None));
    }
    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct Obj {
        installations: Vec<JavaInstallation>,
        #[serde(default)]
        scanned_at: Option<DateTime<Utc>>,
    }
    let o = serde_json::from_str::<Obj>(raw).ok()?;
    Some((o.installations, o.scanned_at))
}

fn load_cached_installations() -> Option<(Vec<JavaInstallation>, Option<DateTime<Utc>>)> {
    let path = paths::system_java_installations_cache_path().ok()?;
    if !path.is_file() {
        return None;
    }
    let raw = std::fs::read_to_string(&path).ok()?;
    parse_cache_raw(&raw)
}

fn save_cached_installations(
    items: &[JavaInstallation],
    scanned_at: DateTime<Utc>,
) -> Result<(), String> {
    let path = paths::system_java_installations_cache_path()?;
    let payload = SystemJavaInstallationsCacheFile {
        installations: items,
        scanned_at,
    };
    let body = serde_json::to_string_pretty(&payload).map_err(|e| e.to_string())?;
    std::fs::write(&path, body.as_bytes()).map_err(|e| e.to_string())
}

pub fn find_all_java_installations_cached(refresh: bool) -> JavaSystemInstallationsSnapshot {
    if !refresh {
        if let Some((installations, scanned_at)) = load_cached_installations() {
            return JavaSystemInstallationsSnapshot {
                installations,
                scanned_at,
            };
        }
    }
    let found = find_all_java_installations();
    let scanned_at = Utc::now();
    let _ = save_cached_installations(&found, scanned_at);
    JavaSystemInstallationsSnapshot {
        installations: found,
        scanned_at: Some(scanned_at),
    }
}
