use std::collections::HashMap;
use std::io::{Cursor, Write};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use serde_json::json;

use super::bundle::{Order, gather, gather_many};
use super::install::{read_pick, required_links};
use super::manifest::{InstalledEntry, load_manifest, save_manifest};
use super::plan::{Link, Miss, Pick, Shop, Skip, Skipped};
use super::target::InstanceTarget;

#[derive(Default)]
struct Shelf {
    picks: Vec<Pick>,
    broken: Vec<String>,
    jars: HashMap<String, Vec<u8>>,
    fetched: Mutex<Vec<String>>,
}

impl Shelf {
    fn with(mut self, project: &str, version: &str, fits: bool, links: &[(&str, &str)]) -> Self {
        let id = |s: &str| (!s.is_empty()).then(|| s.to_string());
        self.picks.push(Pick {
            project: project.into(),
            version: version.into(),
            number: version.into(),
            title: format!("{project} {version}"),
            file_name: format!("{version}.jar"),
            fits,
            links: links.iter().map(|(p, v)| Link { project: id(p), version: id(v) }).collect(),
            ..Pick::default()
        });
        self
    }

    fn jar(mut self, version: &str, bytes: Vec<u8>) -> Self {
        self.jars.insert(version.into(), bytes);
        self
    }

    fn broken(mut self, version: &str) -> Self {
        self.broken.push(version.into());
        self
    }
}

impl Shop for Shelf {
    const PLACE: &'static str = "Modrinth";

    async fn best(&self, project: &str) -> Result<Pick, Miss> {
        if !self.picks.iter().any(|p| p.project == project) {
            return Err(Miss::NotFound);
        }
        self.picks.iter().find(|p| p.project == project && p.fits).cloned().ok_or(Miss::NoVersion)
    }

    async fn exact(&self, version: &str) -> Result<Pick, Miss> {
        self.picks.iter().find(|p| p.version == version).cloned().ok_or(Miss::NotFound)
    }

    async fn title(&self, project: &str) -> Option<String> {
        Some(project.to_uppercase())
    }

    async fn fetch(&self, pick: &Pick, dest: &Path) -> Result<(), String> {
        self.fetched.lock().unwrap().push(pick.version.clone());
        if self.broken.contains(&pick.version) {
            return Err("Сервер ответил 500".into());
        }
        let bytes = self.jars.get(&pick.version).cloned().unwrap_or_else(|| pick.version.clone().into_bytes());
        std::fs::write(dest, bytes).map_err(|e| e.to_string())
    }
}

struct Game(PathBuf);

