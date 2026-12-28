use std::collections::HashMap;
use std::io::Write;

use fastnbt::Value;

use super::*;
use crate::launcher::launcher_import::importer::{plan, settle};
use crate::launcher::file_copy::CancelToken;

struct Yard {
    dir: PathBuf,
}

impl Yard {
    fn new(tag: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("blau-legacy-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join(PROFILES), "{}").unwrap();
        Self { dir }
    }

    fn version(&self, id: &str, family: &str, parent: Option<&str>, lib: Option<&str>) {
        let dir = self.dir.join("versions").join(id);
        std::fs::create_dir_all(&dir).unwrap();
        let libs: Vec<_> = lib.iter().map(|l| serde_json::json!({ "name": l })).collect();
        let mut json = serde_json::json!({ "id": id, "family": family, "libraries": libs });
        if let Some(p) = parent {
            json["inheritsFrom"] = p.into();
        }
        std::fs::write(dir.join(format!("{id}.json")), json.to_string()).unwrap();
    }

    fn jar(&self, at: &str, name: &str, files: &[(&str, &str)]) {
        let dir = self.dir.join(at).join("mods");
        std::fs::create_dir_all(&dir).unwrap();
        let mut zip = zip::ZipWriter::new(std::fs::File::create(dir.join(name)).unwrap());
        for (file, body) in files {
            zip.start_file(*file, zip::write::SimpleFileOptions::default()).unwrap();
            zip.write_all(body.as_bytes()).unwrap();
        }
        zip.finish().unwrap();
    }

    fn fabric(&self, at: &str, name: &str, range: &str) {
        let body = serde_json::json!({ "id": "m", "version": "1", "depends": { "minecraft": range } }).to_string();
        self.jar(at, name, &[("fabric.mod.json", &body)]);
    }

    fn world(&self, at: &str, name: &str, version: Option<&str>, brands: &[&str]) {
        let dir = self.dir.join(at).join("saves").join(name);
        std::fs::create_dir_all(&dir).unwrap();
        let mut data = HashMap::new();
        if let Some(v) = version {
            data.insert("Version".to_string(), Value::Compound(HashMap::from([("Name".to_string(), Value::String(v.into()))])));
        }
        if !brands.is_empty() {
            data.insert("ServerBrands".to_string(), Value::List(brands.iter().map(|b| Value::String((*b).into())).collect()));
        }
        let root = Value::Compound(HashMap::from([("Data".to_string(), Value::Compound(data))]));
        let mut gz = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
        gz.write_all(&fastnbt::to_bytes(&root).unwrap()).unwrap();
        std::fs::write(dir.join("level.dat"), gz.finish().unwrap()).unwrap();
    }

    fn found(&self) -> Vec<FoundInstance> {
        LegacyLauncherSource.scan(&self.dir)
    }
}

impl Drop for Yard {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

fn one<'a>(list: &'a [FoundInstance], launch_id: &str) -> &'a FoundInstance {
    let hits: Vec<_> = list.iter().filter(|f| f.launch_id.as_deref() == Some(launch_id)).collect();
    assert_eq!(hits.len(), 1, "{launch_id}: {list:?}");
    hits[0]
}

fn worlds(item: &FoundInstance) -> Vec<&str> {
    item.share.as_ref().unwrap().worlds.iter().map(String::as_str).collect()
}

fn mods(item: &FoundInstance) -> Vec<&str> {
    item.share.as_ref().unwrap().mods.iter().map(String::as_str).collect()
}

fn mixed(tag: &str) -> Yard {
    let y = Yard::new(tag);
    y.version("1.20.1", "1.20", None, None);
    y.version("Fabric 1.20.1", "Fabric-1.20", Some("1.20.1"), Some("net.fabricmc:fabric-loader:0.20.1"));
    y.version("1.16.5", "1.16", None, None);
    y.version("Forge 1.16.5", "Forge-1.16", Some("1.16.5"), Some("net.minecraftforge:forge:1.16.5-36"));
    y.version("ForgeOptiFine 1.16.5", "Forge-1.16", Some("Forge 1.16.5"), Some("optifine:OptiFine:1.16.5_HD"));
    y.fabric("", "sodium.jar", "~1.20.1");
    y.fabric("", "off.jar.disabled", ">=1.20");
    y.fabric("", "future.jar", ">=26.4");
    let toml = "[[mods]]\nmodId=\"jei\"\n[[dependencies.jei]]\nmodId=\"minecraft\"\nmandatory=true\nversionRange=\"[1.16.5,1.17)\"\n";
    y.jar("", "jei.jar", &[("META-INF/mods.toml", toml)]);
    y.world("", "Дом", Some("1.20.1"), &["vanilla", "fabric"]);
    y.world("", "Forge", Some("1.16.5"), &["forge"]);
    y.world("", "New", Some("26.4.1"), &["vanilla"]);
    y.world("", "Ancient", None, &[]);
    std::fs::create_dir_all(y.dir.join("saves/Broken/region")).unwrap();
    y
}

