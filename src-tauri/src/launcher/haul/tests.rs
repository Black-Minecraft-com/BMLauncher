use std::sync::atomic::{AtomicBool, AtomicU32, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use sha1::{Digest, Sha1};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

use super::fight::{Fight, Stand};
use super::{Sum, UNIT, bytes, online, part, send};
use crate::launcher::jobs::{Kind, Spec, Trouble, testing};
use crate::launcher::pack_stage::PackStage;

struct Shop {
    data: Vec<u8>,
    cut: AtomicUsize,
    ranges: AtomicBool,
    refuse: AtomicU32,
    slow: AtomicBool,
    asked: Mutex<Vec<usize>>,
    sent: AtomicUsize,
}

impl Shop {
    fn with(seed: u8, len: usize) -> Arc<Self> {
        Arc::new(Self {
            data: (0..len).map(|i| (i as u8).wrapping_mul(31).wrapping_add(seed)).collect(),
            cut: AtomicUsize::new(usize::MAX),
            ranges: AtomicBool::new(true),
            refuse: AtomicU32::new(0),
            slow: AtomicBool::new(false),
            asked: Mutex::new(Vec::new()),
            sent: AtomicUsize::new(0),
        })
    }

    fn sum(&self) -> Sum {
        Sum::sha1(&format!("{:x}", Sha1::digest(&self.data)))
    }

    async fn open(self: &Arc<Self>) -> String {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("http://{}/file.jar", listener.local_addr().unwrap());
        let shop = self.clone();
        tokio::spawn(async move {
            while let Ok((mut s, _)) = listener.accept().await {
                let shop = shop.clone();
                tokio::spawn(async move {
                    let mut raw = [0u8; 2048];
                    let n = s.read(&mut raw).await.unwrap_or(0);
                    let head = String::from_utf8_lossy(&raw[..n]).to_ascii_lowercase();
                    let from = head.lines().find_map(|l| l.strip_prefix("range: bytes=")?.trim_end_matches('-').parse::<usize>().ok()).unwrap_or(0);
                    shop.asked.lock().unwrap().push(from);
                    if shop.refuse.try_update(Ordering::SeqCst, Ordering::SeqCst, |n| n.checked_sub(1)).is_ok() {
                        let _ = s.write_all(b"HTTP/1.1 503 Busy\r\nContent-Length: 0\r\nConnection: close\r\n\r\n").await;
                        return;
                    }
                    let from = if shop.ranges.load(Ordering::SeqCst) { from } else { 0 };
                    let rest = &shop.data[from..];
                    let status = if from > 0 { format!("206 Partial Content\r\nContent-Range: bytes {from}-{}/{}", shop.data.len() - 1, shop.data.len()) } else { "200 OK".into() };
                    let _ = s.write_all(format!("HTTP/1.1 {status}\r\nETag: \"v1\"\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", rest.len()).as_bytes()).await;
                    let rest = &rest[..rest.len().min(shop.cut.load(Ordering::SeqCst))];
                    for piece in rest.chunks(1000) {
                        if s.write_all(piece).await.is_err() {
                            return;
                        }
                        shop.sent.fetch_add(piece.len(), Ordering::SeqCst);
                        if shop.slow.load(Ordering::SeqCst) {
                            tokio::time::sleep(Duration::from_millis(5)).await;
                        }
                    }
                    let _ = s.flush().await;
                });
            }
        });
        url
    }
}

fn client() -> reqwest::Client {
    let _ = rustls::crypto::ring::default_provider().install_default();
    reqwest::Client::builder().no_proxy().build().unwrap()
}

async fn fetch(title: &str, url: String, sum: Sum) -> Result<Vec<u8>, String> {
    testing::run(Spec::new(Kind::Mod, title), async move { bytes(&client(), &[url], &sum).await }).await
}

async fn until(title: &str, ok: impl Fn(&serde_json::Value) -> bool) -> serde_json::Value {
    for _ in 0..2000 {
        if let Some(v) = testing::find(title).filter(&ok) {
            return v;
        }
        tokio::time::sleep(Duration::from_millis(3)).await;
    }
    panic!("«{title}» так и не дождались");
}

#[tokio::test(flavor = "multi_thread")]
async fn broken_connection_goes_on_from_the_same_byte() {
    for sum_known in [true, false] {
        let shop = Shop::with(1 + sum_known as u8, 50_000);
        shop.cut.store(7_000, Ordering::SeqCst);
        let sum = if sum_known { shop.sum() } else { Sum::Unknown };
        let got = fetch("обрывы", shop.open().await, sum).await.unwrap();
        assert_eq!(got, shop.data);
        assert_eq!(shop.sent.load(Ordering::SeqCst), 50_000);
        assert_eq!(*shop.asked.lock().unwrap(), (0..8).map(|i| i * 7_000).collect::<Vec<_>>());
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn server_without_ranges_still_gives_the_whole_file() {
    let shop = Shop::with(3, 20_000);
    shop.ranges.store(false, Ordering::SeqCst);
    shop.cut.store(9_000, Ordering::SeqCst);
    let url = shop.open().await;
    let heal = shop.clone();
    tokio::spawn(async move {
        tokio::time::sleep(UNIT * 4).await;
        heal.cut.store(usize::MAX, Ordering::SeqCst);
    });
    assert_eq!(fetch("без докачки", url, shop.sum()).await.unwrap(), shop.data);
}

#[tokio::test(flavor = "multi_thread")]
async fn busy_server_is_asked_again_and_a_missing_file_is_not() {
    let shop = Shop::with(4, 3_000);
    shop.refuse.store(3, Ordering::SeqCst);
    assert_eq!(fetch("занят", shop.open().await, shop.sum()).await.unwrap(), shop.data);
    assert_eq!(shop.asked.lock().unwrap().len(), 4);

    let dead = Shop::with(5, 3_000);
    dead.refuse.store(u32::MAX, Ordering::SeqCst);
    assert_eq!(fetch("лежит", dead.open().await, dead.sum()).await, Err("Сервер ответил 503".to_string()));
}

#[tokio::test(flavor = "multi_thread")]
async fn spoiled_file_is_never_accepted() {
    let shop = Shop::with(6, 5_000);
    let wrong = Sum::sha1(&"0".repeat(40));
    let out = fetch("порча", shop.open().await, wrong).await;
    assert!(out.unwrap_err().contains("контрольная сумма"));
    assert_eq!(shop.asked.lock().unwrap().len(), 2);
}

#[tokio::test(flavor = "multi_thread")]
async fn pause_stops_the_bytes_and_resume_loses_none() {
    let shop = Shop::with(7, 200_000);
    shop.slow.store(true, Ordering::SeqCst);
    let job = tokio::spawn(fetch("пауза", shop.open().await, shop.sum()));
    let view = until("пауза", |v| v["bytes"].as_u64() > Some(20_000) && v["pausable"] == true).await;
    let id = view["id"].as_u64().unwrap();
    assert!(testing::pause(id, true));
    tokio::time::sleep(Duration::from_millis(60)).await;
    let still = until("пауза", |v| v["paused"] == true).await["bytes"].clone();
    tokio::time::sleep(Duration::from_millis(120)).await;
    assert_eq!(testing::find("пауза").unwrap()["bytes"], still);
    assert!(testing::pause(id, false));
    assert_eq!(job.await.unwrap().unwrap(), shop.data);
    let asked = shop.asked.lock().unwrap().clone();
    assert_eq!(asked, vec![0, still.as_u64().unwrap() as usize]);
}

#[tokio::test(flavor = "multi_thread")]
async fn closed_launcher_goes_on_from_the_saved_piece_and_cancel_removes_it() {
    let shop = Shop::with(8, 200_000);
    shop.slow.store(true, Ordering::SeqCst);
    let url = shop.open().await;
    let saved = part::folder().unwrap().join(format!("{:x}.part", Sha1::digest(&shop.data)));
    let (from, sum) = (url.clone(), shop.sum());
    let killed = tokio::spawn(async move { bytes(&client(), &[from], &sum).await });
    while std::fs::metadata(&saved).map_or(0, |m| m.len()) < 30_000 {
        tokio::time::sleep(Duration::from_millis(3)).await;
    }
    killed.abort();
    let _ = killed.await;
    let had = std::fs::metadata(&saved).unwrap().len() as usize;

    let again = tokio::spawn(fetch("вернулся", url.clone(), shop.sum()));
    let view = until("вернулся", |v| v["bytes"].as_u64() > Some(5_000)).await;
    assert_eq!(*shop.asked.lock().unwrap(), vec![0, had]);
    assert!(testing::cancel(view["id"].as_u64().unwrap()));
    assert!(again.await.unwrap().is_err());
    assert!(!saved.exists());

    shop.slow.store(false, Ordering::SeqCst);
    assert_eq!(fetch("целиком", url, shop.sum()).await.unwrap(), shop.data);
    assert!(!saved.exists());
}

#[test]
fn torn_piece_on_disk_is_thrown_away() {
    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(async {
        let shop = Shop::with(9, 40_000);
        let dir = part::folder().unwrap();
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join(format!("{:x}.part", Sha1::digest(&shop.data))), vec![0u8; 10_000]).unwrap();
        assert_eq!(fetch("рваный", shop.open().await, shop.sum()).await.unwrap(), shop.data);
        assert_eq!(*shop.asked.lock().unwrap(), vec![10_000, 0]);
    });
}

#[test]
fn without_internet_it_never_gives_up_but_a_launch_does() {
    let mut last = Fight::new("a".into(), Stand::Last);
    for _ in 0..500 {
        assert!(last.next(Trouble::Network, false, None).is_some_and(|d| d <= UNIT * 30));
    }
    assert!(last.next(Trouble::Network, true, None).is_none());
    let mut blocked = Fight::new("a".into(), Stand::Last);
    assert_eq!((0..20).take_while(|_| blocked.next(Trouble::Network, true, None).is_some()).count(), 7);
    let mut once = Fight::new("a".into(), Stand::Once);
    assert!(once.next(Trouble::Network, false, None).is_none());
    let mut launch = Fight::new("a".into(), Stand::Launch);
    assert!(launch.next(Trouble::Network, false, None).is_some());
    std::thread::sleep(UNIT * 46);
    assert!(launch.next(Trouble::Network, false, None).is_none());
}

#[tokio::test(flavor = "multi_thread")]
async fn short_answer_is_repeated_for_works_only() {
    let shop = Shop::with(10, 500);
    shop.refuse.store(1, Ordering::SeqCst);
    let url = shop.open().await;
    let lone = send(client().get(&url)).await.unwrap().unwrap();
    assert_eq!(lone.status().as_u16(), 503);
    shop.refuse.store(2, Ordering::SeqCst);
    let body = testing::run(Spec::new(Kind::Mod, "ответ"), async move {
        send(client().get(&url)).await?.map_err(|e| e.to_string())?.bytes().await.map_err(|e| e.to_string())
    });
    assert_eq!(body.await.unwrap(), shop.data);
    assert!(online::check().await);
}

#[tokio::test(flavor = "multi_thread")]
async fn half_ready_pack_is_found_again_and_moves_in_whole() {
    let root = std::env::temp_dir().join(format!("bm-stage-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let mod_path = |s: &PackStage| s.dir().join("mods").join("a.jar");
    let first = PackStage::open_in(&root, "modrinth:x:1").unwrap();
    crate::launcher::whole_file::write(&mod_path(&first), b"jar").unwrap();
    std::fs::write(first.zip(), b"zip").unwrap();
    drop(first);
    let again = PackStage::open_in(&root, "modrinth:x:1").unwrap();
    let sha1 = format!("{:x}", Sha1::digest(b"jar"));
    assert!(PackStage::has(&mod_path(&again), &sha1).await);
    assert!(!PackStage::has(&mod_path(&again), &"1".repeat(40)).await);
    let game = root.join("game");
    std::fs::create_dir_all(&game).unwrap();
    again.move_to(&game).unwrap();
    assert_eq!(std::fs::read(game.join("mods").join("a.jar")).unwrap(), b"jar");
    assert_eq!(std::fs::read_dir(&root).unwrap().count(), 1);
    let _ = std::fs::remove_dir_all(root);
}
