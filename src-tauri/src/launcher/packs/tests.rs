use std::io::Write;
use std::path::{Path, PathBuf};

use super::formats::{from_table, from_version_json};
use super::meta::range;
use super::*;

struct Room(PathBuf);

impl Room {
    fn new(name: &str) -> Self {
        let dir = std::env::temp_dir().join("bm-launcher-tests").join(format!("packs-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        Self(dir)
    }

    fn zip(&self, name: &str, files: &[&str]) -> PathBuf {
        let path = self.0.join(name);
        let mut w = zip::ZipWriter::new(std::fs::File::create(&path).unwrap());
        for f in files {
            w.start_file(*f, zip::write::SimpleFileOptions::default()).unwrap();
            w.write_all(if f.ends_with("pack.mcmeta") { br#"{"pack":{"pack_format":48}}"# } else { b"x" }).unwrap();
        }
        w.finish().unwrap();
        path
    }
}

impl Drop for Room {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn names(path: &Path) -> Vec<String> {
    let zip = zip::ZipArchive::new(std::fs::File::open(path).unwrap()).unwrap();
    let mut out: Vec<String> = zip.file_names().filter_map(Result::ok).map(|n| n.to_string()).collect();
    out.sort();
    out
}

#[test]
fn formats_come_from_table_and_game_file() {
    assert_eq!(from_table("1.21.1", Side::Resource), Some((34, 0)));
    assert_eq!(from_table("1.21.1", Side::Data), Some((48, 0)));
    assert_eq!(from_table("1.21.11", Side::Data), Some((94, 1)));
    assert_eq!(from_table("99.9", Side::Data), None);
    let old = serde_json::json!({ "pack_version": 5 });
    let mid = serde_json::json!({ "pack_version": { "resource": 15, "data": 12 } });
    let new = serde_json::json!({ "pack_version": { "resource_major": 97, "resource_minor": 1, "data_major": 121, "data_minor": 0 } });
    assert_eq!(from_version_json(&old, Side::Data), Some((5, 0)));
    assert_eq!(from_version_json(&mid, Side::Data), Some((12, 0)));
    assert_eq!(from_version_json(&new, Side::Resource), Some((97, 1)));
}

#[test]
fn every_way_to_name_a_range() {
    let fits = |pack: &str, game| range(&format!("{{\"pack\":{pack}}}")).unwrap().fits(game);
    assert!(fits(r#"{"pack_format":15}"#, (15, 0)));
    assert!(!fits(r#"{"pack_format":15}"#, (34, 0)));
    assert!(fits(r#"{"pack_format":15,"supported_formats":[15,48]}"#, (34, 0)));
    assert!(fits(r#"{"pack_format":15,"supported_formats":{"min_inclusive":15,"max_inclusive":34}}"#, (34, 0)));
    assert!(fits(r#"{"min_format":88,"max_format":94}"#, (94, 1)));
    assert!(!fits(r#"{"min_format":[88,0],"max_format":[94,0]}"#, (94, 1)));
    assert!(range("\u{feff}{\"pack\":{\"pack_format\":4}}").is_some());
    assert!(range("{oops").is_none());
}

#[test]
fn nested_pack_is_lifted_to_the_top() {
    let room = Room::new("nested");
    let path = room.zip("Pack.zip", &["Pack-1.0/pack.mcmeta", "Pack-1.0/assets/minecraft/lang/ru.json", "Pack-1.0/pack.png", "readme.txt"]);
    let done = settle(PackKind::Resource, &path, "Pack.zip").unwrap();
    assert_eq!(done.kind, PackKind::Resource);
    assert_eq!(names(&path), ["assets/minecraft/lang/ru.json", "pack.mcmeta", "pack.png"]);
    assert_eq!(look(&path).unwrap().root.as_deref(), Some(""));
}

#[test]
fn packs_go_where_the_game_looks() {
    let room = Room::new("kinds");
    let core = room.zip("core.zip", &["pack.mcmeta", "assets/minecraft/shaders/core/sky.fsh"]);
    assert_eq!(settle(PackKind::Shader, &core, "core.zip").unwrap().kind, PackKind::Resource);
    let real = room.zip("real.zip", &["Real v1/shaders/composite.fsh"]);
    assert_eq!(settle(PackKind::Shader, &real, "real.zip").unwrap().kind, PackKind::Shader);
    assert_eq!(names(&real), ["Real v1/shaders/composite.fsh"]);
    assert_eq!(settle(PackKind::Resource, &real, "real.zip").unwrap().kind, PackKind::Shader);
    let data = room.zip("data.jar", &["pack.mcmeta", "data/lands/worldgen/biome/hill.json", "fabric.mod.json"]);
    let done = settle(PackKind::Data, &data, "data.jar").unwrap();
    assert_eq!((done.file_name.as_str(), done.land), ("data.zip", true));
    assert!(settle(PackKind::Resource, &data, "data.jar").is_err());
    assert!(settle(PackKind::Data, &core, "core.zip").is_err());
    let two = room.zip("two.zip", &["a/pack.mcmeta", "a/data/x/y.json", "b/pack.mcmeta", "b/assets/x/y.json"]);
    assert!(settle(PackKind::Data, &two, "two.zip").is_err());
    std::fs::write(room.0.join("bad.zip"), b"<html>").unwrap();
    assert!(settle(PackKind::Data, &room.0.join("bad.zip"), "bad.zip").is_err());
}

#[test]
fn land_pack_is_baked_only_after_the_world_was_opened() {
    let room = Room::new("baked");
    let pack = room.zip("land.zip", &["pack.mcmeta", "data/lands/dimension/moon.json"]);
    let plain = room.zip("plain.zip", &["pack.mcmeta", "data/lands/recipe/pie.json"]);
    let level = std::fs::File::create(room.0.join("level.dat")).unwrap();
    let now = std::time::SystemTime::now();
    level.set_modified(now - std::time::Duration::from_secs(600)).unwrap();
    assert!(!baked_into(&room.0, &pack));
    level.set_modified(now + std::time::Duration::from_secs(600)).unwrap();
    assert!(baked_into(&room.0, &pack));
    assert!(!baked_into(&room.0, &plain));
}