#[test]
fn shared_heap_is_split_by_version_and_loader() {
    let y = mixed("split");
    let found = y.found();
    let fabric = one(&found, "1.20.1-fabric");
    assert_eq!((mods(fabric), worlds(fabric)), (vec!["off.jar.disabled", "sodium.jar"], vec!["Дом"]));
    let forge = one(&found, "1.16.5-forge");
    assert_eq!((mods(forge), worlds(forge)), (vec!["jei.jar"], vec!["Forge"]));
    assert_eq!(worlds(one(&found, "26.4.1")), ["New"]);
    assert_eq!(worlds(one(&found, "1.8.9")), ["Ancient"]);
    assert!(found.iter().all(|f| f.launch_id.as_deref() != Some("1.20.1")));
    let unsure = found.iter().find(|f| !f.homes.is_empty()).unwrap();
    assert_eq!(unsure.unsure, ["Broken", "future.jar"]);
    assert!(unsure.homes.contains(&"26.4-fabric".to_string()));
}

#[test]
fn every_world_and_mod_has_a_home() {
    let y = mixed("all");
    let found = y.found();
    for kind in ["mods", "saves"] {
        for e in std::fs::read_dir(y.dir.join(kind)).unwrap().flatten() {
            let name = e.file_name().to_string_lossy().into_owned();
            let homes = found.iter().filter_map(|f| f.share.as_ref()).filter(|s| s.has_mod(&name) || s.worlds.contains(&name)).count();
            assert!(homes > 0, "{name}");
        }
    }
}

#[test]
fn unsure_things_go_where_the_player_said() {
    let y = mixed("place");
    let found = y.found();
    let id = found.iter().find(|f| !f.homes.is_empty()).unwrap().id.clone();
    let near = settle(found.clone(), &HashMap::from([(id.clone(), "1.20.1-fabric".to_string())]));
    let fabric = one(&near, "1.20.1-fabric");
    assert_eq!(worlds(fabric), ["Broken", "Дом"]);
    assert_eq!(fabric.also, [id.clone()]);
    let alone: Vec<_> = found.iter().filter(|f| f.id == id).cloned().collect();
    let apart = settle(alone.clone(), &HashMap::from([(id.clone(), "1.20.1-fabric".to_string())]));
    assert_eq!(worlds(one(&apart, "1.20.1-fabric")), ["Broken"]);
    let foreign = settle(alone, &HashMap::from([(id, "1.2-fabric".to_string())]));
    assert_eq!(foreign[0].launch_id, None);
}

#[test]
fn separate_folders_are_found_next_to_the_shared_one() {
    let y = mixed("homes");
    y.version("26.4.1", "26.4", None, None);
    y.version("26.4", "26.4", None, None);
    y.fabric("home/Fabric 1.20.1", "own.jar", "*");
    y.world("home/26.4", "Family", Some("26.4.1"), &["vanilla"]);
    let found = y.found();
    let home = |name: &str| found.iter().filter(|f| f.game_dir.ends_with(name)).collect::<Vec<_>>();
    let own = home("home/Fabric 1.20.1");
    assert_eq!((own.len(), own[0].launch_id.as_deref(), own[0].mods), (1, Some("1.20.1-fabric"), 1));
    let family = home("home/26.4");
    assert_eq!((family.len(), family[0].launch_id.as_deref()), (1, Some("26.4.1")));
    assert!(found.iter().any(|f| f.game_dir == y.dir && f.worlds > 0));
}

#[test]
fn empty_family_folder_is_one_instance_of_the_last_played_version() {
    let y = Yard::new("empty-family");
    for (id, world) in [("26.4", 5000), ("26.4.1", 5001)] {
        y.version(id, "26.4", None, None);
        let mut zip = zip::ZipWriter::new(std::fs::File::create(y.dir.join(format!("versions/{id}/{id}.jar"))).unwrap());
        zip.start_file("version.json", zip::write::SimpleFileOptions::default()).unwrap();
        zip.write_all(format!("{{\"world_version\":{world}}}").as_bytes()).unwrap();
        zip.finish().unwrap();
    }
    std::fs::create_dir_all(y.dir.join("home/26.4/saves")).unwrap();
    for (played, wanted) in [("version:5000\n", "26.4"), ("version:5001\n", "26.4.1"), ("", "26.4.1")] {
        std::fs::write(y.dir.join("home/26.4/options.txt"), played).unwrap();
        let ids: Vec<_> = y.found().into_iter().map(|f| f.launch_id.unwrap()).collect();
        assert_eq!(ids, [wanted]);
    }
    std::fs::write(y.dir.join("options.txt"), "version:5000\n").unwrap();
    let ids: Vec<_> = y.found().into_iter().map(|f| f.launch_id.unwrap()).collect();
    assert_eq!(ids, ["26.4", "26.4.1"]);
}

