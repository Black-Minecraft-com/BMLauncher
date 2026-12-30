use super::*;
use crate::launcher::file_copy::CancelToken;
use crate::launcher::launcher_import::importer::plan;

struct Yard(PathBuf);

impl Drop for Yard {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

impl Yard {
    fn new(name: &str) -> Self {
        let root = std::env::temp_dir().join(format!("bm-millida-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        Self(root)
    }

    fn put(&self, path: &str, body: &str) {
        let file = self.0.join(path);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, body).unwrap();
    }
}

const LISTED: &str = r#"[
    {"name":"Моя сборка","version":"1.21.1","fabric":true,"loader":"fabric","loader_version":null,"icon":null},
    {"name":"Щит и Ёж 2","version":"1.20.1","fabric":false,"loader":"forge","loader_version":"47.2.0"},
    {"name":"Старая","version":"1.16.5","fabric":true},
    {"name":"Чистая","version":"1.21.4","fabric":false,"loader":"vanilla"},
    {"name":"Ни разу не запускал","version":"1.21.4","fabric":false}
]"#;

#[test]
fn folder_names_follow_their_spelling() {
    for (name, folder) in [("Моя сборка", "Moyasborka"), ("Щит и Ёж 2", "ShchitiEzh2"), ("Объём-1_a", "Obem-1_a"), ("!!!", "default"), ("Їжак", "Yizhak")] {
        assert_eq!(latin_folder(name), folder);
    }
    let lost = latin_folder("Ωmega");
    assert!(lost.starts_with("mega-") && lost.len() == 13, "{lost}");
    assert_eq!(latin_folder("世界").len(), 8);
    assert_eq!(plain_folder("Моя сборка (2)"), "Моясборка2");
}

#[test]
fn every_build_is_found_with_its_version() {
    let yard = Yard::new("list");
    yard.put("profiles.json", LISTED);
    yard.put("minecraft/profiles/Moyasborka/saves/Дом/level.dat", "мир");
    yard.put("minecraft/profiles/Moyasborka/mods/a.jar", "");
    yard.put("minecraft/profiles/ShchitiEzh2/options.txt", "");
    yard.put("minecraft/profiles/Старая/options.txt", "");
    yard.put("minecraft/profiles/Chistaya/options.txt", "");
    yard.put("minecraft/profiles/Zabytaya/saves/Замок/level.dat", "мир");
    yard.put("minecraft/profiles/Pustaya/options.txt", "");
    let found = MillidaSource.scan(&yard.0);
    let seen: Vec<(&str, Option<&str>, u32)> = found.iter().map(|f| (f.name.as_str(), f.launch_id.as_deref(), f.worlds)).collect();
    assert_eq!(
        seen,
        [
            ("Моя сборка", Some("1.21.1-fabric"), 1),
            ("Щит и Ёж 2", Some("1.20.1-forge"), 0),
            ("Старая", Some("1.16.5-fabric"), 0),
            ("Чистая", Some("1.21.4"), 0),
            ("Zabytaya", None, 1),
        ]
    );
    assert_eq!(found[1].loader_version.as_deref(), Some("47.2.0"));
}

#[test]
fn a_moved_game_folder_is_followed() {
    let yard = Yard::new("moved");
    yard.put("data/profiles.json", LISTED);
    yard.put("data/game-root.txt", &format!("{}\n", yard.0.join("disk").display()));
    yard.put("disk/profiles/Moyasborka/saves/Дом/level.dat", "мир");
    let found = MillidaSource.scan(&yard.0.join("data"));
    assert_eq!(found.len(), 1);
    assert!(same_dir(&found[0].game_dir, &yard.0.join("disk/profiles/Moyasborka")));
}

#[test]
fn a_folder_shown_by_hand_is_recognised_and_a_stranger_is_not() {
    let yard = Yard::new("hand");
    yard.put("disk/profiles/Moyasborka/millida-settings.json", "{}");
    yard.put("disk/profiles/Moyasborka/saves/Дом/level.dat", "мир");
    for root in ["disk", "disk/profiles", "disk/profiles/Moyasborka"] {
        let found = MillidaSource.scan(&yard.0.join(root));
        assert_eq!(found.len(), 1, "{root}");
        assert_eq!(found[0].worlds, 1, "{root}");
    }
    yard.put("modrinth/profiles/Pack/mods/a.jar", "");
    for root in ["modrinth", "modrinth/profiles", "modrinth/profiles/Pack"] {
        assert!(MillidaSource.scan(&yard.0.join(root)).is_empty(), "{root}");
    }
}

#[test]
fn worlds_and_mods_come_and_launcher_files_stay() {
    let yard = Yard::new("copy");
    let dir = "profiles/Moyasborka";
    let ours = ["saves/Дом/level.dat", "saves/Дом/millida-note.txt", "mods/a.jar", "mods/b.jar.disabled", "config/a.toml", "options.txt", "servers.dat", "screenshots/1.png"];
    let theirs = ["millida-settings.json", "millida-content.json", "millida-args.txt", "millida/skin.png", "mods/millida-mod-fabric-0.3.jar", "mods/test-millida-mod-0.2-release.jar"];
    for file in ours.iter().chain(&theirs) {
        yard.put(&format!("{dir}/{file}"), "1");
    }
    let (source, target) = (yard.0.join(dir), yard.0.join("ours"));
    let token = CancelToken::default();
    plan(&source, &target, None, false, &token).unwrap().run(&token, |_, _| {}).unwrap();
    for file in ours {
        assert!(target.join(file).is_file(), "{file}");
    }
    for file in theirs {
        assert!(!target.join(file).exists(), "{file}");
        assert!(source.join(file).is_file(), "{file}");
    }
}

#[test]
#[ignore]
fn the_real_launcher_on_this_computer() {
    for root in MillidaSource.default_roots() {
        for f in MillidaSource.scan(&root) {
            println!("{} | {:?} | модов {} | миров {} | {}", f.name, f.launch_id, f.mods, f.worlds, f.path);
        }
    }
}
