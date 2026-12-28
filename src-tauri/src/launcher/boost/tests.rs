use std::io::Write;
use std::path::PathBuf;

use super::*;
use crate::launcher::content::InstalledEntry;

struct Game(PathBuf);

impl Game {
    fn new(name: &str) -> Self {
        let dir = std::env::temp_dir().join("bm-launcher-tests").join(format!("boost-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join(MODS)).unwrap();
        Self(dir)
    }

    fn jar(&self, on_disk: &str, id: &str) -> &Self {
        let mut zip = zip::ZipWriter::new(std::fs::File::create(self.0.join(MODS).join(on_disk)).unwrap());
        zip.start_file("fabric.mod.json", zip::write::SimpleFileOptions::default()).unwrap();
        zip.write_all(format!("{{\"id\":\"{id}\",\"name\":\"{id}\",\"version\":\"1\"}}").as_bytes()).unwrap();
        zip.finish().unwrap();
        self
    }

    fn note(&self, project: &str, file: &str, boosted: bool, dependency: bool, requires: &[&str]) -> &Self {
        let mut m = content::load_manifest(&self.0);
        m.put(
            project.into(),
            InstalledEntry {
                version_id: "v".into(),
                file_name: file.into(),
                folder: MODS.into(),
                dependency,
                requires: Some(requires.iter().map(|r| r.to_string()).collect()),
                ..InstalledEntry::default()
            },
        );
        if boosted {
            m.boosted.insert(project.into());
        }
        content::save_manifest(&self.0, &m).unwrap();
        self
    }

    fn boosted(&self) -> &Self {
        self.jar("sodium.jar", "sodium").note("AANobbMI", "sodium.jar", true, false, &["api"]);
        self.jar("api.jar", "fabric-api").note("api", "api.jar", true, true, &[])
    }

    fn state(&self, slot: &str) -> Option<State> {
        let slot = SLOTS.iter().find(|s| s.id == slot).unwrap();
        Shelf::read(&self.0).taken(slot).map(|i| i.state)
    }

    fn leaving(&self) -> Vec<String> {
        Shelf::read(&self.0).leaving()
    }
}

impl Drop for Game {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[test]
fn mods_of_the_player_are_never_ours() {
    let game = Game::new("player");
    game.jar("sodium.jar", "sodium").note("AANobbMI", "sodium.jar", false, false, &[]).jar("fps.jar.disabled", "dynamic_fps");
    assert_eq!(game.state("render"), Some(State::Yours));
    assert_eq!(game.state("background"), Some(State::Yours));
    assert_eq!(game.state("memory"), None);
    assert!(game.leaving().is_empty());
}

#[test]
fn our_mod_shows_whether_it_is_on() {
    let game = Game::new("switch");
    game.boosted();
    assert_eq!(game.state("render"), Some(State::On));
    std::fs::rename(game.0.join("mods/sodium.jar"), game.0.join("mods/sodium.jar.disabled")).unwrap();
    assert_eq!(game.state("render"), Some(State::Off));
}

#[test]
fn whole_set_leaves_with_its_helpers() {
    let game = Game::new("all");
    game.boosted();
    assert_eq!(game.leaving(), ["api.jar", "sodium.jar"]);
}

#[test]
fn helper_stays_for_a_mod_of_the_player() {
    let game = Game::new("helper");
    game.boosted().jar("map.jar", "map").note("map", "map.jar", false, false, &["api"]);
    assert_eq!(game.leaving(), ["sodium.jar"]);
}

#[test]
fn helper_stays_next_to_an_unknown_mod() {
    let game = Game::new("unknown");
    game.boosted().jar("mystery.jar", "mystery");
    assert_eq!(game.leaving(), ["sodium.jar"]);
}

#[test]
fn mod_needed_by_the_player_stays() {
    let game = Game::new("needed");
    game.boosted().jar("iris.jar", "iris").note("iris", "iris.jar", false, false, &["AANobbMI"]);
    assert!(game.leaving().is_empty());
    let slot = SLOTS.iter().find(|s| s.id == "render").unwrap();
    assert_eq!(Shelf::read(&game.0).taken(slot).unwrap().needed_by, ["iris"]);
}

#[test]
fn optifine_takes_the_renderer_and_closes_what_it_breaks() {
    let game = Game::new("optifine");
    std::fs::write(game.0.join("mods/OptiFine_HD.jar"), "x").unwrap();
    let shelf = Shelf::read(&game.0);
    assert_eq!(game.state("render"), Some(State::Yours));
    assert!(shelf.clashes(SLOTS.iter().find(|s| s.id == "screen").unwrap()));
    assert!(!shelf.clashes(SLOTS.iter().find(|s| s.id == "memory").unwrap()));
}

#[test]
fn mod_put_again_by_the_player_becomes_his() {
    let game = Game::new("again");
    game.boosted().note("AANobbMI", "sodium.jar", false, false, &["api"]);
    assert_eq!(game.state("render"), Some(State::Yours));
}
