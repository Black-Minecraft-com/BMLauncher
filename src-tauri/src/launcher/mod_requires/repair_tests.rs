use std::collections::HashSet;
use std::io::{Cursor, Write};
use std::path::PathBuf;

use crate::launcher::content::{self, InstalledEntry, InstanceTarget, Staged, Staging};

use super::agreement::Agreements;
use super::cache::{Shelf, scan};
use super::complete::Completion;
use super::failure::{Refusal, explain};
use super::fixing::attach_files;
use super::jar::{info_of_bytes, jar_info};
use super::needs::{check, from_log};
use super::prelaunch::{Gate, Pass};
use super::repair::{Consent, Repair, Report};
use super::resolve::{Verdict, judge};
use super::fake_net::{FakeNet, release};
use super::source::{ModSource, Modrinth};
use super::stores::Stores;

fn jar(files: &[(&str, &str)]) -> Vec<u8> {
    let mut buf = Cursor::new(Vec::new());
    let mut w = zip::ZipWriter::new(&mut buf);
    for (name, body) in files {
        w.start_file(*name, zip::write::SimpleFileOptions::default()).unwrap();
        w.write_all(body.as_bytes()).unwrap();
    }
    w.finish().unwrap();
    buf.into_inner()
}

fn neo_mod(id: &str, version: &str, needs: &[(&str, &str)]) -> Vec<u8> {
    let mut toml = format!("[[mods]]\nmodId = \"{id}\"\nversion = \"{version}\"\ndisplayName = \"Name of {id}\"\n");
    for (dep, range) in needs {
        toml.push_str(&format!("[[dependencies.{id}]]\nmodId = \"{dep}\"\ntype = \"required\"\nversionRange = \"{range}\"\nside = \"BOTH\"\n"));
    }
    jar(&[("META-INF/neoforge.mods.toml", &toml)])
}

fn mts_jar(version: &str) -> Vec<u8> {
    jar(&[
        ("META-INF/neoforge.mods.toml", "[[mods]]\nmodId = \"mts\"\nversion = \"${file.jarVersion}\"\n"),
        ("META-INF/MANIFEST.MF", &format!("Manifest-Version: 1.0\r\nImplementation-Version: {version}\r\n")),
    ])
}

struct Game(PathBuf);