#[test]
fn installed_versions_without_a_parent_are_still_understood() {
    let y = Yard::new("merged");
    y.version("Fabric 26.4", "Fabric-26.4", None, Some("net.fabricmc:fabric-loader:0.20.1"));
    y.version("ForgeOptiFine 1.16.5", "Forge-1.16", None, Some("net.minecraftforge:forge:1.16.5-36"));
    y.version("OptiFine 1.20.1", "1.20", None, Some("optifine:OptiFine:1.20.1_HD"));
    y.version("Fabric 26w50a", "Fabric-26.5", None, Some("net.fabricmc:fabric-loader:0.20.1"));
    let mut zip = zip::ZipWriter::new(std::fs::File::create(y.dir.join("versions/Fabric 26w50a/Fabric 26w50a.jar")).unwrap());
    zip.start_file("version.json", zip::write::SimpleFileOptions::default()).unwrap();
    zip.write_all(b"{\"id\":\"26w50a\"}").unwrap();
    zip.finish().unwrap();
    std::fs::create_dir_all(y.dir.join("home/Fabric 26.4/saves")).unwrap();
    std::fs::write(y.dir.join("options.txt"), "").unwrap();
    let mut names: Vec<_> = LegacyLauncherSource::profiles(&Installed::all(&y.dir.join("versions")).iter().collect::<Vec<_>>())
        .iter()
        .map(|p| (p.title(), p.launch_id().unwrap()))
        .collect();
    names.sort();
    let pair = |a: &str, b: &str| (a.to_string(), b.to_string());
    assert_eq!(
        names,
        [pair("Fabric 26.4", "26.4-fabric"), pair("Fabric 26w50a", "26w50a-fabric"), pair("Forge 1.16.5", "1.16.5-forge"), pair("Minecraft 1.20.1", "1.20.1")]
    );
    assert!(y.found().iter().any(|f| f.name == "Fabric 26.4" && f.game_dir.ends_with("home/Fabric 26.4")));
}

#[test]
fn settings_lead_to_a_moved_game_folder() {
    let text = "a=1\nminecraft.gamedir.separate=none\nminecraft.gamedir=C\\:\\\\\\u0418\\u0433\\u0440\\u044B\\\\game\n";
    assert_eq!(setting(text, "minecraft.gamedir").as_deref(), Some("C:\\Игры\\game"));
    let y = mixed("moved");
    let launcher = Yard::new("moved-launcher");
    std::fs::remove_file(launcher.dir.join(PROFILES)).unwrap();
    let escaped = y.dir.to_string_lossy().replace('\\', "\\\\").replace(':', "\\:");
    std::fs::create_dir_all(launcher.dir.join("legacy/Minecraft")).unwrap();
    std::fs::write(launcher.dir.join("legacy/Minecraft/tl.properties"), format!("minecraft.gamedir={escaped}\n")).unwrap();
    assert_eq!(launcher.found().len(), y.found().len());
}

#[test]
fn copy_takes_only_its_own_share() {
    let y = mixed("copy");
    y.world("home/26.4", "Family", Some("26.4.1"), &["vanilla"]);
    std::fs::create_dir_all(y.dir.join("screenshots")).unwrap();
    std::fs::write(y.dir.join("screenshots/a.png"), "x").unwrap();
    std::fs::write(y.dir.join("options.txt"), "x").unwrap();
    std::fs::write(y.dir.join("mods/readme.txt"), "x").unwrap();
    let found = y.found();
    let fabric = found.iter().find(|f| f.launch_id.as_deref() == Some("1.20.1-fabric")).unwrap();
    let target = Yard::new("copy-target");
    for (sub, again) in [("one", false), ("two", true)] {
        let to = target.dir.join(sub);
        let token = CancelToken::default();
        plan(&y.dir, &to, fabric.share.clone(), again, &token).unwrap().run(&token, |_, _| {}).unwrap();
        for yes in ["saves/Дом/level.dat", "mods/sodium.jar", "mods/off.jar.disabled", "mods/readme.txt", "options.txt"] {
            assert!(to.join(yes).is_file(), "{yes}");
        }
        for no in ["saves/New", "saves/Forge", "mods/jei.jar", "mods/future.jar", "home", "versions", PROFILES] {
            assert!(!to.join(no).exists(), "{no}");
        }
        assert_eq!(to.join("screenshots/a.png").exists(), !again);
    }
    assert!(y.dir.join("saves/Дом/level.dat").is_file() && y.dir.join("saves/New/level.dat").is_file());
}

#[test]
#[ignore]
fn show_real() {
    for root in LegacyLauncherSource.default_roots().into_iter().filter(|r| r.is_dir()) {
        for f in LegacyLauncherSource.scan(&root) {
            println!("{} | {} | {:?} | mods {} worlds {} | {}", root.display(), f.name, f.launch_id, f.mods, f.worlds, f.path);
        }
    }
}
