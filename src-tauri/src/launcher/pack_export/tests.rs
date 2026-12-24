use std::fs;
use std::io::{Cursor, Read};
use std::path::{Path, PathBuf};

use serde_json::{json, Map, Value};

use super::hashes::FileHashes;
use super::lookup::{Catalog, RemoteFile, Sides};
use super::plan::{self, MrpackPlan, Prepared, ServerPlan};
use super::scan::Collector;
use super::server_core::ServerCore;
use super::sink::{ExportSink, FolderSink, ZipSink};
use crate::launcher::modpack;

struct TempDir(PathBuf);

impl TempDir {
    fn new(tag: &str) -> Self {
        let p = std::env::temp_dir().join(format!("bm-export-{tag}-{}-{}", std::process::id(), rand::random::<u32>()));
        fs::create_dir_all(&p).unwrap();
        Self(p)
    }

    fn put(&self, rel: &str, body: &[u8]) {
        let p = self.0.join(rel);
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        fs::write(p, body).unwrap();
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn game() -> TempDir {
    let g = TempDir::new("game");
    g.put("mods/linked.jar", b"linked-mod");
    g.put("mods/client-only.jar", b"client-only-mod");
    g.put("mods/own.jar", b"own-mod");
    g.put("mods/sleeping.jar.disabled", b"disabled-mod");
    g.put("config/мои настройки [1].toml", b"a = 1");
    g.put("config/sub/deep.json", b"{}");
    g.put("resourcepacks/pack.zip", b"pack");
    g.put("logs/latest.log", b"log");
    g.put(".blau/content.json", b"{}");
    #[cfg(windows)]
    let _ = std::os::windows::fs::symlink_dir(g.0.join("config"), g.0.join("config/loop"));
    #[cfg(unix)]
    let _ = std::os::unix::fs::symlink(g.0.join("config"), g.0.join("config/loop"));
    g
}

fn prepare(root: &Path, roots: &[&str]) -> (Vec<Prepared>, u32) {
    let mut c = Collector::new(root);
    for r in roots {
        c.include(r).unwrap();
    }
    let (files, skipped) = c.finish();
    let items = files
        .into_iter()
        .map(|file| {
            let hashes = plan::is_candidate(&file).then(|| FileHashes::of_file(&file.abs).unwrap());
            Prepared { file, hashes }
        })
        .collect();
    (items, skipped)
}

fn sha1_of(root: &Path, rel: &str) -> String {
    FileHashes::of_file(&root.join(rel)).unwrap().sha1
}

fn catalog(root: &Path) -> Catalog {
    let remote = |id: &str, name: &str| RemoteFile {
        project_id: id.into(),
        url: format!("https://cdn.modrinth.com/data/{id}/versions/1/{name}"),
    };
    let sides = |c: &str, s: &str| Sides { client: c.into(), server: s.into() };
    Catalog::with(
        vec![
            (sha1_of(root, "mods/linked.jar"), remote("AAA", "linked.jar")),
            (sha1_of(root, "mods/client-only.jar"), remote("BBB", "client-only.jar")),
        ],
        vec![("AAA".into(), sides("required", "optional")), ("BBB".into(), sides("required", "unsupported"))],
    )
}

fn deps() -> Map<String, Value> {
    let Value::Object(m) = json!({ "minecraft": "1.20.1", "fabric-loader": "0.15.11" }) else { unreachable!() };
    m
}

#[test]
fn mrpack_round_trips_through_importer() {
    let g = game();
    let out = TempDir::new("out");
    let (items, _) = prepare(&g.0, &["mods", "config", "resourcepacks", ".blau", "../escape", "C:/Windows"]);
    let plan = MrpackPlan::build(items, &catalog(&g.0));
    let name = "Сборка: «Друзья» / v2?";
    let index = plan.index(name, "1.0.0", deps());
    let dest = out.0.join("pack.mrpack");
    let mut sink: Box<dyn ExportSink> = Box::new(ZipSink::create(dest.clone()).unwrap());
    let icon = [0x89, b'P', b'N', b'G', 1, 2, 3];
    let lost = plan.write(sink.as_mut(), &index, Some(&icon), &mut |_, _| {}).unwrap();
    sink.finish().unwrap();
    assert_eq!(lost, 0);

    let mut archive = zip::ZipArchive::new(Cursor::new(fs::read(&dest).unwrap())).unwrap();
    let mut raw = String::new();
    archive.by_name("modrinth.index.json").unwrap().read_to_string(&mut raw).unwrap();
    let read: Value = serde_json::from_str(&raw).unwrap();
    assert_eq!(read["name"], name);
    assert_eq!(read["formatVersion"], 1);
    assert_eq!(modpack::launch_version_id(&read["dependencies"]).unwrap(), "1.20.1-fabric");
    assert!(archive.by_name("icon.png").is_ok());

    let linked = modpack::pack_files(&read);
    let mut paths: Vec<&str> = linked.iter().map(|f| f.path.as_str()).collect();
    paths.sort();
    assert_eq!(paths, ["mods/client-only.jar", "mods/linked.jar"]);
    for f in &linked {
        assert_eq!(f.sha1, sha1_of(&g.0, &f.path));
        assert!(f.urls[0].starts_with("https://cdn.modrinth.com/"));
    }
    assert_eq!(read["files"][0]["hashes"]["sha512"].as_str().map(str::len), Some(128));

    let restored = TempDir::new("restored");
    modpack::extract_overrides(&mut archive, &restored.0).unwrap();
    for rel in ["mods/own.jar", "mods/sleeping.jar.disabled", "config/мои настройки [1].toml", "config/sub/deep.json", "resourcepacks/pack.zip"] {
        assert_eq!(fs::read(restored.0.join(rel)).unwrap(), fs::read(g.0.join(rel)).unwrap(), "{rel}");
    }
    assert!(!restored.0.join(".blau").exists());
    assert!(!restored.0.join("logs").exists());
    assert!(!restored.0.join("mods/linked.jar").exists());
}

#[test]
fn server_plan_keeps_only_server_mods_and_configs() {
    let g = game();
    let out = TempDir::new("out");
    let (items, _) = prepare(&g.0, plan::SERVER_ROOTS);
    let plan = ServerPlan::build(items, &catalog(&g.0));
    assert_eq!(plan.client_only, 1);
    assert_eq!(plan.mods, 2);
    let dest = out.0.join("server");
    let mut sink: Box<dyn ExportSink> = Box::new(FolderSink::create(dest.clone()).unwrap());
    plan.write(sink.as_mut(), None, &mut |_, _| {}).unwrap();
    sink.finish().unwrap();
    assert!(!dest.join("start.sh").exists());
    assert!(dest.join("mods/linked.jar").exists());
    assert!(dest.join("mods/own.jar").exists());
    assert!(!dest.join("mods/client-only.jar").exists());
    assert!(!dest.join("mods/sleeping.jar.disabled").exists());
    assert!(dest.join("config/мои настройки [1].toml").exists());
    assert!(!dest.join("resourcepacks").exists());
}

fn fake_core() -> ServerCore {
    ServerCore {
        jar_name: "fabric-server.jar".into(),
        jar: b"PK-core".to_vec(),
        start_bat: "@echo off\r\n".into(),
        start_sh: "#!/bin/sh\n".into(),
    }
}

#[test]
fn server_core_goes_next_to_mods() {
    let g = game();
    let out = TempDir::new("out");
    let (items, _) = prepare(&g.0, plan::SERVER_ROOTS);
    let plan = ServerPlan::build(items, &catalog(&g.0));
    let core = fake_core();

    let dest = out.0.join("server");
    let mut sink: Box<dyn ExportSink> = Box::new(FolderSink::create(dest.clone()).unwrap());
    plan.write(sink.as_mut(), Some(&core), &mut |_, _| {}).unwrap();
    sink.finish().unwrap();
    assert_eq!(fs::read(dest.join("fabric-server.jar")).unwrap(), b"PK-core");
    assert_eq!(fs::read(dest.join("start.bat")).unwrap(), b"@echo off\r\n");
    assert_eq!(fs::read(dest.join("start.sh")).unwrap(), b"#!/bin/sh\n");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(fs::metadata(dest.join("start.sh")).unwrap().permissions().mode() & 0o777, 0o755);
    }

    let zip_path = out.0.join("server.zip");
    let mut sink: Box<dyn ExportSink> = Box::new(ZipSink::create(zip_path.clone()).unwrap());
    plan.write(sink.as_mut(), Some(&core), &mut |_, _| {}).unwrap();
    sink.finish().unwrap();
    let mut archive = zip::ZipArchive::new(fs::File::open(&zip_path).unwrap()).unwrap();
    assert_eq!(archive.by_name("start.sh").unwrap().unix_mode().map(|m| m & 0o777), Some(0o755));
    assert!(archive.by_name("fabric-server.jar").is_ok());
    assert!(archive.by_name("mods/linked.jar").is_ok());
}

#[test]
fn offline_catalog_embeds_everything() {
    let g = game();
    let (items, _) = prepare(&g.0, &["mods"]);
    let plan = MrpackPlan::build(items, &Catalog::offline());
    assert!(plan.linked.is_empty());
    assert_eq!(plan.embedded.len(), 4);
}