impl Game {
    fn new(name: &str) -> Self {
        let dir = std::env::temp_dir().join("bm-launcher-tests").join(format!("needs-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("mods")).unwrap();
        Self(dir)
    }

    fn put(&self, file: &str, bytes: &[u8]) {
        std::fs::write(self.0.join("mods").join(file), bytes).unwrap();
    }

    fn track(&self, project: &str, version: &str, file: &str) {
        let mut m = content::load_manifest(&self.0);
        m.put(
            project.into(),
            InstalledEntry { version_id: version.into(), file_name: file.into(), folder: "mods".into(), ..InstalledEntry::default() },
        );
        content::save_manifest(&self.0, &m).unwrap();
    }

    fn files(&self) -> Vec<String> {
        let mut out: Vec<String> =
            std::fs::read_dir(self.0.join("mods")).unwrap().flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect();
        out.sort();
        out
    }
}

impl Drop for Game {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn target() -> InstanceTarget {
    InstanceTarget { game_version: "1.21.1".into(), loader: Some("neoforge".into()) }
}

async fn settle(net: &FakeNet, game: &Game, consent: Consent, locked: bool) -> Report {
    let target = target();
    let repair = Repair { net, game_dir: &game.0, target: &target, consent, locked };
    let report = repair.settle(None, true, &|_: &str| {}).await;
    report
}

fn pack_net() -> FakeNet {
    FakeNet::default()
        .fits(release("C7TiPPJz", "pack-neo", "30", &[]), Vec::new())
        .elsewhere(release("C7TiPPJz", "pack-forge", "30", &["BCzBuhJ5"]), Vec::new())
}

fn pack_game(name: &str) -> Game {
    let game = Game::new(name);
    game.put("pack.jar", &neo_mod("mtsofficialpack", "30", &[("mts", "[22.6.0,)")]));
    game.track("C7TiPPJz", "pack-neo", "pack.jar");
    game
}

#[tokio::test]
async fn mts_is_found_by_the_links_of_another_pack_version() {
    let net = pack_net()
        .slug("mts", "A1bz1wlo")
        .elsewhere(release("A1bz1wlo", "tickets", "1.0.0-r8", &[]), neo_mod("mtrticket", "1.0.0", &[]))
        .fits(release("BCzBuhJ5", "iv-25", "25.0.0", &[]), mts_jar("25.0.0"));
    let game = pack_game("mts");
    let report = settle(&net, &game, Consent::AddOnly, false).await;
    assert!(report.failed.is_empty(), "{:?}", report.failed);
    assert_eq!(game.files(), vec!["BCzBuhJ5-25.0.0.jar", "pack.jar"]);
    assert_eq!(net.downloaded(), vec!["iv-25"]);
    let manifest = content::load_manifest(&game.0);
    assert!(manifest.projects["BCzBuhJ5"].dependency);
    assert!(!manifest.projects.contains_key("A1bz1wlo"));
}

#[tokio::test]
async fn foreign_project_with_the_same_address_is_never_installed() {
    let net = FakeNet::default()
        .slug("mts", "A1bz1wlo")
        .fits(release("C7TiPPJz", "pack-neo", "30", &[]), Vec::new())
        .fits(release("A1bz1wlo", "tickets", "99.0.0", &[]), neo_mod("mtrticket", "99.0.0", &[]));
    let game = pack_game("foreign");
    let report = settle(&net, &game, Consent::AddOnly, false).await;
    assert_eq!(report.failed[0].1, Refusal::NotFound);
    assert_eq!(game.files(), vec!["pack.jar"]);
}

#[tokio::test]
async fn foreign_project_without_a_fitting_version_is_not_called_the_needed_mod() {
    let net = FakeNet::default()
        .slug("mts", "A1bz1wlo")
        .fits(release("C7TiPPJz", "pack-neo", "30", &[]), Vec::new())
        .elsewhere(release("A1bz1wlo", "tickets", "1.0.0-r8", &[]), neo_mod("mtrticket", "1.0.0", &[]));
    let game = pack_game("foreign-old");
    let report = settle(&net, &game, Consent::AddOnly, false).await;
    assert_eq!(report.failed[0].1, Refusal::NotFound);
}

#[tokio::test]
async fn right_mod_without_a_version_for_this_game_is_told_apart() {
    let net = pack_net().elsewhere(release("BCzBuhJ5", "iv-forge", "25.0.0", &[]), mts_jar("25.0.0"));
    let game = pack_game("no-version");
    let report = settle(&net, &game, Consent::AddOnly, false).await;
    let (need, refusal) = &report.failed[0];
    assert_eq!(*refusal, Refusal::NoVersion);
    assert_eq!(
        explain(need, &target(), refusal),
        "У мода «mts» нет версии 22.6.0 или новее под Minecraft 1.21.1 NeoForge — нужен для «Name of mtsofficialpack»"
    );
    assert_eq!(
        explain(need, &target(), &Refusal::NotFound),
        "Не нашёл мод «mts» на Modrinth — нужен для «Name of mtsofficialpack»"
    );
}

#[tokio::test]
async fn version_inside_the_jar_decides_not_the_number_on_the_site() {
    let net = pack_net()
        .fits(release("BCzBuhJ5", "iv-lies", "30.0.0", &[]), mts_jar("22.5.0"))
        .fits(release("BCzBuhJ5", "iv-true", "23.0.0", &[]), mts_jar("23.0.0"));
    let game = pack_game("range");
    let report = settle(&net, &game, Consent::AddOnly, false).await;
    assert!(report.failed.is_empty());
    assert_eq!(game.files(), vec!["BCzBuhJ5-23.0.0.jar", "pack.jar"]);
    assert_eq!(net.downloaded(), vec!["iv-lies", "iv-true"]);
}

#[test]
fn number_from_the_site_is_used_only_when_the_jar_is_silent() {
    let need = from_log("mts", None, Some("[22.6.0,)".into()), None, None, false);
    let silent = info_of_bytes(&jar(&[("META-INF/neoforge.mods.toml", "[[mods]]\nmodId=\"mts\"\nversion=\"${file.jarVersion}\"\n")]));
    assert_eq!(silent.own[0].version, None);
    assert_eq!(judge(&silent, &need, "1.21.1-25.0.0", "1.21.1"), Verdict::Good);
    assert_eq!(judge(&silent, &need, "1.21.1-22.5.0", "1.21.1"), Verdict::OtherVersion);
    let speaking = info_of_bytes(&mts_jar("22.5.0"));
    assert_eq!(speaking.own[0].version.as_deref(), Some("22.5.0"));
    assert_eq!(judge(&speaking, &need, "25.0.0", "1.21.1"), Verdict::OtherVersion);
}

#[test]
fn provided_and_nested_ids_count() {
    let need = from_log("wanted", None, None, None, None, false);
    let provides = info_of_bytes(&jar(&[("fabric.mod.json", r#"{"id":"other","version":"1.0","provides":["wanted"]}"#)]));
    assert_eq!(judge(&provides, &need, "1.0", "1.21.1"), Verdict::Good);
    let stranger = info_of_bytes(&jar(&[("fabric.mod.json", r#"{"id":"other","version":"1.0"}"#)]));
    assert_eq!(judge(&stranger, &need, "1.0", "1.21.1"), Verdict::OtherMod);
    let inner = neo_mod("wanted", "1.0", &[]);
    let mut buf = Cursor::new(Vec::new());
    let mut w = zip::ZipWriter::new(&mut buf);
    w.start_file("META-INF/jarjar/wanted.jar", zip::write::SimpleFileOptions::default()).unwrap();
    w.write_all(&inner).unwrap();
    w.finish().unwrap();
    assert_eq!(judge(&info_of_bytes(&buf.into_inner()), &need, "1.0", "1.21.1"), Verdict::Good);
}

fn outdated_game(name: &str) -> (FakeNet, Game) {
    let game = Game::new(name);
    game.put("user.jar", &neo_mod("user", "1", &[("lib", "[2,)")]));
    game.put("lib-old.jar", &neo_mod("lib", "1.0", &[]));
    game.track("LIBLIB", "lib-1", "lib-old.jar");
    (FakeNet::default().fits(release("LIBLIB", "lib-2", "2.0", &[]), neo_mod("lib", "2.0", &[])), game)
}

#[tokio::test]
async fn installed_mod_is_not_replaced_without_asking() {
    let (net, game) = outdated_game("no-replace");
    let report = settle(&net, &game, Consent::AddOnly, false).await;
    assert_eq!(report.failed[0].1, Refusal::Outdated);
    assert_eq!(game.files(), vec!["lib-old.jar", "user.jar"]);
    assert!(net.downloaded().is_empty());
}

#[tokio::test]
async fn button_replaces_the_installed_mod() {
    let (net, game) = outdated_game("replace");
    let report = settle(&net, &game, Consent::MayReplace, false).await;
    assert!(report.failed.is_empty());
    assert_eq!(game.files(), vec!["LIBLIB-2.0.jar", "user.jar"]);
}

#[tokio::test]
async fn found_mod_that_would_push_out_another_file_waits_for_the_button() {
    let game = Game::new("push-out");
    game.put("user.jar", &neo_mod("user", "1", &[("inner", "[1,)")]));
    game.put("big-old.jar", &neo_mod("big", "1.0", &[]));
    let toml = "[[mods]]\nmodId=\"big\"\nversion=\"2.0\"\n[[mods]]\nmodId=\"inner\"\nversion=\"2.0\"\n";
    let net = FakeNet::default()
        .slug("inner", "BIGBIG")
        .fits(release("BIGBIG", "big-2", "2.0", &[]), jar(&[("META-INF/neoforge.mods.toml", toml)]));
    let report = settle(&net, &game, Consent::AddOnly, false).await;
    assert_eq!(report.failed[0].1, Refusal::Replace("big-old.jar".into()));
    assert_eq!(game.files(), vec!["big-old.jar", "user.jar"]);
}

#[tokio::test]
async fn locked_instance_is_never_touched() {
    for consent in [Consent::AddOnly, Consent::MayReplace] {
        let net = pack_net().fits(release("BCzBuhJ5", "iv-25", "25.0.0", &[]), mts_jar("25.0.0"));
        let game = pack_game(&format!("locked-{consent:?}"));
        let report = settle(&net, &game, consent, true).await;
        assert_eq!(report.failed[0].1, Refusal::Locked);
        assert_eq!(game.files(), vec!["pack.jar"]);
        assert!(net.downloaded().is_empty());
    }
}

#[tokio::test]
async fn switched_off_mod_stays_off() {
    let net = pack_net().fits(release("BCzBuhJ5", "iv-25", "25.0.0", &[]), mts_jar("25.0.0"));
    let game = pack_game("disabled");
    game.put("iv.jar.disabled", &mts_jar("25.0.0"));
    let report = settle(&net, &game, Consent::AddOnly, false).await;
    assert_eq!(report.failed[0].1, Refusal::Disabled);
    assert_eq!(game.files(), vec!["iv.jar.disabled", "pack.jar"]);
}

#[tokio::test]
async fn no_internet_is_said_plainly() {
    let mut net = pack_net();
    net.offline = true;
    let game = pack_game("offline");
    let report = settle(&net, &game, Consent::AddOnly, false).await;
    let (need, refusal) = &report.failed[0];
    assert!(matches!(refusal, Refusal::Offline(_)));
    assert_eq!(
        explain(need, &target(), refusal),
        "Не скачался мод «mts», проверь интернет — нужен для «Name of mtsofficialpack»"
    );
}

#[tokio::test]
async fn needs_of_the_added_mod_are_added_too() {
    let net = FakeNet::default()
        .slug("first", "FIRST1")
        .slug("second", "SECOND")
        .fits(release("FIRST1", "f", "1.0", &[]), neo_mod("first", "1.0", &[("second", "[1,)")]))
        .fits(release("SECOND", "s", "1.0", &[]), neo_mod("second", "1.0", &[]));
    let game = Game::new("chain");
    game.put("user.jar", &neo_mod("user", "1", &[("first", "[1,)")]));
    let report = settle(&net, &game, Consent::AddOnly, false).await;
    assert!(report.failed.is_empty());
    assert_eq!(game.files(), vec!["FIRST1-1.0.jar", "SECOND-1.0.jar", "user.jar"]);
}

#[test]
fn needs_of_another_loader_are_ignored() {
    let game = Game::new("two-loaders");
    let toml = "[[mods]]\nmodId=\"both\"\nversion=\"1\"\n";
    let fabric = r#"{"id":"both","version":"1","depends":{"fabric-api":"*"}}"#;
    game.put("both.jar", &jar(&[("META-INF/neoforge.mods.toml", toml), ("fabric.mod.json", fabric)]));
    let jars = super::scan(&game.0);
    assert!(super::check(&jars, Some("neoforge")).is_empty());
    assert_eq!(super::check(&jars, Some("fabric")).len(), 1);
}

#[test]
fn unchanged_jars_are_read_once() {
    let game = Game::new("cache");
    game.put("a.jar", &neo_mod("a", "1", &[]));
    game.put("b.jar", &neo_mod("b", "1", &[]));
    let mods = game.0.join("mods");
    let mut shelf = Shelf::default();
    let mut read = HashSet::new();
    let (first, changed) = shelf.scan(&mods, ".jar", |p| {
        read.insert(p.to_path_buf());
        jar_info(p)
    });
    assert_eq!((first.len(), read.len(), changed), (2, 2, true));
    let (again, changed) = shelf.scan(&mods, ".jar", |_| panic!("файл не менялся"));
    assert_eq!((again.len(), changed), (2, false));
    game.put("b.jar", &neo_mod("b", "1.0.1-longer", &[]));
    let mut reread = 0;
    shelf.scan(&mods, ".jar", |p| {
        reread += 1;
        jar_info(p)
    });
    assert_eq!(reread, 1);
}

#[test]
fn crash_log_need_is_tied_to_the_file_that_asked() {
    let game = pack_game("attach");
    let mut needs = vec![from_log("mts", None, Some("[22.6.0,)".into()), None, Some("mtsofficialpack".into()), false)];
    attach_files(&mut needs, &super::scan(&game.0));
    assert_eq!(needs[0].by_files, vec!["pack.jar"]);
}

const START: u64 = 1_800_000_000;
const DAY: u64 = 24 * 60 * 60;

fn answers(game: &Game) -> Agreements {
    Agreements::at(game.0.join("answers.json"))
}

async fn press_as(net: &FakeNet, game: &Game, agreements: &Agreements, row_id: &str, now: u64) -> Result<Pass, String> {
    let target = target();
    let repair = Repair { net, game_dir: &game.0, target: &target, consent: Consent::AddOnly, locked: false };
    Gate { repair, agreements, row_id, version_id: "1.21.1-neoforge", now }.pass(&|_: &str| {}).await
}

async fn press(net: &FakeNet, game: &Game, now: u64) -> Result<Pass, String> {
    press_as(net, game, &answers(game), "row", now).await
}

async fn look_again(net: &FakeNet, game: &Game, now: u64) {
    let target = target();
    let repair = Repair { net, game_dir: &game.0, target: &target, consent: Consent::AddOnly, locked: false };
    Gate { repair, agreements: &answers(game), row_id: "row", version_id: "1.21.1-neoforge", now }.look_again().await;
}

const AS_IS: Pass = Pass::AsIs { look_again: false };

#[tokio::test]
async fn second_press_is_remembered_even_after_a_restart() {
    let game = pack_game("agree");
    let error = press(&pack_net(), &game, START).await.unwrap_err();
    assert!(error.ends_with("Нажми «Играть» ещё раз, и я запущу как есть."));
    let mut unplugged = pack_net();
    unplugged.offline = true;
    for later in 1..5 {
        assert_eq!(press(&unplugged, &game, START + later).await, Ok(AS_IS));
    }
}

#[tokio::test]
async fn changed_files_or_needs_ask_again() {
    let net = pack_net();
    let game = pack_game("agree-changed");
    assert!(press(&net, &game, START).await.is_err());
    assert_eq!(press(&net, &game, START).await, Ok(AS_IS));
    game.put("other.jar", &neo_mod("other", "1", &[]));
    assert!(press(&net, &game, START).await.is_err());
    assert_eq!(press(&net, &game, START).await, Ok(AS_IS));
    game.put("more.jar", &neo_mod("more", "1", &[("ghost", "[1,)")]));
    assert!(press(&net, &game, START).await.unwrap_err().contains("ghost"));
    assert_eq!(press(&net, &game, START).await, Ok(AS_IS));
    assert_eq!(press(&net, &game, START).await, Ok(AS_IS));
}

#[tokio::test]
async fn instances_keep_their_own_answers() {
    let net = pack_net();
    let (one, two) = (pack_game("agree-one"), pack_game("agree-two"));
    let shared = answers(&one);
    assert!(press_as(&net, &one, &shared, "one", START).await.is_err());
    assert!(press_as(&net, &two, &shared, "two", START).await.is_err());
    for _ in 0..2 {
        assert_eq!(press_as(&net, &one, &shared, "one", START).await, Ok(AS_IS));
        assert_eq!(press_as(&net, &two, &shared, "two", START).await, Ok(AS_IS));
    }
}

#[tokio::test]
async fn returned_internet_brings_the_mod_without_extra_presses() {
    let ready = || pack_net().fits(release("BCzBuhJ5", "iv-25", "25.0.0", &[]), mts_jar("25.0.0"));
    let mut unplugged = ready();
    unplugged.offline = true;
    let game = pack_game("agree-offline");
    assert!(press(&unplugged, &game, START).await.is_err());
    assert_eq!(press(&unplugged, &game, START).await, Ok(AS_IS));
    assert_eq!(press(&unplugged, &game, START + 60).await, Ok(AS_IS));
    let later = START + 11 * 60;
    assert_eq!(press(&unplugged, &game, later).await, Ok(Pass::AsIs { look_again: true }));
    look_again(&unplugged, &game, later).await;
    assert_eq!(press(&unplugged, &game, later + 1).await, Ok(AS_IS));
    look_again(&ready(), &game, later + 700).await;
    assert_eq!(game.files(), vec!["pack.jar"]);
    assert_eq!(press(&ready(), &game, later + 701).await, Ok(Pass::Ready));
    assert_eq!(game.files(), vec!["BCzBuhJ5-25.0.0.jar", "pack.jar"]);
}

#[tokio::test]
async fn internet_back_before_the_second_press_installs_at_once() {
    let mut unplugged = pack_net();
    unplugged.offline = true;
    let game = pack_game("agree-plugged");
    assert!(press(&unplugged, &game, START).await.is_err());
    let net = pack_net().fits(release("BCzBuhJ5", "iv-25", "25.0.0", &[]), mts_jar("25.0.0"));
    assert_eq!(press(&net, &game, START + 5).await, Ok(Pass::Ready));
}

#[tokio::test]
async fn missing_mod_is_looked_for_once_a_day_and_failure_does_not_ask_again() {
    let net = pack_net();
    let game = pack_game("agree-daily");
    assert!(press(&net, &game, START).await.is_err());
    assert_eq!(press(&net, &game, START + 60).await, Ok(AS_IS));
    assert_eq!(press(&net, &game, START + DAY).await, Ok(Pass::AsIs { look_again: true }));
    assert_eq!(press(&net, &game, START + DAY + 60).await, Ok(AS_IS));
    let ready = pack_net().fits(release("BCzBuhJ5", "iv-25", "25.0.0", &[]), mts_jar("25.0.0"));
    look_again(&ready, &game, START + DAY + 60).await;
    let mut unplugged = pack_net();
    unplugged.offline = true;
    assert_eq!(press(&unplugged, &game, START + DAY + 90).await, Ok(AS_IS));
}

fn staged(project: &str, version: &str, file: &str, dependency: bool, bytes: &[u8], staging: &mut Staging) {
    let path = staging.slot(file).unwrap();
    std::fs::write(&path, bytes).unwrap();
    let entry = InstalledEntry { version_id: version.into(), file_name: file.into(), folder: "mods".into(), dependency, ..InstalledEntry::default() };
    staging.items.push(Staged { key: project.into(), path, entry, replaces: Vec::new() });
}

#[tokio::test]
async fn installing_the_pack_brings_mts_along_before_anything_is_placed() {
    let net = pack_net().slug("mts", "A1bz1wlo").fits(release("BCzBuhJ5", "iv-25", "25.0.0", &[]), mts_jar("25.0.0"));
    let game = Game::new("complete");
    let mut staging = Staging::open(&game.0).unwrap();
    staged("C7TiPPJz", "pack-neo", "pack.jar", false, &neo_mod("mtsofficialpack", "30", &[("mts", "[22.6.0,)")]), &mut staging);
    let target = target();
    let failed = Completion { net: &net, game_dir: &game.0, target: &target }.run(&mut staging, &|_: &str| {}).await.unwrap();
    assert!(failed.is_empty(), "{failed:?}");
    assert!(game.files().is_empty());
    staging.commit().unwrap();
    assert_eq!(game.files(), vec!["BCzBuhJ5-25.0.0.jar", "pack.jar"]);
}

#[tokio::test]
async fn lost_internet_while_completing_changes_nothing() {
    let mut net = pack_net();
    net.offline = true;
    let game = Game::new("complete-offline");
    let mut staging = Staging::open(&game.0).unwrap();
    staged("C7TiPPJz", "pack-neo", "pack.jar", false, &neo_mod("mtsofficialpack", "30", &[("mts", "[22.6.0,)")]), &mut staging);
    let target = target();
    let error = Completion { net: &net, game_dir: &game.0, target: &target }.run(&mut staging, &|_: &str| {}).await.unwrap_err();
    assert!(error.starts_with("Не скачался мод «mts»"));
    drop(staging);
    assert!(game.files().is_empty());
}

#[tokio::test]
async fn completing_never_replaces_an_installed_mod() {
    let (net, game) = outdated_game("complete-outdated");
    let mut staging = Staging::open(&game.0).unwrap();
    staged("NEWNEW", "new-1", "new.jar", false, &neo_mod("new", "1", &[("lib", "[2,)")]), &mut staging);
    let target = target();
    let failed = Completion { net: &net, game_dir: &game.0, target: &target }.run(&mut staging, &|_: &str| {}).await.unwrap();
    assert_eq!(failed[0].1, Refusal::Outdated);
    staging.commit().unwrap();
    assert_eq!(game.files(), vec!["lib-old.jar", "new.jar", "user.jar"]);
}

#[tokio::test]
async fn planned_dependency_of_a_wrong_version_is_swapped_before_placing() {
    let net = FakeNet::default().fits(release("LIBLIB", "lib-2", "2.0", &[]), neo_mod("lib", "2.0", &[]));
    let game = Game::new("complete-swap");
    let mut staging = Staging::open(&game.0).unwrap();
    staged("NEWNEW", "new-1", "new.jar", false, &neo_mod("new", "1", &[("lib", "[2,)")]), &mut staging);
    staged("LIBLIB", "lib-1", "lib-1.jar", true, &neo_mod("lib", "1.0", &[]), &mut staging);
    let target = target();
    let failed = Completion { net: &net, game_dir: &game.0, target: &target }.run(&mut staging, &|_: &str| {}).await.unwrap();
    assert!(failed.is_empty(), "{failed:?}");
    staging.commit().unwrap();
    assert_eq!(game.files(), vec!["LIBLIB-2.0.jar", "new.jar"]);
}

#[tokio::test]
#[ignore]
async fn live_modrinth_brings_immersive_vehicles_for_the_pack() {
    let net = Modrinth::new().unwrap();
    let game = Game::new("live-mts");
    let target = target();
    let pack = net.releases("C7TiPPJz", Some(&target)).await.unwrap().into_iter().next().unwrap();
    let bytes = net.download(&pack).await.unwrap();
    let mut staging = Staging::open(&game.0).unwrap();
    staged(&pack.project, &pack.id, &pack.file_name, false, &bytes, &mut staging);
    let failed = Completion { net: &net, game_dir: &game.0, target: &target }.run(&mut staging, &|_: &str| {}).await.unwrap();
    assert!(failed.is_empty(), "{failed:?}");
    staging.commit().unwrap();
    let manifest = content::load_manifest(&game.0);
    let added = manifest.projects.get("BCzBuhJ5").expect("нет Immersive Vehicles");
    assert!(added.dependency);
    assert!(!manifest.projects.contains_key("A1bz1wlo"));
    assert!(check(&scan(&game.0), target.loader.as_deref()).is_empty(), "{:?}", game.files());
    std::fs::remove_file(game.0.join("mods").join(&added.file_name)).unwrap();
    let repair = Repair { net: &net, game_dir: &game.0, target: &target, consent: Consent::AddOnly, locked: false };
    let report = repair.settle(None, false, &|_: &str| {}).await;
    assert!(report.failed.is_empty(), "{:?}", report.failed);
    assert!(check(&scan(&game.0), target.loader.as_deref()).is_empty(), "{:?}", game.files());
    println!("{:?}", game.files());
}

#[tokio::test]
async fn needed_mod_of_the_same_author_is_found_by_its_name() {
    let need = [("furstudio", "[1.0,)")];
    let game = Game::new("same-author");
    game.put("style.jar", &neo_mod("furstyle", "0.7.6", &need));
    game.track("cf:1", "cf:1:10", "style.jar");
    let net = FakeNet::default()
        .fits(release("cf:1", "cf:1:10", "0.7.6", &[]), neo_mod("furstyle", "0.7.6", &need))
        .sibling("cf:1", "cf:3", "Other Mod")
        .sibling("cf:1", "cf:2", "Fur Studio")
        .fits(release("cf:2", "cf:2:20", "1.2", &[]).named("FurStudio-1.2.jar"), neo_mod("furstudio", "1.2", &[]))
        .fits(release("cf:3", "cf:3:30", "1.0", &[]), neo_mod("other", "1.0", &[]));
    let target = target();
    let repair = Repair { net: &net, game_dir: &game.0, target: &target, consent: Consent::AddOnly, locked: false };
    let report = repair.settle(None, false, &|_: &str| {}).await;
    assert!(report.failed.is_empty(), "{:?}", report.failed);
    assert_eq!(net.downloaded(), ["cf:2:20"]);
    assert!(content::load_manifest(&game.0).projects.contains_key("cf:2"));
}

#[tokio::test]
async fn mod_only_for_hand_download_is_told_apart() {
    let need = [("furstudio", "[1.0,)")];
    let game = Game::new("by-hand");
    game.put("style.jar", &neo_mod("furstyle", "0.7.6", &need));
    let mut closed = release("cf:2", "cf:2:20", "1.2", &[]).named("FurStudio-1.2.jar");
    closed.url.clear();
    let net = FakeNet::default().slug("furstudio", "cf:2").fits(closed, neo_mod("furstudio", "1.2", &[]));
    let target = target();
    let repair = Repair { net: &net, game_dir: &game.0, target: &target, consent: Consent::AddOnly, locked: false };
    let report = repair.settle(None, false, &|_: &str| {}).await;
    assert_eq!(report.failed[0].1, Refusal::ByHand("cf:2".into()));
    assert!(net.downloaded().is_empty());
}

#[tokio::test]
#[ignore]
async fn live_curseforge_brings_fur_studio() {
    let net = Stores::new().unwrap();
    let target = InstanceTarget { game_version: "1.20.1".into(), loader: Some("fabric".into()) };
    let style = net.releases("cf:1914678", Some(&target)).await.unwrap().into_iter().next().unwrap();
    let bytes = net.download(&style).await.unwrap();
    for tracked in [true, false] {
        let game = Game::new(if tracked { "live-fur-tracked" } else { "live-fur-dropped" });
        game.put(&style.file_name, &bytes);
        if tracked {
            game.track(&style.project, &style.id, &style.file_name);
        }
        let repair = Repair { net: &net, game_dir: &game.0, target: &target, consent: Consent::AddOnly, locked: false };
        let report = repair.settle(None, false, &|_: &str| {}).await;
        println!("{:?} {:?} {:?}", game.files(), report.done, report.failed);
        assert!(content::load_manifest(&game.0).projects.contains_key("cf:1914583"));
        assert!(check(&scan(&game.0), target.loader.as_deref()).is_empty());
    }
}
