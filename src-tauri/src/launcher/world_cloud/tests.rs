use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use rand::RngCore;

use super::archive::{self, PackJob, Snapshot};
use super::config::{new_id, read_json, write_json, Book, Compression, Kind, Marks, RowPlan, Rules, Storage};
use super::engine::{close_marks, deliver, fetch, probe};
use super::naming::{slug, CopyName};
use super::remote::{Dropbox, Fault, Google, Http, Remote, Yandex, APP_FOLDER};
use super::schedule::{due, due_after_game, next_at, stale};
use super::secrets::{keyfile, Secret, Vault};
use super::transfer::{LocalFile, Meter};
use crate::launcher::file_copy::CancelToken;

const HOUR: i64 = 3600;
const DAY: i64 = 24 * HOUR;
const NOW: i64 = 1_800_000_000;

struct Temp(PathBuf);

impl Temp {
    fn new() -> Self {
        let dir = std::env::temp_dir().join(format!("bm-world-cloud-{}-{}", std::process::id(), new_id()));
        fs::create_dir_all(&dir).unwrap();
        Self(dir)
    }

    fn world(&self, name: &str) -> PathBuf {
        let dir = self.0.join("saves").join(name);
        fs::create_dir_all(dir.join("region")).unwrap();
        fs::create_dir_all(dir.join("empty")).unwrap();
        fs::write(dir.join("level.dat"), b"v1").unwrap();
        fs::write(dir.join("session.lock"), b"x").unwrap();
        fs::write(dir.join("region/r.0.0.mca"), vec![7u8; 300_000]).unwrap();
        fs::write(dir.join("DistantHorizons.sqlite"), b"cache").unwrap();
        dir
    }
}

