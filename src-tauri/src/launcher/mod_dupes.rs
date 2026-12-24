use std::cmp::Ordering;
use std::collections::HashMap;
use std::fs::{self, File};
use std::io::Read;
use std::path::Path;

use serde::Serialize;
use serde_json::Value;

use crate::launcher::content::{self, ContentManifest};
use crate::launcher::instances;

const MODS: &str = "mods";
const DISABLED: &str = ".disabled";

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct JarMod {
    pub(crate) id: String,
    pub(crate) name: Option<String>,
    pub(crate) version: Option<String>,
}

fn zip_text(archive: &mut zip::ZipArchive<File>, name: &str) -> Option<String> {
    let mut entry = archive.by_name(name).ok()?;
    let mut s = String::new();
    entry.read_to_string(&mut s).ok()?;
    Some(s)
}

fn quoted_after<'a>(s: &'a str, key: &str) -> Option<&'a str> {
    let rest = s[s.find(key)? + key.len()..].trim_start();
    let q = rest.chars().next()?;
    if !matches!(q, '\'' | '"') {
        return None;
    }
    let body = &rest[1..];
    Some(&body[..body.find(q)?])
}

fn real_version(v: Option<&str>) -> Option<String> {
    v.map(str::trim).filter(|v| !v.is_empty() && !v.contains("${")).map(str::to_string)
}

pub(crate) fn jar_mods(p: &Path) -> Vec<JarMod> {
    let Ok(f) = File::open(p) else {
        return Vec::new();
    };
    let Ok(mut archive) = zip::ZipArchive::new(f) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    if let Some(v) = zip_text(&mut archive, "fabric.mod.json").and_then(|s| serde_json::from_str::<Value>(&s).ok()) {
        if let Some(id) = v["id"].as_str() {
            out.push(JarMod {
                id: id.to_string(),
                name: v["name"].as_str().map(str::to_string),
                version: real_version(v["version"].as_str()),
            });
        }
    }
    if let Some(v) = zip_text(&mut archive, "quilt.mod.json").and_then(|s| serde_json::from_str::<Value>(&s).ok()) {
        let ql = &v["quilt_loader"];
        if let Some(id) = ql["id"].as_str() {
            out.push(JarMod {
                id: id.to_string(),
                name: ql["metadata"]["name"].as_str().map(str::to_string),
                version: real_version(ql["version"].as_str()),
            });
        }
    }
    for toml in ["META-INF/neoforge.mods.toml", "META-INF/mods.toml"] {
        if let Some(text) = zip_text(&mut archive, toml) {
            let mut current: Option<usize> = None;
            let mut about_mods = true;
            for line in text.lines() {
                let t = line.trim();
                if t.starts_with('[') {
                    current = None;
                    about_mods = t.starts_with("[[mods]]");
                }
                if about_mods && t.starts_with("modId") {
                    if let Some(id) = quoted_after(t, "=") {
                        out.push(JarMod { id: id.to_string(), name: None, version: None });
                        current = Some(out.len() - 1);
                    }
                } else if let Some(i) = current {
                    if t.starts_with("displayName") && out[i].name.is_none() {
                        out[i].name = quoted_after(t, "=").map(str::to_string);
                    } else if t.starts_with("version") && out[i].version.is_none() {
                        out[i].version = real_version(quoted_after(t, "="));
                    }
                }
            }
            break;
        }
    }
    out
}

fn chunks(v: &str) -> Vec<Result<u64, String>> {
    v.split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|s| !s.is_empty())
        .map(|s| s.parse::<u64>().map_err(|_| s.to_ascii_lowercase()))
        .collect()
}

pub(crate) fn compare_versions(a: &str, b: &str) -> Ordering {
    let (a, b) = (chunks(a), chunks(b));
    for (x, y) in a.iter().zip(b.iter()) {
        let o = match (x, y) {
            (Ok(x), Ok(y)) => x.cmp(y),
            (Ok(_), Err(_)) => Ordering::Greater,
            (Err(_), Ok(_)) => Ordering::Less,
            (Err(x), Err(y)) => x.cmp(y),
        };
        if o != Ordering::Equal {
            return o;
        }
    }
    a.len().cmp(&b.len())
}

struct Present {
    file: String,
    on_disk: String,
    jar: JarMod,
}

