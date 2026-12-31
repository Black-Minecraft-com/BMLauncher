use std::sync::Arc;
use std::time::Duration;

use iroh::endpoint::presets;
use iroh::{Endpoint, SecretKey};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};

use super::guest::Visit;
use super::host::{Host, Place};
use super::lan;
use super::link::{self, Way};
use super::gifts::{Basket, Gift};
use super::pack_settings;
use super::recipe::{Recipe, RecipeMod};
use super::refresh::{origin_of, Changes, Plan};
use super::wire;

fn recipe() -> Recipe {
    Recipe {
        name: "Наш мир".into(),
        minecraft: "1.21.1".into(),
        loader: Some("fabric".into()),
        loader_version: Some("0.16.5".into()),
        mods: vec![RecipeMod { file: "sodium.jar".into(), sha1: "a".repeat(40), url: "https://cdn.modrinth.com/data/x/sodium.jar".into(), size: 10 }],
        missing: vec!["mine.jar".into()],
        pack: None,
        gifts: Vec::new(),
        origin: None,
    }
}

async fn near() -> Endpoint {
    Endpoint::builder(presets::N0DisableRelay)
        .alpns(vec![wire::ALPN.to_vec(), super::gifts::ALPN.to_vec()])
        .clear_ip_transports()
        .bind_addr("127.0.0.1:0")
        .unwrap()
        .bind()
        .await
        .unwrap()
}

fn place(endpoint: &Endpoint) -> iroh::EndpointAddr {
    endpoint.bound_sockets().into_iter().fold(iroh::EndpointAddr::new(endpoint.id()), |addr, socket| addr.with_ip_addr(socket))
}

async fn echo_world() -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    tokio::spawn(async move {
        while let Ok((mut socket, _)) = listener.accept().await {
            tokio::spawn(async move {
                let (mut from, mut to) = socket.split();
                let _ = tokio::io::copy(&mut from, &mut to).await;
            });
        }
    });
    port
}

async fn hosted() -> (Arc<Host>, Endpoint) {
    let endpoint = near().await;
    let host = Host::new(None, "row", "Наш мир", Default::default(), endpoint.clone());
    tokio::spawn(host.clone().accept(endpoint.clone()));
    (host, endpoint)
}

fn answer_knocks(host: Arc<Host>, yes: bool) {
    tokio::spawn(async move {
        loop {
            tokio::time::sleep(Duration::from_millis(20)).await;
            for guest in host.view().guests.iter().filter(|g| g.place == Place::Knocking) {
                let _ = host.answer(&guest.id, yes);
            }
        }
    });
}

