use std::io::Write;

use super::*;
use crate::launcher::file_copy::CancelToken;
use crate::launcher::launcher_import::importer::plan;

const PACK: &str = "Real realistic world (rea Real realistic world (rea";

struct Yard(PathBuf);

impl Yard {
    fn new(tag: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("blau-tl-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let yard = Self(dir);
        yard.file(&format!("game/{PROFILES}"), "{}");
        yard
    }

    fn game(&self) -> PathBuf {
        self.0.join("game")
    }

    fn file(&self, at: &str, body: &str) {
        let path = self.0.join(at);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, body).unwrap();
    }

    fn zip(&self, at: &str, entry: &str, body: &str) {
        self.file(at, "");
        let mut zip = zip::ZipWriter::new(std::fs::File::create(self.0.join(at)).unwrap());
        zip.start_file(entry, zip::write::SimpleFileOptions::default()).unwrap();
        zip.write_all(body.as_bytes()).unwrap();
        zip.finish().unwrap();
    }

    fn version(&self, id: &str, game: &str, libs: &[&str]) {
        let libs: Vec<_> = libs.iter().map(|l| serde_json::json!({ "name": l })).collect();
        self.file(&format!("game/versions/{id}/{id}.json"), &serde_json::json!({ "id": id, "libraries": libs }).to_string());
        self.zip(&format!("game/versions/{id}/{id}.jar"), "version.json", &serde_json::json!({ "id": game }).to_string());
        self.file(&format!("game/versions/{id}/{DETAILS}"), "{}");
    }

    fn like_sandbox(&self) {
        self.version("26.4.1", "26.4.1", &[]);
        self.version("Fabric 26.4", "26.4", &["net.fabricmc:fabric-loader:0.20.1"]);
        self.version(PACK, "1.20.1", &["net.minecraftforge:forgespi:7.0.1", "net.minecraftforge:fmlloader:1.20.1-47.4.10"]);
        self.file(&format!("game/versions/{PACK}/mods/alexsmobs.jar"), "x");
        self.file(&format!("game/versions/{PACK}/saves/Новый мир/level.dat"), "x");
        self.file(&format!("game/versions/{PACK}/config/a.toml"), "x");
        self.file(&format!("game/versions/{PACK}/Real realistic world (realistic) (realistic world).zip"), "x");
        let fabric = serde_json::json!({ "id": "m", "version": "1", "depends": { "minecraft": "26.4" } }).to_string();
        self.zip("game/mods/lamp.jar", "fabric.mod.json", &fabric);
    }
}

impl Drop for Yard {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[test]
fn packs_stay_whole_and_the_shared_pile_is_sorted() {
    let yard = Yard::new("sort");
    yard.like_sandbox();
    let found = TLauncherSource.scan(&yard.game());
    assert_eq!(found.len(), 3, "{found:?}");
    let pack = &found[0];
    assert_eq!(pack.name, "Real realistic world (realistic) (realistic world)");
    assert_eq!(pack.launch_id.as_deref(), Some("1.20.1-forge"));
    assert_eq!(pack.loader_version.as_deref(), Some("47.4.10"));
    assert_eq!((pack.mods, pack.worlds), (1, 1));
    let fabric = found.iter().find(|f| f.launch_id.as_deref() == Some("26.4-fabric")).unwrap();
    assert_eq!(fabric.mods, 1);
    let plain = found.iter().find(|f| f.launch_id.as_deref() == Some("26.4.1")).unwrap();
    assert_eq!(plain.mods, 0);
}

#[test]
fn old_pack_without_version_in_jar_reads_libraries() {
    let yard = Yard::new("old");
    let json = serde_json::json!({ "id": "Magic", "libraries": [{ "name": "net.minecraftforge:forge:1.12.2-14.23.5.2860" }] });
    yard.file("game/versions/Magic/Magic.json", &json.to_string());
    yard.file("game/versions/Magic/mods/a.jar", "x");
    let found = TLauncherSource.scan(&yard.game());
    assert_eq!(found[0].launch_id.as_deref(), Some("1.12.2-forge"));
    assert_eq!(found[0].name, "Magic");
}

#[test]
fn moved_game_folder_is_found_through_settings() {
    let yard = Yard::new("moved");
    yard.like_sandbox();
    let path = yard.game().to_string_lossy().replace('\\', "\\\\").replace(':', "\\:");
    yard.file("settings/tlauncher-2.0.properties", &format!("settings.version=3\nminecraft.gamedir={path}\n"));
    assert_eq!(TLauncherSource.scan(&yard.0.join("settings")).len(), 3);
    std::fs::remove_file(yard.game().join(PROFILES)).unwrap();
    assert!(TLauncherSource.scan(&yard.game()).is_empty());
}

#[test]
fn launcher_leftovers_are_not_copied() {
    let yard = Yard::new("copy");
    yard.like_sandbox();
    let target = yard.0.join("target");
    let source = yard.game().join("versions").join(PACK);
    let token = CancelToken::default();
    plan(&source, &target, None, false, &token).unwrap().run(&token, |_, _| {}).unwrap();
    let mut names: Vec<String> = std::fs::read_dir(&target).unwrap().flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect();
    names.sort();
    assert_eq!(names, ["config", "mods", "saves"]);
    assert!(target.join("saves/Новый мир/level.dat").is_file());
}

#[test]
fn every_world_arrives_with_the_same_bytes() {
    let yard = Yard::new("worlds");
    yard.like_sandbox();
    let shared = ["Первый", "Без версии", "Только регионы"];
    for name in &shared[..2] {
        yard.file(&format!("game/saves/{name}/level.dat"), name);
    }
    for name in shared {
        yard.file(&format!("game/saves/{name}/region/r.0.0.mca"), &format!("{name} земля"));
    }
    yard.file(&format!("game/versions/{PACK}/saves/Новый мир/region/r.0.0.mca"), "пак");
    yard.file("game/versions/Broken/saves/Сломанная версия/region/r.0.0.mca", "цел");
    let found = TLauncherSource.scan(&yard.game());
    let token = CancelToken::default();
    let mut arrived = std::collections::BTreeMap::new();
    for (i, item) in found.iter().enumerate() {
        let target = yard.0.join(format!("target{i}"));
        plan(&item.game_dir, &target, item.share.clone(), false, &token).unwrap().run(&token, |_, _| {}).unwrap();
        for world in std::fs::read_dir(target.join("saves")).into_iter().flatten().flatten() {
            let land = std::fs::read_to_string(world.path().join("region/r.0.0.mca")).unwrap();
            let twice = arrived.insert(world.file_name().to_string_lossy().into_owned(), land);
            assert!(twice.is_none());
        }
    }
    let wanted = [("Первый", "Первый земля"), ("Без версии", "Без версии земля"), ("Только регионы", "Только регионы земля"), ("Новый мир", "пак"), ("Сломанная версия", "цел")];
    let wanted = wanted.into_iter().map(|(a, b)| (a.to_string(), b.to_string())).collect();
    assert_eq!(arrived, wanted);
    for (name, _) in &shared.map(|n| (n, ())) {
        assert!(yard.game().join("saves").join(name).is_dir());
    }
}