impl Game {
    fn new(name: &str) -> Self {
        let dir = std::env::temp_dir().join("bm-launcher-tests").join(format!("bundle-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("mods")).unwrap();
        Self(dir)
    }

    fn put(&self, project: &str, file: &str, disabled: bool) {
        let on_disk = if disabled { format!("{file}.disabled") } else { file.to_string() };
        std::fs::write(self.0.join("mods").join(on_disk), "old").unwrap();
        let mut m = load_manifest(&self.0);
        m.put(project.into(), InstalledEntry { version_id: "old".into(), file_name: file.into(), folder: "mods".into(), ..InstalledEntry::default() });
        save_manifest(&self.0, &m).unwrap();
    }

    fn files(&self) -> Vec<String> {
        let mut out: Vec<String> =
            std::fs::read_dir(self.0.join("mods")).unwrap().flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect();
        out.sort();
        out
    }

    fn leftovers(&self) -> usize {
        std::fs::read_dir(self.0.join(".blau"))
            .into_iter()
            .flatten()
            .flatten()
            .filter(|e| e.file_name().to_string_lossy().starts_with("install-"))
            .count()
    }

    async fn install(&self, shelf: &Shelf, project: &str) -> Result<(Vec<String>, Vec<Skipped>), String> {
        let target = InstanceTarget { game_version: "1.21.1".into(), loader: Some("fabric".into()) };
        let order = Order { game_dir: &self.0, target: &target, folder: "mods", project, version: None };
        let (staging, skipped) = gather(shelf, &order, &|_, _, _| {}).await?;
        Ok((staging.commit()?, skipped))
    }
}

impl Drop for Game {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[tokio::test]
async fn dependencies_are_installed_all_the_way_down() {
    let shelf = Shelf::default().with("main", "main-1", true, &[("lib", "")]).with("lib", "lib-1", true, &[("core", "")]).with("core", "core-1", true, &[]);
    let game = Game::new("deep");
    let (installed, _) = game.install(&shelf, "main").await.unwrap();
    assert_eq!(installed, vec!["main", "lib", "core"]);
    assert_eq!(game.files(), vec!["core-1.jar", "lib-1.jar", "main-1.jar"]);
    let m = load_manifest(&game.0);
    assert!(!m.projects["main"].dependency);
    assert!(m.projects["core"].dependency);
    assert_eq!(m.projects["main"].requires, Some(vec!["lib".to_string()]));
    assert_eq!(game.leftovers(), 0);
}

#[tokio::test]
async fn dependency_without_a_version_leaves_the_instance_alone() {
    let shelf = Shelf::default().with("main", "main-1", true, &[("lib", "")]).with("lib", "lib-1", false, &[]);
    let game = Game::new("no-version");
    let error = game.install(&shelf, "main").await.unwrap_err();
    assert_eq!(error, "У мода «LIB» нет версии под Minecraft 1.21.1 Fabric — нужен для «MAIN»");
    assert!(shelf.fetched.lock().unwrap().is_empty());
    assert!(game.files().is_empty());
    assert!(load_manifest(&game.0).projects.is_empty());
}

#[tokio::test]
async fn unknown_dependency_is_told_apart() {
    let shelf = Shelf::default().with("main", "main-1", true, &[("ghost", "")]);
    let error = Game::new("unknown").install(&shelf, "main").await.unwrap_err();
    assert_eq!(error, "Не нашёл мод «GHOST» на Modrinth — нужен для «MAIN»");
}

#[tokio::test]
async fn broken_download_of_a_dependency_leaves_the_instance_alone() {
    let shelf = Shelf::default().with("main", "main-2", true, &[("lib", "")]).with("lib", "lib-1", true, &[]).broken("lib-1");
    let game = Game::new("broken");
    game.put("main", "main-1.jar", false);
    assert!(game.install(&shelf, "main").await.is_err());
    assert_eq!(game.files(), vec!["main-1.jar"]);
    assert_eq!(load_manifest(&game.0).projects["main"].version_id, "old");
    assert_eq!(game.leftovers(), 0);
}

#[tokio::test]
async fn failure_on_the_last_step_puts_everything_back() {
    let shelf = Shelf::default().with("main", "main-2", true, &[("off", ""), ("lib", "")]).with("lib", "lib-1", true, &[]);
    let game = Game::new("rollback");
    game.put("main", "main-1.jar", false);
    game.put("off", "off-1.jar", true);
    std::fs::create_dir_all(game.0.join("mods").join("lib-1.jar")).unwrap();
    let before = std::fs::read(super::manifest::manifest_path(&game.0)).unwrap();
    assert!(game.install(&shelf, "main").await.is_err());
    assert_eq!(game.files(), vec!["lib-1.jar", "main-1.jar", "off-1.jar.disabled"]);
    assert_eq!(std::fs::read_to_string(game.0.join("mods").join("main-1.jar")).unwrap(), "old");
    assert_eq!(std::fs::read(super::manifest::manifest_path(&game.0)).unwrap(), before);
    assert_eq!(game.leftovers(), 0);
}

#[tokio::test]
async fn update_replaces_the_old_file_and_wakes_a_needed_mod() {
    let shelf = Shelf::default().with("main", "main-2", true, &[("off", "")]);
    let game = Game::new("update");
    game.put("main", "main-1.jar", false);
    game.put("off", "off-1.jar", true);
    let (_, skipped) = game.install(&shelf, "main").await.unwrap();
    assert_eq!(game.files(), vec!["main-2.jar", "off-1.jar"]);
    assert_eq!(skipped[0].why, Skip::AlreadyInstalled);
    assert_eq!(game.leftovers(), 0);
}

#[tokio::test]
async fn link_with_only_a_version_is_followed() {
    let shelf = Shelf::default().with("main", "main-1", true, &[("", "lib-1")]).with("lib", "lib-2", true, &[]).with("lib", "lib-1", true, &[]);
    let game = Game::new("version-only");
    game.install(&shelf, "main").await.unwrap();
    assert_eq!(game.files(), vec!["lib-1.jar", "main-1.jar"]);
    assert_eq!(load_manifest(&game.0).projects["main"].requires, Some(vec!["lib".to_string()]));
}

#[tokio::test]
async fn pinned_version_for_another_game_gives_way_to_a_fitting_one() {
    let shelf = Shelf::default().with("main", "main-1", true, &[("lib", "lib-1")]).with("lib", "lib-1", false, &[]).with("lib", "lib-2", true, &[]);
    let game = Game::new("pinned");
    game.install(&shelf, "main").await.unwrap();
    assert_eq!(game.files(), vec!["lib-2.jar", "main-1.jar"]);
}

#[tokio::test]
async fn circle_of_dependencies_ends() {
    let shelf = Shelf::default().with("a", "a-1", true, &[("b", "")]).with("b", "b-1", true, &[("a", ""), ("b", "")]);
    let game = Game::new("circle");
    let (installed, skipped) = game.install(&shelf, "a").await.unwrap();
    assert_eq!(installed, vec!["a", "b"]);
    assert!(skipped.is_empty());
    assert_eq!(*shelf.fetched.lock().unwrap(), vec!["a-1", "b-1"]);
}

#[tokio::test]
async fn two_wanted_versions_are_reported() {
    let shelf = Shelf::default()
        .with("main", "main-1", true, &[("lib", "lib-1"), ("other", "")])
        .with("other", "other-1", true, &[("lib", "lib-2")])
        .with("lib", "lib-1", true, &[])
        .with("lib", "lib-2", true, &[]);
    let game = Game::new("conflict");
    let (_, skipped) = game.install(&shelf, "main").await.unwrap();
    assert_eq!(skipped[0].why, Skip::Conflict { kept: "lib-1".into() });
    assert_eq!(skipped[0].by, "OTHER");
    assert_eq!(game.files(), vec!["lib-1.jar", "main-1.jar", "other-1.jar"]);
}

#[tokio::test]
async fn twin_of_a_dependency_is_not_added_twice() {
    let jar = |version: &str| {
        let mut w = zip::ZipWriter::new(Cursor::new(Vec::new()));
        w.start_file("fabric.mod.json", zip::write::SimpleFileOptions::default()).unwrap();
        w.write_all(json!({ "id": "lib", "version": version }).to_string().as_bytes()).unwrap();
        w.finish().unwrap().into_inner()
    };
    let shelf = Shelf::default().with("main", "main-1", true, &[("lib", "")]).with("lib", "lib-2", true, &[("deep", "")]).with("deep", "deep-1", true, &[]).jar("lib-2", jar("2"));
    let game = Game::new("twin");
    std::fs::write(game.0.join("mods").join("lib-by-hand.jar"), jar("1")).unwrap();
    let (installed, _) = game.install(&shelf, "main").await.unwrap();
    assert_eq!(installed, vec!["main"]);
    assert_eq!(game.files(), vec!["lib-by-hand.jar", "main-1.jar"]);
    assert_eq!(load_manifest(&game.0).aliases["lib"], "lib-by-hand.jar");
}

#[test]
fn modrinth_answer_is_read_with_pins_and_fit() {
    let version = json!({
        "id": "v1", "project_id": "p1", "name": "Main", "version_number": "1.0",
        "game_versions": ["1.21.1"], "loaders": ["fabric"],
        "files": [{ "filename": "main.jar", "primary": true }],
        "dependencies": [
            { "project_id": "lib", "version_id": "lib-1", "dependency_type": "required" },
            { "project_id": null, "version_id": "loose", "dependency_type": "required" },
            { "project_id": "extra", "version_id": null, "dependency_type": "optional" }
        ]
    });
    let links = required_links(&version);
    assert_eq!(links.len(), 2);
    assert_eq!(links[1], Link { project: None, version: Some("loose".into()) });
    let on = |game: &str, loader: &str| InstanceTarget { game_version: game.into(), loader: Some(loader.into()) };
    assert!(read_pick(version.clone(), &on("1.21.1", "quilt"), "mod").unwrap().fits);
    assert!(!read_pick(version.clone(), &on("1.20.1", "fabric"), "mod").unwrap().fits);
    assert!(!read_pick(version, &on("1.21.1", "neoforge"), "mod").unwrap().fits);
}

#[tokio::test]
async fn set_brings_a_shared_helper_once_and_skips_the_unfit() {
    let game = Game::new("set");
    let shelf = Shelf::default()
        .with("a", "a1", true, &[("api", "")])
        .with("b", "b1", true, &[("api", "")])
        .with("c", "c1", true, &[("lost", "")])
        .with("api", "api1", true, &[]);
    let target = InstanceTarget { game_version: "1.21.1".into(), loader: Some("fabric".into()) };
    let wanted: Vec<String> = ["a", "b", "c"].iter().map(|s| s.to_string()).collect();
    let (staging, refused) = gather_many(&shelf, &game.0, &target, &wanted, &|_, _, _| {}).await.unwrap();
    assert_eq!(refused.iter().map(|r| r.project.as_str()).collect::<Vec<_>>(), ["c"]);
    staging.commit().unwrap();
    assert_eq!(game.files(), ["a1.jar", "api1.jar", "b1.jar"]);
    let manifest = load_manifest(&game.0);
    assert!(manifest.projects["api"].dependency && !manifest.projects["b"].dependency);
}

#[tokio::test]
async fn broken_download_leaves_the_set_out() {
    let game = Game::new("set-broken");
    let shelf = Shelf::default().with("a", "a1", true, &[]).with("b", "b1", true, &[]).broken("b1");
    let target = InstanceTarget { game_version: "1.21.1".into(), loader: Some("fabric".into()) };
    assert!(gather_many(&shelf, &game.0, &target, &["a".into(), "b".into()], &|_, _, _| {}).await.is_err());
    assert!(game.files().is_empty());
    assert_eq!(game.leftovers(), 0);
}