async fn echoed(port: u16, text: &[u8]) -> Vec<u8> {
    let mut game = TcpStream::connect(("127.0.0.1", port)).await.unwrap();
    game.write_all(text).await.unwrap();
    let mut back = vec![0u8; text.len()];
    tokio::time::timeout(Duration::from_secs(20), game.read_exact(&mut back)).await.unwrap().unwrap();
    back
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn friend_walks_into_the_world() {
    let (host, endpoint) = hosted().await;
    assert!(host.invite(Way::Private).await.is_err());
    host.ready(recipe(), echo_world().await);
    let (_, secret, _) = link::read(&host.invite(Way::Private).await.unwrap()).unwrap();
    answer_knocks(host.clone(), true);
    let visit = Visit::knock(near().await, place(&endpoint), secret, "Friend_1").await.unwrap();
    assert_eq!(visit.recipe, recipe());
    let port = visit.open(false).await.unwrap();
    let big: Vec<u8> = (0..3_000_000u32).map(|i| (i % 251) as u8).collect();
    assert_eq!(echoed(port, b"hello").await, b"hello");
    let mut game = TcpStream::connect(("127.0.0.1", port)).await.unwrap();
    let (mut from, mut to) = game.split();
    let mut back = vec![0u8; big.len()];
    let (wrote, read) = tokio::join!(to.write_all(&big), from.read_exact(&mut back));
    wrote.unwrap();
    read.unwrap();
    assert!(back == big);
    let guests = host.view().guests;
    assert_eq!((guests.len(), guests[0].nick.as_str(), guests[0].place), (1, "Friend_1", Place::Here));

    let stranger = Visit::knock(near().await, place(&endpoint), link::new_secret(), "Stranger").await;
    assert!(stranger.is_err_and(|e| e.contains("ссылка")));

    host.remove(&guests[0].id);
    assert!(host.view().guests.is_empty());
    visit.leave().await;
    host.stop().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn welcome_friend_walks_in_without_asking() {
    let (host, endpoint) = hosted().await;
    assert_eq!(host.open_label(), None);
    host.ready(recipe(), echo_world().await);
    assert_eq!(host.open_label().as_deref(), Some("Наш мир"));
    let (_, secret, _) = link::read(&host.invite(Way::Private).await.unwrap()).unwrap();
    let (first, second, third) = (near().await, near().await, near().await);

    host.let_in("friend", first.id());
    let wrong = Visit::knock(first.clone(), place(&endpoint), link::new_secret(), "Kid").await;
    assert!(wrong.is_err_and(|e| e.contains("ссылка")));
    host.let_in("friend", second.id());
    let visit = Visit::knock(second.clone(), place(&endpoint), secret, "Kid").await.unwrap();
    assert_eq!(host.view().guests[0].place, Place::Here);
    assert_eq!(echoed(visit.open(false).await.unwrap(), b"hello").await, b"hello");

    host.remove(&second.id().to_string());
    assert!(host.was_shown_out("friend"));
    host.let_in("friend", third.id());
    answer_knocks(host.clone(), false);
    let back = Visit::knock(third, place(&endpoint), secret, "Kid").await;
    assert!(back.is_err_and(|e| e.contains("не впустил")));

    let fourth = near().await;
    host.let_in("other", fourth.id());
    host.forget("other");
    assert!(Visit::knock(fourth, place(&endpoint), secret, "Kid").await.is_err());
    visit.leave().await;
    host.stop().await;
}

pub async fn busy_world() -> (Arc<Host>, Arc<Visit>) {
    let (host, endpoint) = hosted().await;
    host.ready(recipe(), echo_world().await);
    host.doorstep(near().await);
    let (_, secret, _) = link::read(&host.invite(Way::Private).await.unwrap()).unwrap();
    answer_knocks(host.clone(), true);
    let visit = Visit::knock(near().await, place(&endpoint), secret, "Friend").await.unwrap();
    (host, visit)
}

struct Folder(std::path::PathBuf);

impl Folder {
    fn new(name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("bm-gifts-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        Self(dir)
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn gift(file: &str, body: &[u8]) -> Gift {
    use sha1::Digest;
    Gift { file: file.into(), sha1: crate::launcher::content::hex(&sha1::Sha1::digest(body)), size: body.len() as u64 }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn mods_go_only_to_a_friend_and_arrive_whole() {
    let (shelf, bag, mods) = (Folder::new("shelf"), Folder::new("bag"), Folder::new("mods"));
    let body: Vec<u8> = (0..5_000_000u32).map(|i| (i % 249) as u8).collect();
    let physics = gift("physics.jar", &body);
    std::fs::write(shelf.0.join("physics.jar"), &body).unwrap();
    std::fs::write(shelf.0.join("secret.jar"), b"not in the list").unwrap();

    let (host, endpoint) = hosted().await;
    let mut offered = recipe();
    offered.missing.push("physics.jar".into());
    offered.gifts = vec![physics.clone()];
    host.ready(offered, echo_world().await);
    host.stock(shelf.0.clone());
    assert_eq!((host.view().missing, host.view().gifts), (vec!["mine.jar".to_string()], vec![physics.clone()]));
    let (_, secret, _) = link::read(&host.invite(Way::Private).await.unwrap()).unwrap();
    answer_knocks(host.clone(), true);
    let visit = Visit::knock(near().await, place(&endpoint), secret, "Friend").await.unwrap();
    let basket = Basket::at(bag.0.clone()).unwrap();
    let quiet = |_: u64, _: u64| {};
    let wanted = visit.recipe.gifts.clone();
    assert!(visit.receive(&basket, &wanted, &quiet).await.is_err());

    let guest = host.view().guests[0].id.clone();
    let door = endpoint.id().to_string();
    assert!(!host.trust("чужая дверь", &guest, "friend"));
    assert!(!host.trust(&door, "чужой гость", "friend"));
    assert!(visit.receive(&basket, &wanted, &quiet).await.is_err());
    assert_eq!(host.view().guests[0].friend, None);
    assert!(host.trust(&door, &guest, "friend"));
    assert_eq!(host.view().guests[0].friend.as_deref(), Some("friend"));
    assert!(visit.receive(&basket, &[gift("secret.jar", b"not in the list")], &quiet).await.is_err());

    std::fs::write(basket.part(&physics), &body[..2_000_000]).unwrap();
    let least = std::sync::atomic::AtomicU64::new(u64::MAX);
    let told = |have: u64, _: u64| {
        least.fetch_min(have, std::sync::atomic::Ordering::SeqCst);
    };
    visit.receive(&basket, &wanted, &told).await.unwrap();
    assert!(least.into_inner() > 2_000_000);
    basket.put(&physics, &mods.0).await.unwrap();
    assert!(std::fs::read(mods.0.join("physics.jar")).unwrap() == body);
    assert_eq!(std::fs::read_dir(&mods.0).unwrap().count(), 1);

    std::fs::write(basket.part(&physics), vec![7u8; 2_000_000]).unwrap();
    visit.receive(&basket, &wanted, &quiet).await.unwrap();
    assert!(std::fs::read(basket.part(&physics)).unwrap() == body);

    std::fs::remove_file(basket.part(&physics)).unwrap();
    std::fs::write(shelf.0.join("physics.jar"), vec![1u8; body.len()]).unwrap();
    assert!(visit.receive(&basket, &wanted, &quiet).await.is_err());

    host.remove(&guest);
    std::fs::write(shelf.0.join("physics.jar"), &body).unwrap();
    assert!(visit.receive(&basket, &wanted, &quiet).await.is_err());
    visit.leave().await;
    host.stop().await;
}

#[test]
fn strange_gifts_are_thrown_away() {
    let good = gift("Physics Mod.jar", b"body");
    let mut r = recipe();
    r.gifts = vec![
        good.clone(),
        gift("../evil.jar", b"1"),
        gift("run.exe", b"2"),
        gift("SODIUM.jar", b"3"),
        gift("physics mod.jar", b"4"),
        gift("empty.jar", b""),
        Gift { size: u64::MAX, ..gift("huge.jar", b"5") },
        Gift { sha1: "../x".into(), ..gift("sum.jar", b"6") },
    ];
    assert_eq!(r.checked().unwrap().gifts, [good]);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn both_sides_see_the_line() {
    let (host, endpoint) = hosted().await;
    host.ready(recipe(), echo_world().await);
    let (_, secret, _) = link::read(&host.invite(Way::Private).await.unwrap()).unwrap();
    answer_knocks(host.clone(), true);
    let visit = Visit::knock(near().await, place(&endpoint), secret, "Friend").await.unwrap();
    let line = visit.way().await.unwrap().line.unwrap();
    assert!(!line.relay && line.ping < 1000);
    let mut seen = None;
    for _ in 0..50 {
        seen = host.view().guests.first().and_then(|g| g.line);
        if seen.is_some() {
            break;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    assert!(!seen.unwrap().relay);
    visit.leave().await;
    assert!(visit.way().await.is_none());
    host.stop().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn friend_returns_after_a_broken_line_without_asking() {
    let (host, endpoint) = hosted().await;
    host.ready(recipe(), echo_world().await);
    let (_, secret, _) = link::read(&host.invite(Way::Private).await.unwrap()).unwrap();
    answer_knocks(host.clone(), true);
    let visit = Visit::knock(near().await, place(&endpoint), secret, "Friend").await.unwrap();
    let port = visit.open(false).await.unwrap();
    assert_eq!(echoed(port, b"one").await, b"one");
    visit.break_line().await;
    assert_eq!(echoed(port, b"two").await, b"two");
    assert_eq!(host.view().guests.len(), 1);
    visit.leave().await;
    host.stop().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn refused_friend_gets_nothing() {
    let (host, endpoint) = hosted().await;
    host.ready(recipe(), echo_world().await);
    let (_, secret, _) = link::read(&host.invite(Way::Private).await.unwrap()).unwrap();
    answer_knocks(host.clone(), false);
    let first = Visit::knock(near().await, place(&endpoint), secret, "Nope").await;
    assert!(first.is_err_and(|e| e.contains("не впустил")));
    let second = Visit::knock(near().await, place(&endpoint), secret, "Nope").await;
    assert!(second.is_err_and(|e| e.contains("не впустил")));
    assert!(host.view().guests.is_empty());
    let guess = Visit::knock(near().await, place(&endpoint), link::new_secret(), "Nope").await;
    assert!(guess.is_err_and(|e| e.contains("ссылка")));
    assert!(host.view().guests.is_empty());
    host.stop().await;
}

#[test]
fn link_keeps_host_and_secret() {
    let id = SecretKey::from_bytes(&[7u8; 32]).public();
    let secret = link::new_secret();
    for way in [Way::Private, Way::Direct] {
        assert_eq!(link::read(&link::make(id, &secret, way)).unwrap(), (id, secret, way));
    }
    let url = link::make(id, &secret, Way::Private);
    let code = url.split_once("code=").unwrap().1;
    assert_eq!(link::checked(code).unwrap(), code);
    for bad in ["", "abc", &code[1..], &format!("{code}A"), "https://example.com"] {
        assert!(link::read(bad).is_err(), "{bad}");
    }
}

#[test]
fn hears_open_world_but_not_our_own_beacon() {
    assert_eq!(lan::announced_port(b"[MOTD]Steve - World[/MOTD][AD]52013[/AD]"), Some(52013));
    assert_eq!(lan::announced_port(b"[MOTD]Steve[/MOTD][AD]192.168.0.5:52013[/AD]"), Some(52013));
    assert_eq!(lan::announced_port(b"[MOTD]x[/MOTD][AD]0[/AD]"), None);
    assert_eq!(lan::announced_port(b"[AD]99999[/AD]"), None);
    assert_eq!(lan::announced_port(b"noise"), None);
    let ours = lan::announcement("Мир [AD]1[/AD]", 40000);
    assert!(ours.ends_with("[AD]40000[/AD]"));
    assert_eq!(lan::announced_port(ours.as_bytes()), None);
}

#[test]
fn strange_recipes_are_refused() {
    assert!(recipe().checked().is_ok());
    let spoil = |change: fn(&mut Recipe)| {
        let mut r = recipe();
        change(&mut r);
        r.checked().is_err()
    };
    assert!(spoil(|r| r.mods[0].url = "https://example.com/a.jar".into()));
    assert!(spoil(|r| r.mods[0].file = "../a.jar".into()));
    assert!(spoil(|r| r.mods[0].file = "a.exe".into()));
    assert!(spoil(|r| r.mods[0].sha1 = String::new()));
    assert!(spoil(|r| r.minecraft = "../1.21".into()));
    assert!(spoil(|r| r.loader = Some("evil".into())));
    assert!(spoil(|r| r.loader = None));
    assert!(spoil(|r| {
        let twin = r.mods[0].clone();
        r.mods.push(twin);
    }));
}

#[test]
fn recipe_becomes_a_pack() {
    let index = recipe().index();
    assert_eq!(index["dependencies"]["fabric-loader"], "0.16.5");
    assert_eq!(index["files"][0]["path"], "mods/sodium.jar");
    let mut other = recipe();
    other.name = "Другое имя".into();
    assert_eq!(other.digest(), recipe().digest());
    other.mods[0].sha1 = "b".repeat(40);
    assert_ne!(other.digest(), recipe().digest());
}

#[test]
fn old_and_new_launchers_understand_each_other() {
    let plain = serde_json::to_value(recipe()).unwrap();
    assert!(plain.get("pack").is_none() && plain.get("gifts").is_none());
    assert_eq!(serde_json::from_value::<Recipe>(plain).unwrap(), recipe());
    let mut packed = recipe();
    packed.pack = Some("cf:123:456".into());
    assert_eq!(packed.digest(), recipe().digest());
    assert_eq!(packed.clone().checked().unwrap().pack, packed.pack);
    packed.pack = Some("../evil".into());
    assert_eq!(packed.checked().unwrap().pack, None);
}

fn archive(files: &[(&str, &str)]) -> Vec<u8> {
    use std::io::Write;
    let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    for (name, body) in files {
        zip.start_file(*name, zip::write::SimpleFileOptions::default()).unwrap();
        zip.write_all(body.as_bytes()).unwrap();
    }
    zip.finish().unwrap().into_inner()
}

#[test]
fn friend_gets_pack_settings_but_no_programs_or_worlds() {
    let settings = pack_settings::read(&archive(&[
        ("modrinth.index.json", "{}"),
        ("overrides/config/a.toml", "общие"),
        ("client-overrides/config/a.toml", "для игрока"),
        ("overrides/kubejs/server_scripts/r.js", "рецепты"),
        ("overrides/options.txt", "из модпака"),
        ("overrides/mods/evil.jar", "x"),
        ("overrides/config/run.EXE", "x"),
        ("overrides/saves/World/level.dat", "x"),
        ("overrides/servers.dat", "x"),
        ("overrides/.blau/world-call.json", "x"),
        ("overrides/../../out.txt", "x"),
        ("overrides/C:/out.txt", "x"),
    ]))
    .unwrap();
    let names: Vec<&str> = settings.iter().map(|(n, _)| n.as_str()).collect();
    assert_eq!(names, ["config/a.toml", "kubejs/server_scripts/r.js", "options.txt"]);

    let dir = std::env::temp_dir().join(format!("bm-pack-settings-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("options.txt"), "мои клавиши").unwrap();
    pack_settings::lay(&settings, &dir).unwrap();
    let text = |p: &str| std::fs::read_to_string(dir.join(p)).unwrap();
    assert_eq!(text("config/a.toml"), "для игрока");
    assert_eq!(text("options.txt"), "мои клавиши");
    std::fs::remove_dir_all(&dir).unwrap();
}

#[tokio::test]
#[ignore]
async fn live_modpack_settings_come_from_modrinth() {
    let client = crate::launcher::content::http().unwrap();
    let list = crate::launcher::modpack::versions("fabulously-optimized").await.unwrap();
    let link = crate::launcher::modpack::pack_link(&list[0].id).await.unwrap();
    let bytes = crate::launcher::content::fetch_verified(&client, &[link.url], &link.sha1).await.unwrap();
    let settings = pack_settings::read(&bytes).unwrap();
    println!("файлов {}: {:?}", settings.len(), settings.iter().map(|(n, _)| n).take(8).collect::<Vec<_>>());
    assert!(settings.iter().any(|(n, _)| n.starts_with("config/")));
}

#[tokio::test]
#[ignore]
async fn live_modpack_settings_come_from_curseforge() {
    use sha1::Digest;
    let query = serde_json::from_value(serde_json::json!({ "query": "", "projectType": "modpack", "page": 1 })).unwrap();
    let page = serde_json::to_value(crate::launcher::curseforge::search(&query).await.unwrap()).unwrap();
    let mut opened = 0;
    for hit in page["hits"].as_array().unwrap().iter().take(8) {
        let list = crate::launcher::curseforge::pack_versions(hit["projectId"].as_str().unwrap()).await.unwrap();
        let link = match crate::launcher::curseforge::pack_link(&list[0].id).await {
            Ok(link) => link,
            Err(e) => {
                println!("{}: {e}", hit["title"]);
                continue;
            }
        };
        assert!(super::recipe::known_source(&link.url), "{}", link.url);
        assert_eq!(link.sha1.len(), 40);
        println!("{}: {} МБ", hit["title"], link.size / 1048576);
        opened += 1;
        if opened == 1 && link.size < 100 * 1048576 {
            let client = crate::launcher::content::http().unwrap();
            let bytes = client.get(&link.url).send().await.unwrap().bytes().await.unwrap().to_vec();
            assert_eq!(crate::launcher::content::hex(&sha1::Sha1::digest(&bytes)), link.sha1);
            let settings = pack_settings::read(&bytes).unwrap();
            println!("файлов {}", settings.len());
        }
    }
    assert!(opened > 0);
}

#[test]
fn only_this_computer_may_use_the_door() {
    let at = |s: &str| s.parse().unwrap();
    assert!(wire::same_computer(at("127.0.0.1:5"), at("127.0.0.1:6")));
    assert!(wire::same_computer(at("192.168.0.7:5"), at("192.168.0.7:6")));
    assert!(!wire::same_computer(at("192.168.0.8:5"), at("192.168.0.7:6")));
    assert_eq!(wire::clean_nick("<b>Петя_x</b>"), "b_xb");
}

async fn live_visit(way: Way) -> bool {
    let hidden = wire::endpoint(Way::Private).await.unwrap();
    tokio::time::timeout(Duration::from_secs(20), hidden.online()).await.unwrap();
    assert_eq!(hidden.addr().ip_addrs().count(), 0);
    let host = Host::new(None, "row", "Наш мир", Default::default(), hidden.clone());
    tokio::spawn(host.clone().accept(hidden));
    host.ready(recipe(), echo_world().await);
    let (id, secret, read) = link::read(&host.invite(way).await.unwrap()).unwrap();
    assert_eq!(read, way);
    answer_knocks(host.clone(), true);
    tokio::time::sleep(Duration::from_secs(3)).await;
    let mine = wire::endpoint(way).await.unwrap();
    let visit = Visit::knock(mine.clone(), id.into(), secret, "Friend").await.unwrap();
    let port = visit.open(false).await.unwrap();
    assert_eq!(echoed(port, b"hello").await, b"hello");
    let began = std::time::Instant::now();
    let size = 2_000_000usize;
    let game = TcpStream::connect(("127.0.0.1", port)).await.unwrap();
    let (mut from, mut to) = game.into_split();
    let sender = tokio::spawn(async move {
        let _ = to.write_all(&vec![7u8; size]).await;
        to
    });
    let mut back = vec![0u8; 64 * 1024];
    let mut got = 0;
    let mut marks = Vec::new();
    while got < size && began.elapsed() < Duration::from_secs(30) {
        if let Ok(Ok(n)) = tokio::time::timeout(Duration::from_secs(5), from.read(&mut back)).await {
            got += n;
        }
        if marks.len() < began.elapsed().as_secs() as usize / 5 {
            marks.push(got / 1024);
        }
    }
    println!("{way:?}: {got} of {size} bytes in {:?}, KB every 5 s: {marks:?}", began.elapsed());
    sender.abort();
    let only_relay = visit.only_relay().await && mine.addr().ip_addrs().count() == 0;
    visit.leave().await;
    host.stop().await;
    only_relay
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore]
async fn live_private_link_never_shows_addresses() {
    assert!(live_visit(Way::Private).await);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore]
async fn live_direct_link_goes_straight() {
    assert!(!live_visit(Way::Direct).await);
}

#[test]
fn only_known_shops_are_trusted() {
    let with = |url: &str| {
        let mut r = recipe();
        r.mods[0].url = url.into();
        r.checked().is_ok()
    };
    assert!(with("https://edge.forgecdn.net/files/1/2/a.jar"));
    assert!(with("https://mediafilez.forgecdn.net/files/1/2/a.jar"));
    assert!(!with("https://edge.forgecdn.net.evil.example/a.jar"));
    assert!(!with("http://edge.forgecdn.net/a.jar"));
}

fn jar(id: &str, version: &str) -> Vec<u8> {
    let about = format!("{{\"schemaVersion\":1,\"id\":\"{id}\",\"version\":\"{version}\"}}");
    archive(&[("fabric.mod.json", &about)])
}

fn listed(file: &str, body: &[u8]) -> RecipeMod {
    let known = gift(file, body);
    RecipeMod { file: file.into(), sha1: known.sha1, url: format!("https://cdn.modrinth.com/data/x/{file}"), size: known.size }
}

#[test]
fn friends_build_changes_in_place() {
    let folder = Folder::new("refresh");
    let mods = folder.0.join("mods");
    std::fs::create_dir_all(&mods).unwrap();
    let (stays, old, own, leaves, fresh) = (jar("stays", "1"), jar("tree", "1"), jar("own", "1"), jar("leaves", "1"), jar("tree", "2"));
    for (file, body) in [("stays.jar", &stays), ("leaves.jar", &leaves), ("tree-1.jar", &old), ("own.jar", &own)] {
        std::fs::write(mods.join(file), body).unwrap();
    }
    let before = [listed("stays.jar", &stays), listed("leaves.jar", &leaves)];
    let mut now = recipe();
    now.mods = vec![listed("stays.jar", &stays), listed("tree-2.jar", &fresh)];
    let plan = Plan::make(&folder.0, &before, &now).unwrap();
    assert_eq!(plan.changes(), Changes { add: 1, remove: 1 });

    assert!(plan.apply(&folder.0, &now).is_err());
    assert!(mods.join("leaves.jar").is_file(), "без докачанных модов ничего не трогаем");

    std::fs::create_dir_all(Plan::incoming(&folder.0)).unwrap();
    std::fs::write(Plan::staged(&folder.0, &plan.bring[0]), &fresh).unwrap();
    plan.apply(&folder.0, &now).unwrap();
    let mut left: Vec<String> = std::fs::read_dir(&mods).unwrap().flatten().map(|e| e.file_name().into_string().unwrap()).collect();
    left.sort();
    assert_eq!(left, ["own.jar", "stays.jar", "tree-1.jar.disabled", "tree-2.jar"]);
    assert_eq!(plan.ours, now.mods);
    assert_eq!(Plan::make(&folder.0, &plan.ours, &now).unwrap().changes(), Changes { add: 0, remove: 0 });
}

#[test]
fn same_pack_at_a_friend_is_recognised_by_its_mods() {
    let folder = Folder::new("twin");
    let (a, b) = (jar("a", "1"), jar("b", "1"));
    std::fs::write(folder.0.join("renamed.jar"), &a).unwrap();
    let mut now = recipe();
    now.mods = vec![listed("a.jar", &a), listed("b.jar", &b)];
    assert!(!now.lies_whole_in(&folder.0));
    std::fs::write(folder.0.join("b.jar"), &b).unwrap();
    assert!(now.lies_whole_in(&folder.0));
    std::fs::write(folder.0.join("b.jar"), jar("b", "2")).unwrap();
    assert!(!now.lies_whole_in(&folder.0));
    std::fs::write(folder.0.join("b.jar"), &b).unwrap();
    std::fs::write(folder.0.join("extra.jar"), jar("extra", "1")).unwrap();
    assert!(!now.lies_whole_in(&folder.0));
}

#[test]
fn friends_own_copy_is_never_removed() {
    let folder = Folder::new("own-copy");
    let mods = folder.0.join("mods");
    std::fs::create_dir_all(&mods).unwrap();
    let body = jar("map", "1");
    std::fs::write(mods.join("my-map.jar"), &body).unwrap();
    let mut now = recipe();
    now.mods = vec![listed("map.jar", &body)];
    let plan = Plan::make(&folder.0, &[], &now).unwrap();
    assert!(plan.bring.is_empty() && plan.ours.is_empty());
    now.mods.clear();
    assert!(Plan::make(&folder.0, &plan.ours, &now).unwrap().drop.is_empty());
}

#[test]
fn build_keeps_its_mark_but_never_tells_the_seed() {
    let folder = Folder::new("origin");
    let first = origin_of(&folder.0, "row").unwrap();
    assert_eq!(origin_of(&folder.0, "row"), Some(first.clone()));
    assert_ne!(origin_of(&folder.0, "copy"), Some(first.clone()));
    assert_ne!(std::fs::read_to_string(folder.0.join(".blau/world-origin")).unwrap(), first);
    let mut sent = recipe();
    sent.origin = Some("../evil".into());
    assert_eq!(sent.checked().unwrap().origin, None);
}

#[test]
fn game_knows_the_launcher_is_near() {
    let dir = std::env::temp_dir().join(format!("bm-near-{}", std::process::id()));
    super::panel::say_near(&dir).unwrap();
    let folder = dir.join(".blau").join("friends");
    let shown = std::fs::read_to_string(folder.join("near.json")).unwrap();
    assert!(shown.starts_with("{\"beat\":") && !folder.join("state.json").exists());
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn game_panel_never_sees_the_link() {
    use super::host::Phase;
    use super::panel::{Ask, Knock, Panel, State};
    let dir = std::env::temp_dir().join(format!("bm-friends-{}", std::process::id()));
    let panel = Panel::new(&dir);
    panel.show(&State { phase: Phase::Ready, copies: 1, here: 0, knock: Some(Knock { id: "a".into(), nick: "Friend".into() }) }).unwrap();
    let folder = dir.join(".blau").join("friends");
    let shown = std::fs::read_to_string(folder.join("state.json")).unwrap();
    assert!(shown.contains("\"phase\":\"ready\"") && shown.contains("\"beat\":") && !shown.contains("code="));
    assert_eq!(panel.asked(), None);
    std::fs::write(folder.join("ask.json"), r#"{"do":"yes","id":"a"}"#).unwrap();
    assert_eq!(panel.asked(), Some(Ask::Yes { id: "a".into() }));
    assert_eq!(panel.asked(), None);
    std::fs::write(folder.join("ask.json"), "junk").unwrap();
    assert_eq!(panel.asked(), None);
    panel.hide();
    assert!(!folder.join("state.json").exists());
    let _ = std::fs::remove_dir_all(dir);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn one_link_is_enough_for_everyone() {
    let (host, endpoint) = hosted().await;
    host.ready(recipe(), echo_world().await);
    let url = host.invite(Way::Private).await.unwrap();
    assert_eq!(url, host.invite(Way::Private).await.unwrap());
    let (_, secret, _) = link::read(&url).unwrap();
    answer_knocks(host.clone(), true);
    let mut visits = Vec::new();
    for nick in ["First", "Second", "Third"] {
        let visit = Visit::knock(near().await, place(&endpoint), secret, nick).await.unwrap();
        let port = visit.open(false).await.unwrap();
        assert_eq!(echoed(port, b"hello").await, b"hello");
        visits.push(visit);
    }
    assert_eq!(host.view().guests.len(), 3);
    for visit in visits {
        visit.leave().await;
    }
    host.stop().await;
}

#[test]
fn old_doors_leave_the_server_list_and_real_servers_stay() {
    let dir = std::env::temp_dir().join(format!("blau-world-doors-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let list = [("Мир", "127.0.0.1:53090"), ("Мир", "127.0.0.1:47625"), ("Свой", "127.0.0.1:25565"), ("Свой", "127.0.0.1:50000"), ("Мир", "mc.example.org")];
    for (name, ip) in list {
        crate::launcher::server_list::remember(&dir, name, ip).unwrap();
    }
    assert_eq!(crate::launcher::server_list::forget(&dir, |name, ip| super::guest::our_entry("Мир", name, ip)).unwrap(), 2);
    let left: Vec<String> = crate::launcher::server_list::entries(&dir).into_iter().map(|(_, ip)| ip).collect();
    assert_eq!(left, ["mc.example.org", "127.0.0.1:50000", "127.0.0.1:25565"]);
    let _ = std::fs::remove_dir_all(&dir);
}
