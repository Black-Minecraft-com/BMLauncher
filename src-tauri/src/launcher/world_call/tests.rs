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
use super::recipe::{Recipe, RecipeMod};
use super::wire;

fn recipe() -> Recipe {
    Recipe {
        name: "Наш мир".into(),
        minecraft: "1.21.1".into(),
        loader: Some("fabric".into()),
        loader_version: Some("0.16.5".into()),
        mods: vec![RecipeMod { file: "sodium.jar".into(), sha1: "a".repeat(40), url: "https://cdn.modrinth.com/data/x/sodium.jar".into(), size: 10 }],
        missing: vec!["mine.jar".into()],
    }
}

async fn near() -> Endpoint {
    Endpoint::builder(presets::N0DisableRelay)
        .alpns(vec![wire::ALPN.to_vec()])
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
