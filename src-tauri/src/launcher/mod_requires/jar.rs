use std::collections::HashSet;
use std::fs::File;
use std::io::{Cursor, Read, Seek};
use std::path::Path;

use serde_json::Value;

use super::manifests::{JAR_VERSION, fabric_json, forge_toml, implementation_version, quilt_json, read_bytes, read_text};
use super::model::{JarInfo, Source};

pub(super) const NESTED_DEPTH: u8 = 3;

pub(super) fn read_archive<R: Read + Seek>(mut zip: zip::ZipArchive<R>, info: &mut JarInfo, top: bool, depth: u8) {
    let mut nested: Vec<String> = Vec::new();
    if let Some(v) = read_text(&mut zip, "fabric.mod.json").and_then(|s| serde_json::from_str::<Value>(&s).ok()) {
        nested.extend(fabric_json(&v, info, top));
    }
    if let Some(v) = read_text(&mut zip, "quilt.mod.json").and_then(|s| serde_json::from_str::<Value>(&s).ok()) {
        nested.extend(quilt_json(&v, info, top));
    }
    for (toml, source) in [("META-INF/neoforge.mods.toml", Source::NeoForge), ("META-INF/mods.toml", Source::Forge)] {
        if let Some(text) = read_text(&mut zip, toml) {
            let jar_version = if text.contains(JAR_VERSION) {
                read_text(&mut zip, "META-INF/MANIFEST.MF").and_then(|m| implementation_version(&m))
            } else {
                None
            };
            forge_toml(&text, info, top, source, jar_version.as_deref());
        }
    }
    nested.extend(
        zip.file_names()
            .filter_map(|n| n.ok().map(|c| c.to_string()))
            .filter(|n| n.starts_with("META-INF/jarjar/") && n.ends_with(".jar"))
            .collect::<Vec<_>>(),
    );
    if depth == 0 {
        return;
    }
    let mut seen = HashSet::new();
    for name in nested {
        if !seen.insert(name.clone()) {
            continue;
        }
        let Some(bytes) = read_bytes(&mut zip, &name) else { continue };
        if let Ok(inner) = zip::ZipArchive::new(Cursor::new(bytes)) {
            read_archive(inner, info, false, depth - 1);
        }
    }
}

pub(super) fn info_of_bytes(bytes: &[u8]) -> JarInfo {
    let mut info = JarInfo::default();
    if let Ok(zip) = zip::ZipArchive::new(Cursor::new(bytes)) {
        read_archive(zip, &mut info, true, NESTED_DEPTH);
    }
    info
}

pub(super) fn jar_info(p: &Path) -> JarInfo {
    let mut info = JarInfo::default();
    if let Ok(f) = File::open(p) {
        if let Ok(zip) = zip::ZipArchive::new(f) {
            read_archive(zip, &mut info, true, NESTED_DEPTH);
        }
    }
    info
}

pub(crate) struct ModJar {
    pub(super) file: String,
    pub(super) info: JarInfo,
}
