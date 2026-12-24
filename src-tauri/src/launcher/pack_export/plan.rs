use serde_json::{json, Map, Value};

use super::hashes::FileHashes;
use super::job::ExportJob;
use super::lookup::Catalog;
use super::scan::LocalFile;
use super::server_core::ServerCore;
use super::sink::ExportSink;

pub const INDEX_NAME: &str = "modrinth.index.json";
pub const OVERRIDES: &str = "overrides";
pub const SERVER_ROOTS: &[&str] = &["mods", "config", "defaultconfigs", "kubejs"];
const LINKABLE_DIRS: &[&str] = &["mods", "resourcepacks", "shaderpacks"];

pub struct Prepared {
    pub file: LocalFile,
    pub hashes: Option<FileHashes>,
}

pub fn is_candidate(f: &LocalFile) -> bool {
    let seg = f.segments();
    let name = f.lower_name();
    seg.len() == 2 && LINKABLE_DIRS.contains(&seg[0]) && (name.ends_with(".jar") || name.ends_with(".zip"))
}

pub fn icon_ext(bytes: &[u8]) -> &'static str {
    match bytes {
        [0x89, b'P', b'N', b'G', ..] => "png",
        [0xFF, 0xD8, ..] => "jpg",
        [b'G', b'I', b'F', ..] => "gif",
        [b'R', b'I', b'F', b'F', _, _, _, _, b'W', b'E', b'B', b'P', ..] => "webp",
        _ => "png",
    }
}

fn is_server_mod(f: &LocalFile) -> bool {
    f.top() == "mods" && f.lower_name().ends_with(".jar")
}

pub struct MrpackPlan {
    pub linked: Vec<Value>,
    pub embedded: Vec<LocalFile>,
}

impl MrpackPlan {
    pub fn build(items: Vec<Prepared>, catalog: &Catalog) -> Self {
        let mut linked = Vec::new();
        let mut embedded = Vec::new();
        for item in items {
            let remote = item.hashes.as_ref().and_then(|h| catalog.file(&h.sha1).map(|r| (h, r)));
            let Some((hashes, remote)) = remote else {
                embedded.push(item.file);
                continue;
            };
            let sides = catalog.sides(&remote.project_id);
            let (client, server) = sides.map(|s| (s.client_env(), s.server_env())).unwrap_or(("required", "required"));
            if client == "unsupported" {
                embedded.push(item.file);
                continue;
            }
            linked.push(json!({
                "path": item.file.rel,
                "hashes": { "sha1": hashes.sha1, "sha512": hashes.sha512 },
                "env": { "client": client, "server": server },
                "downloads": [remote.url],
                "fileSize": item.file.size,
            }));
        }
        Self { linked, embedded }
    }

    pub fn index(&self, name: &str, version: &str, deps: Map<String, Value>) -> Value {
        json!({
            "formatVersion": 1,
            "game": "minecraft",
            "versionId": version,
            "name": name,
            "files": self.linked,
            "dependencies": deps,
        })
    }

    pub fn write(
        &self,
        sink: &mut dyn ExportSink,
        index: &Value,
        icon: Option<&[u8]>,
        progress: &mut dyn FnMut(u32, u32),
    ) -> Result<u32, String> {
        let body = serde_json::to_vec_pretty(index).map_err(|e| e.to_string())?;
        sink.add_bytes(INDEX_NAME, &body)?;
        if let Some(icon) = icon {
            sink.add_bytes(&format!("icon.{}", icon_ext(icon)), icon)?;
        }
        write_files(sink, &self.embedded, OVERRIDES, progress)
    }
}

pub struct ServerPlan {
    pub files: Vec<LocalFile>,
    pub mods: u32,
    pub client_only: u32,
}

impl ServerPlan {
    pub fn build(items: Vec<Prepared>, catalog: &Catalog) -> Self {
        let mut files = Vec::new();
        let mut mods = 0;
        let mut client_only = 0;
        for item in items {
            if item.file.top() == "mods" {
                if !is_server_mod(&item.file) {
                    continue;
                }
                let server = item
                    .hashes
                    .as_ref()
                    .and_then(|h| catalog.file(&h.sha1))
                    .and_then(|r| catalog.sides(&r.project_id))
                    .map(|s| s.server_env());
                if server == Some("unsupported") {
                    client_only += 1;
                    continue;
                }
                mods += 1;
            }
            files.push(item.file);
        }
        Self { files, mods, client_only }
    }

    pub fn write(
        &self,
        sink: &mut dyn ExportSink,
        core: Option<&ServerCore>,
        progress: &mut dyn FnMut(u32, u32),
    ) -> Result<u32, String> {
        let skipped = write_files(sink, &self.files, "", progress)?;
        if let Some(core) = core {
            sink.add_bytes(&core.jar_name, &core.jar)?;
            sink.add_bytes("start.bat", core.start_bat.as_bytes())?;
            sink.add_executable("start.sh", core.start_sh.as_bytes())?;
        }
        Ok(skipped)
    }
}

fn write_files(
    sink: &mut dyn ExportSink,
    files: &[LocalFile],
    prefix: &str,
    progress: &mut dyn FnMut(u32, u32),
) -> Result<u32, String> {
    let total = files.len() as u32;
    let mut skipped = 0;
    for (i, f) in files.iter().enumerate() {
        ExportJob::check()?;
        let name = if prefix.is_empty() { f.rel.clone() } else { format!("{prefix}/{}", f.rel) };
        if !sink.add_file(&name, &f.abs)? {
            skipped += 1;
        }
        progress(i as u32 + 1, total);
    }
    Ok(skipped)
}