impl Drop for Temp {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn pack(world: &Path, name: &str, out: &Path) -> Result<(LocalFile, String), String> {
    let cancel = CancelToken::default();
    PackJob {
        world,
        name,
        instance: "Сборка",
        at: NOW,
        compression: Compression::Fast,
        skip_caches: true,
        cancel: &cancel,
        step: &|_, _| {},
    }
    .run(out)
}

fn meter() -> Meter {
    Meter::new(CancelToken::default(), 0, Arc::new(|_| {}))
}

fn copy_name(at: i64, device: &str, world: &str) -> CopyName {
    CopyName::new(device, "row", "Моя сборка", world, at, &"ab".repeat(32))
}

fn storage(kind: Kind) -> Storage {
    Storage {
        id: "s".into(),
        name: "n".into(),
        kind,
        enabled: true,
        host: String::new(),
        port: 0,
        user: String::new(),
        path: String::new(),
        implicit_tls: false,
        pin: None,
    }
}

#[test]
fn names_round_trip_and_reject_foreign() {
    let n = copy_name(NOW, "0011aabb", "Мой мир");
    let file = n.file();
    assert!(file.starts_with("Moya-sborka__Moy-mir__") || file.starts_with("moya-sborka__moy-mir__"), "{file}");
    assert!(file.is_ascii());
    assert_eq!(CopyName::parse(&file), Some(n));
    for foreign in ["photo.zip", "a__b__c__d.zip", "world.zip", "../x.zip", &file.replace(".zip", ".rar"), &file.replace("bm1", "bm2"), &format!("x/{file}")] {
        assert_eq!(CopyName::parse(foreign), None, "{foreign}");
    }
    assert_eq!(slug("世界"), "world");
    assert_eq!(slug("../../etc"), "etc");
}

#[test]
fn schedule_by_interval_game_and_retry() {
    let rules = Rules { by_interval: true, every_hours: 6, min_gap_minutes: 30, ..Default::default() };
    let at = |t: i64| Marks { last_ok: Some(t), ..Default::default() };
    assert!(due(&rules, &Marks::default(), NOW));
    assert!(!due(&rules, &at(NOW - 5 * HOUR), NOW));
    assert!(due(&rules, &at(NOW - 6 * HOUR), NOW));
    assert!(due(&rules, &at(NOW + DAY), NOW));
    assert_eq!(next_at(&rules, &at(NOW - HOUR), NOW), Some(NOW + 5 * HOUR));
    let manual = Rules { by_interval: false, after_game: false, ..rules.clone() };
    assert!(!due(&manual, &Marks::default(), NOW));
    assert!(!due_after_game(&manual, &Marks::default(), NOW));
    assert_eq!(next_at(&manual, &Marks::default(), NOW), None);
    assert!(due(&manual, &Marks { pending: true, ..Default::default() }, NOW));
    let game = Rules { by_interval: false, ..rules.clone() };
    assert!(!due_after_game(&game, &at(NOW - 10 * 60), NOW));
    assert!(due_after_game(&game, &at(NOW - 31 * 60), NOW));
    let failed = |ago: i64| Marks { last_try: Some(NOW - ago), last_error: Some("e".into()), pending: true, ..Default::default() };
    assert!(!due(&rules, &failed(60), NOW));
    assert!(due(&rules, &failed(31 * 60), NOW));
}

#[test]
fn marks_after_run() {
    let mut m = Marks::default();
    close_marks(&mut m, Some("сеть".into()), false, false, NOW);
    assert!(m.pending && m.last_ok.is_none());
    close_marks(&mut m, None, true, false, NOW);
    assert!(m.pending && m.last_ok.is_none());
    close_marks(&mut m, Some("Отменено".into()), false, true, NOW);
    assert!(!m.pending);
    close_marks(&mut m, None, false, false, NOW);
    assert!(!m.pending && m.last_ok == Some(NOW) && m.last_error.is_none());
}

#[test]
fn cleanup_touches_only_own_copies() {
    let me = "0011aabb";
    let fresh = copy_name(NOW, me, "A");
    let mut files: Vec<String> = (0..6).map(|d| copy_name(NOW - d * DAY, me, "A").file()).collect();
    files.extend([copy_name(NOW - 90 * DAY, "ffffffff", "A").file(), copy_name(NOW - 90 * DAY, me, "B").file(), "holiday.zip".into()]);
    let rules = |keep_last, keep_days| Rules { keep_last, keep_days, ..Default::default() };
    let mut gone = stale(&files, &fresh, &rules(3, 0), NOW);
    gone.sort();
    let mut want = files[3..6].to_vec();
    want.sort();
    assert_eq!(gone, want);
    assert_eq!(stale(&files, &fresh, &rules(0, 4), NOW), vec![files[5].clone()]);
    assert!(stale(&files, &fresh, &rules(0, 0), NOW).is_empty());
    assert_eq!(stale(&files, &fresh, &rules(1, 0), NOW).len(), 5);
    assert!(stale(&files[1..], &fresh, &rules(1, 1), NOW).is_empty());
    let late = copy_name(NOW - 3 * DAY, me, "A");
    assert!(!stale(&files, &late, &rules(1, 1), NOW).contains(&late.file()));
}

#[test]
fn secrets_are_sealed() {
    let t = Temp::new();
    let file = t.0.join("vault.dat");
    let vault = Vault::at(file.clone());
    let secret = Secret { password: "очень-тайный-пароль".into(), key: "PRIVATE-KEY-BODY".into(), ..Default::default() };
    vault.change(|all| {
        all.insert("id".into(), secret.clone());
    })
    .unwrap();
    assert_eq!(vault.get("id").unwrap(), secret);
    assert!(vault.get("other").is_err());
    let raw = fs::read(&file).unwrap();
    for plain in ["тайный", "PRIVATE-KEY", "password"] {
        assert!(!raw.windows(plain.len()).any(|w| w == plain.as_bytes()));
    }
    assert!(!format!("{secret:?}").contains("PRIVATE"));
    fs::write(&file, b"garbage").unwrap();
    assert!(vault.get("id").is_err());
}

#[test]
fn keyfile_seal_needs_the_same_key() {
    let t = Temp::new();
    let (a, b) = (t.0.join("a.key"), t.0.join("b.key"));
    let sealed = keyfile::seal(b"token", &a).unwrap();
    assert!(!sealed.windows(5).any(|w| w == b"token"));
    assert_eq!(keyfile::open(&sealed, &a).as_deref(), Some(&b"token"[..]));
    keyfile::seal(b"x", &b).unwrap();
    assert!(keyfile::open(&sealed, &b).is_none());
    assert!(keyfile::open(&sealed[..5], &a).is_none());
}

#[test]
fn settings_survive_and_hold_no_secrets() {
    let t = Temp::new();
    let path = t.0.join("book.json");
    let mut book = Book { device: "0011aabb".into(), storages: vec![storage(Kind::Ftp)], ..Default::default() };
    book.rows.insert("r".into(), RowPlan { enabled: true, all_storages: false, storages: vec!["s".into()], ..Default::default() });
    write_json(&path, &book).unwrap();
    let back: Book = read_json(&path).unwrap();
    assert_eq!(back.targets("r").len(), 1);
    assert!(back.storages[0].unencrypted());
    assert_eq!(back.rules, Rules::default());
    assert!(!fs::read_to_string(&path).unwrap().contains("password"));
    let wild = Rules { every_hours: 0, keep_last: u32::MAX, ..Default::default() }.cleaned();
    assert_eq!((wild.every_hours, wild.keep_last), (1, 1000));
}

#[test]
fn archive_restores_beside_existing_world() {
    let t = Temp::new();
    let world = t.world("Мой мир");
    let zip = t.0.join("c.zip");
    let (file, print) = pack(&world, "Мой мир", &zip).unwrap();
    assert_eq!(file.size, fs::metadata(&zip).unwrap().len());
    assert_eq!(print, Snapshot::take(&world, true).unwrap().fingerprint());
    fs::write(world.join("level.dat"), b"v2!").unwrap();
    let saves = t.0.join("saves");
    let cancel = CancelToken::default();
    let made = archive::unpack(&zip, &saves, "Мой мир", &cancel).unwrap();
    assert_eq!(made, "Мой мир (2)");
    assert_eq!(fs::read(world.join("level.dat")).unwrap(), b"v2!");
    let back = saves.join(&made);
    assert_eq!(fs::read(back.join("level.dat")).unwrap(), b"v1");
    assert_eq!(fs::read(back.join("region/r.0.0.mca")).unwrap(), vec![7u8; 300_000]);
    assert!(back.join("empty").is_dir());
    assert!(!back.join("session.lock").exists() && !back.join("DistantHorizons.sqlite").exists());
    assert_eq!(archive::read_meta(&zip).unwrap().world, "Мой мир");
    for bad in ["", "..", "a/b", "a\\b", ".hidden"] {
        assert!(archive::unpack(&zip, &saves, bad, &cancel).is_err(), "{bad}");
    }
    assert_eq!(archive::world_names(&t.0), ["Мой мир", "Мой мир (2)"]);
}

fn hostile_zip(path: &Path, entry: &str) {
    let mut zip = zip::ZipWriter::new(fs::File::create(path).unwrap());
    let o = zip::write::SimpleFileOptions::default();
    zip.start_file("bm-world.json", o).unwrap();
    zip.write_all(br#"{"world":"w","instance":"i","created":0,"files":1,"bytes":1}"#).unwrap();
    zip.start_file("w/level.dat", o).unwrap();
    zip.write_all(b"x").unwrap();
    zip.start_file(entry, o).unwrap();
    zip.write_all(b"evil").unwrap();
    zip.finish().unwrap();
}

#[test]
fn hostile_archives_leave_nothing_behind() {
    let t = Temp::new();
    let saves = t.0.join("saves");
    let zip = t.0.join("h.zip");
    let mut entries = vec!["w/../../evil.txt", "../evil.txt", "/evil.txt", "w/a/../../../evil.txt", "other/evil.txt"];
    if cfg!(windows) {
        entries.extend(["w/C:/evil.txt", "w/..\\..\\evil.txt", "w/a:stream", "w/nul"]);
    }
    for entry in entries {
        hostile_zip(&zip, entry);
        assert!(archive::unpack(&zip, &saves, "w", &CancelToken::default()).is_err(), "{entry}");
        assert!(!t.0.join("evil.txt").exists());
        assert_eq!(fs::read_dir(&saves).unwrap().count(), 0, "{entry}");
    }
}

#[cfg(windows)]
#[test]
fn open_world_is_not_copied() {
    let t = Temp::new();
    let world = t.world("w");
    assert!(!archive::in_use(&world));
    let lock = fs::File::options().read(true).write(true).open(world.join("session.lock")).unwrap();
    lock.try_lock().unwrap();
    assert!(archive::in_use(&world));
    let zip = t.0.join("c.zip");
    assert_eq!(pack(&world, "w", &zip).unwrap_err(), archive::CHANGED);
    assert!(!zip.exists());
    drop(lock);
    assert!(pack(&world, "w", &zip).is_ok());
}

#[test]
fn cancelled_pack_leaves_no_file() {
    let t = Temp::new();
    let world = t.world("w");
    let cancel = CancelToken::default();
    let zip = t.0.join("c.zip");
    let job = PackJob {
        world: &world,
        name: "w",
        instance: "i",
        at: NOW,
        compression: Compression::Normal,
        skip_caches: true,
        cancel: &cancel,
        step: &|_, _| cancel.cancel(),
    };
    assert!(job.run(&zip).is_err());
    assert!(!zip.exists());
}

async fn full_cycle(remote: &mut Remote) {
    let t = Temp::new();
    let world = t.world("Мир");
    let saves = t.0.join("restored");
    let device = new_id();
    let rules = Rules { keep_last: 2, ..Default::default() };
    probe(remote).await.unwrap();
    let before = remote.list().await.unwrap().len();
    let mut names = Vec::new();
    for i in 0..3u8 {
        let mut body = vec![0u8; 9_500_000];
        rand::thread_rng().fill_bytes(&mut body);
        fs::write(world.join("region/r.0.0.mca"), body).unwrap();
        let zip = t.0.join("c.zip");
        let (file, _) = pack(&world, "Мир", &zip).unwrap();
        assert!(file.size > 8 * 1024 * 1024);
        let name = CopyName::new(&device, "row", "Сборка", "Мир", NOW + i64::from(i), &file.sha256);
        let removed = deliver(remote, &name, &file, &rules, &meter()).await.unwrap();
        assert_eq!(removed, u32::from(i == 2));
        names.push(name.file());
    }
    let left: Vec<String> = remote.list().await.unwrap().into_iter().map(|f| f.name).collect();
    assert_eq!(left.len(), before + 2);
    assert!(!left.contains(&names[0]) && left.contains(&names[1]) && left.contains(&names[2]));
    let got = t.0.join("got.zip");
    fetch(remote, &names[2], &got, &meter()).await.unwrap();
    let made = archive::unpack(&got, &saves, "Мир", &CancelToken::default()).unwrap();
    assert_eq!(fs::read(saves.join(made).join("region/r.0.0.mca")).unwrap(), fs::read(world.join("region/r.0.0.mca")).unwrap());
    assert!(fetch(remote, &names[0], &got, &meter()).await.is_err());
    assert!(fetch(remote, "holiday.zip", &got, &meter()).await.is_err());

    let cancel = CancelToken::default();
    let stop = cancel.clone();
    let cut = Meter::new(cancel, 0, Arc::new(move |_| stop.cancel()));
    let zip = t.0.join("c.zip");
    let file = archive::measure(&zip).unwrap();
    let name = CopyName::new(&device, "row", "Сборка", "Мир", NOW + 9, &file.sha256);
    assert!(deliver(remote, &name, &file, &rules, &cut).await.is_err());
    let mut after: Vec<String> = match remote.list().await {
        Ok(files) => files.into_iter().map(|f| f.name).filter(|n| !n.ends_with(".part")).collect(),
        Err(_) => return,
    };
    let mut left: Vec<String> = left.into_iter().filter(|n| !n.ends_with(".part")).collect();
    (after.sort(), left.sort());
    assert_eq!(after, left);
    for f in [&names[1], &names[2]] {
        let found = remote.list().await.unwrap().into_iter().find(|x| x.name == *f).unwrap();
        remote.delete(&found.id).await.unwrap();
    }
}

#[tokio::test]
async fn folder_cycle_keeps_foreign_files() {
    let t = Temp::new();
    let mut s = storage(Kind::Folder);
    s.path = t.0.display().to_string();
    let mut remote = Remote::open(&s, &Secret::default()).await.unwrap();
    fs::write(t.0.join(APP_FOLDER).join("holiday.zip"), b"mine").unwrap();
    full_cycle(&mut remote).await;
    assert_eq!(fs::read(t.0.join(APP_FOLDER).join("holiday.zip")).unwrap(), b"mine");
    s.path = t.0.join("missing").display().to_string();
    assert!(Remote::open(&s, &Secret::default()).await.is_err());
}

#[tokio::test]
async fn spoiled_copy_is_not_restored() {
    let t = Temp::new();
    let mut s = storage(Kind::Folder);
    s.path = t.0.display().to_string();
    let mut remote = Remote::open(&s, &Secret::default()).await.unwrap();
    let name = copy_name(NOW, "0011aabb", "A").file();
    fs::write(t.0.join(APP_FOLDER).join(&name), b"broken").unwrap();
    assert_eq!(fetch(&mut remote, &name, &t.0.join("x"), &meter()).await.unwrap_err(), archive::BROKEN);
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct Live {
    kind: Kind,
    host: String,
    port: u16,
    user: String,
    password: String,
    #[serde(default)]
    key: String,
    #[serde(default)]
    implicit_tls: bool,
}

#[tokio::test]
#[ignore]
async fn live_servers() {
    let raw = std::env::var("BM_WORLD_CLOUD_LIVE").expect("BM_WORLD_CLOUD_LIVE");
    let list: Vec<Live> = serde_json::from_str(&raw).unwrap();
    for l in list {
        println!("== {:?} {}:{}", l.kind, l.host, l.port);
        let mut s = storage(l.kind);
        (s.host, s.port, s.user, s.path, s.implicit_tls) = (l.host, l.port, l.user, "bm/Копии миров".into(), l.implicit_tls);
        let secret = Secret { password: l.password, key: l.key, ..Default::default() };
        let mut opened = Remote::open(&s, &secret).await;
        if let Err(Fault::Untrusted { fingerprint, changed }) = &opened {
            assert!(!changed);
            s.pin = Some(fingerprint.replace(['A', 'B', 'a', 'b'], "0"));
            assert!(matches!(Remote::open(&s, &secret).await, Err(Fault::Untrusted { changed: true, .. })));
            s.pin = Some(fingerprint.clone());
            println!("pinned {fingerprint}");
            opened = Remote::open(&s, &secret).await;
        }
        let mut remote = opened.map_err(String::from).unwrap();
        full_cycle(&mut remote).await;
        let wrong = Secret { password: "wrong".into(), ..Default::default() };
        let refused = match Remote::open(&s, &wrong).await {
            Ok(_) => panic!("wrong password accepted"),
            Err(e) => String::from(e),
        };
        println!("{refused}");
        assert!(refused.contains("не приняло"));
    }
}

#[tokio::test]
#[ignore]
async fn live_fake_clouds() {
    let base = std::env::var("BM_WORLD_CLOUD_FAKE").expect("BM_WORLD_CLOUD_FAKE");
    let http = || Http::new("test-token").unwrap();
    let google = Google::open(http(), &format!("{base}/google")).await.map_err(String::from).unwrap();
    full_cycle(&mut Remote::Google(google)).await;
    full_cycle(&mut Remote::Dropbox(Dropbox::open(http(), &format!("{base}/dropbox"), &format!("{base}/dropbox")))).await;
    full_cycle(&mut Remote::Yandex(Yandex::open(http(), &format!("{base}/yandex")))).await;
    let expired = Http::new("expired").unwrap();
    assert!(matches!(Google::open(expired, &format!("{base}/google")).await, Err(Fault::Text(t)) if t.contains("больше не действует")));
}