fn present(game_dir: &Path, enabled_only: bool) -> Vec<Present> {
    let Ok(rd) = fs::read_dir(game_dir.join(MODS)) else {
        return Vec::new();
    };
    let mut names: Vec<String> = rd.flatten().filter_map(|e| e.file_name().to_str().map(str::to_string)).collect();
    names.sort();
    let mut out = Vec::new();
    for on_disk in names {
        let lower = on_disk.to_ascii_lowercase();
        let file = if lower.ends_with(".jar") {
            on_disk.clone()
        } else if lower.ends_with(".jar.disabled") && !enabled_only {
            on_disk[..on_disk.len() - DISABLED.len()].to_string()
        } else {
            continue;
        };
        let path = game_dir.join(MODS).join(&on_disk);
        if !path.is_file() {
            continue;
        }
        if let Some(jar) = jar_mods(&path).into_iter().next() {
            out.push(Present { file, on_disk, jar });
        }
    }
    out
}

pub(crate) fn twin_of_jar(game_dir: &Path, jar: &Path, file_name: &str) -> Option<String> {
    let fresh = jar_mods(jar);
    if fresh.is_empty() {
        return None;
    }
    present(game_dir, false)
        .into_iter()
        .filter(|p| !p.file.eq_ignore_ascii_case(file_name))
        .find(|p| fresh.iter().any(|f| f.id == p.jar.id))
        .map(|p| p.file)
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DuplicateMod {
    pub mod_id: String,
    pub name: String,
    pub keep: String,
    pub extra: Vec<String>,
}

fn rank(p: &Present, manifest: &ContentManifest) -> (u8, u8) {
    let entry = manifest.projects.iter().find(|(_, e)| e.folder == MODS && e.file_name.eq_ignore_ascii_case(&p.file));
    let tracked = match entry {
        Some((key, _)) if !key.starts_with("cf:") => 2,
        Some(_) => 1,
        None => 0,
    };
    let chosen = u8::from(entry.is_some_and(|(_, e)| !e.dependency));
    (tracked, chosen)
}

fn better(a: &Present, b: &Present, manifest: &ContentManifest) -> Ordering {
    let by_version = match (&a.jar.version, &b.jar.version) {
        (Some(x), Some(y)) => compare_versions(x, y),
        _ => Ordering::Equal,
    };
    by_version
        .then_with(|| rank(a, manifest).cmp(&rank(b, manifest)))
        .then_with(|| b.file.to_lowercase().cmp(&a.file.to_lowercase()))
}

pub(crate) fn find(game_dir: &Path) -> Vec<DuplicateMod> {
    let manifest = content::load_manifest(game_dir);
    let mut groups: HashMap<String, Vec<Present>> = HashMap::new();
    for p in present(game_dir, true) {
        groups.entry(p.jar.id.clone()).or_default().push(p);
    }
    let mut out: Vec<DuplicateMod> = groups
        .into_iter()
        .filter(|(_, list)| list.len() > 1)
        .map(|(mod_id, mut list)| {
            list.sort_by(|a, b| better(b, a, &manifest));
            let keep = list.remove(0);
            DuplicateMod {
                name: keep.jar.name.clone().filter(|n| !n.trim().is_empty()).unwrap_or_else(|| mod_id.clone()),
                mod_id,
                keep: keep.on_disk,
                extra: list.into_iter().map(|p| p.on_disk).collect(),
            }
        })
        .collect();
    out.sort_by_key(|d| d.name.to_lowercase());
    out
}

pub fn duplicates(row_id: &str) -> Result<Vec<DuplicateMod>, String> {
    let (_, game_dir) = instances::resolve_launch_target(row_id)?;
    Ok(find(&game_dir))
}

pub(crate) fn drop_extra(game_dir: &Path, mod_id: &str) -> Result<Vec<String>, String> {
    let Some(dupe) = find(game_dir).into_iter().find(|d| d.mod_id == mod_id) else {
        return Ok(Vec::new());
    };
    let mut manifest = content::load_manifest(game_dir);
    let mut removed = Vec::new();
    for file in &dupe.extra {
        content::to_trash(&game_dir.join(MODS).join(file))?;
        let keys: Vec<String> = manifest
            .projects
            .iter()
            .filter(|(_, e)| e.folder == MODS && e.file_name.eq_ignore_ascii_case(file))
            .map(|(k, _)| k.clone())
            .collect();
        for key in keys {
            manifest.projects.remove(&key);
            manifest.aliases.insert(key, dupe.keep.clone());
        }
        removed.push(file.clone());
    }
    content::save_manifest(game_dir, &manifest)?;
    Ok(removed)
}

pub fn remove_duplicate(row_id: &str, mod_id: &str) -> Result<Vec<String>, String> {
    let (_, game_dir) = instances::resolve_launch_target(row_id)?;
    drop_extra(&game_dir, mod_id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn jar(path: &Path, inner: &str, text: &str) {
        let f = File::create(path).unwrap();
        let mut z = zip::ZipWriter::new(f);
        z.start_file(inner, zip::write::SimpleFileOptions::default()).unwrap();
        z.write_all(text.as_bytes()).unwrap();
        z.finish().unwrap();
    }

    fn scratch(tag: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("bm-mod-dupes-{tag}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join(MODS)).unwrap();
        dir
    }

    fn fabric(path: &Path, id: &str, version: &str) {
        jar(path, "fabric.mod.json", &format!(r#"{{"id":"{id}","name":"Fabric API","version":"{version}"}}"#));
    }

    #[test]
    fn versions_compare_by_numbers() {
        assert_eq!(compare_versions("0.169.4+26.3", "0.169.10+26.3"), Ordering::Less);
        assert_eq!(compare_versions("0.169.4+26.3", "0.169.4+26.3"), Ordering::Equal);
        assert_eq!(compare_versions("1.2", "1.2.1"), Ordering::Less);
    }

    #[test]
    fn same_mod_from_two_sites_is_one_duplicate() {
        let dir = scratch("1");
        let mods = dir.join(MODS);
        fabric(&mods.join("fabric-api-0.169.4+26.3.jar"), "fabric-api", "0.169.4+26.3");
        fabric(&mods.join("fabric-api-0.169.4-26.3.jar"), "fabric-api", "0.169.4+26.3");
        fabric(&mods.join("other.jar"), "other", "1.0");
        let mut manifest = ContentManifest::default();
        manifest.projects.insert(
            "P7dR8mSH".into(),
            content::InstalledEntry { file_name: "fabric-api-0.169.4+26.3.jar".into(), folder: MODS.into(), ..Default::default() },
        );
        manifest.projects.insert(
            "cf:306612".into(),
            content::InstalledEntry { file_name: "fabric-api-0.169.4-26.3.jar".into(), folder: MODS.into(), dependency: true, ..Default::default() },
        );
        content::save_manifest(&dir, &manifest).unwrap();

        let found = find(&dir);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].keep, "fabric-api-0.169.4+26.3.jar");
        assert_eq!(found[0].extra, vec!["fabric-api-0.169.4-26.3.jar".to_string()]);

        assert_eq!(twin_of_jar(&dir, &dir.join("mods").join("fabric-api-0.169.4-26.3.jar"), "fabric-api-0.169.4-26.3.jar").as_deref(), Some("fabric-api-0.169.4+26.3.jar"));

        let removed = drop_extra(&dir, "fabric-api").unwrap();
        assert_eq!(removed, vec!["fabric-api-0.169.4-26.3.jar".to_string()]);
        assert!(!mods.join("fabric-api-0.169.4-26.3.jar").exists());
        let after = content::load_manifest(&dir);
        assert!(!after.projects.contains_key("cf:306612"));
        assert_eq!(after.aliases.get("cf:306612").map(String::as_str), Some("fabric-api-0.169.4+26.3.jar"));
        assert!(find(&dir).is_empty());
    }

    #[test]
    fn newer_version_wins_and_disabled_copies_are_left_alone() {
        let dir = scratch("2");
        let mods = dir.join(MODS);
        fabric(&mods.join("a.jar"), "sodium", "0.9.3");
        fabric(&mods.join("b.jar"), "sodium", "0.9.4");
        fabric(&mods.join("c.jar.disabled"), "sodium", "0.9.9");
        let found = find(&dir);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].keep, "b.jar");
        assert_eq!(found[0].extra, vec!["a.jar".to_string()]);
    }
}
