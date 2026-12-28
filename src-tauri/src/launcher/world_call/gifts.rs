use std::io::SeekFrom;
use std::path::{Path, PathBuf};
use std::time::Duration;

use iroh::endpoint::{Connection, SendStream};
use iroh::{Endpoint, EndpointAddr};
use serde::{Deserialize, Serialize};
use tokio::io::{AsyncReadExt, AsyncSeekExt, AsyncWriteExt};

use crate::launcher::jobs;
use crate::launcher::launcher_log;
use crate::launcher::pack_export::hashes::FileHashes;

use super::wire;

pub const ALPN: &[u8] = b"bmlauncher/mods/1";
pub const MAX_SIZE: u64 = 1024 * 1024 * 1024;
const ASK_LIMIT: usize = 512;
const CHUNK: usize = 64 * 1024;
const TRIES: u32 = 6;
const PAUSE: Duration = if cfg!(test) { Duration::from_millis(10) } else { Duration::from_secs(2) };
const QUIET: Duration = Duration::from_secs(30);
const STALE: Duration = Duration::from_secs(3 * 24 * 60 * 60);

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Gift {
    pub file: String,
    pub sha1: String,
    pub size: u64,
}

#[derive(Serialize, Deserialize)]
struct Want {
    sha1: String,
    from: u64,
}

#[derive(Serialize, Deserialize)]
enum Answer {
    Take,
    No,
}

pub fn lies_in(mods: &Path, gift: &Gift) -> bool {
    let path = mods.join(&gift.file);
    path.metadata().is_ok_and(|m| m.is_file() && m.len() == gift.size) && FileHashes::of_file(&path).is_ok_and(|h| h.sha1.eq_ignore_ascii_case(&gift.sha1))
}

async fn pour(path: &Path, from: u64, size: u64, to: &mut SendStream, allowed: impl Fn() -> bool) -> Result<(), String> {
    let mut file = tokio::fs::File::open(path).await.map_err(|e| e.to_string())?;
    file.seek(SeekFrom::Start(from)).await.map_err(|e| e.to_string())?;
    let mut body = file.take(size - from);
    let mut chunk = vec![0u8; CHUNK];
    loop {
        let n = body.read(&mut chunk).await.map_err(|e| e.to_string())?;
        if n == 0 {
            return Ok(());
        }
        if !allowed() {
            return Err("друга больше нет в мире".into());
        }
        to.write_all(&chunk[..n]).await.map_err(|e| e.to_string())?;
    }
}

pub async fn hand_out(connection: Connection, find: impl Fn(&str) -> Option<(PathBuf, Gift)>) {
    while let Ok((mut send, mut recv)) = connection.accept_bi().await {
        let Ok(Ok(want)) = tokio::time::timeout(QUIET, wire::receive::<Want>(&mut recv, ASK_LIMIT)).await else { continue };
        let found = find(&want.sha1).filter(|(_, gift)| want.from < gift.size);
        let answer = if found.is_some() { Answer::Take } else { Answer::No };
        if wire::send(&mut send, &answer).await.is_err() {
            continue;
        }
        if let Some((path, gift)) = found {
            match pour(&path, want.from, gift.size, &mut send, || find(&gift.sha1).is_some()).await {
                Ok(()) => launcher_log::append_line(&format!("Мир для друзей: передал другу мод {}", gift.file)),
                Err(e) => {
                    launcher_log::append_line(&format!("Мир для друзей: мод {} не ушёл — {e}", gift.file));
                    let _ = send.reset(1u32.into());
                    continue;
                }
            }
        }
        let _ = send.finish();
    }
}

pub struct Basket {
    dir: PathBuf,
}

impl Basket {
    pub fn new() -> Result<Self, String> {
        Self::at(std::env::temp_dir().join("bm-friend-mods"))
    }

    pub fn at(dir: PathBuf) -> Result<Self, String> {
        std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        for old in std::fs::read_dir(&dir).into_iter().flatten().flatten() {
            let stale = old.metadata().and_then(|m| m.modified()).is_ok_and(|at| at.elapsed().is_ok_and(|age| age > STALE));
            if stale && old.path().extension().is_some_and(|e| e == "part") {
                let _ = std::fs::remove_file(old.path());
            }
        }
        Ok(Self { dir })
    }

    pub fn part(&self, gift: &Gift) -> PathBuf {
        self.dir.join(format!("{}.part", gift.sha1.to_lowercase()))
    }

    async fn right(path: PathBuf, gift: &Gift) -> Result<bool, String> {
        let sum = tokio::task::spawn_blocking(move || FileHashes::of_file(&path)).await.map_err(|e| e.to_string())?;
        Ok(sum.map_err(|e| e.to_string())?.sha1.eq_ignore_ascii_case(&gift.sha1))
    }

    pub async fn bring(&self, endpoint: &Endpoint, host: &EndpointAddr, gift: &Gift, tell: &(dyn Fn(u64) + Sync)) -> Result<(), String> {
        let part = self.part(gift);
        let mut last = String::new();
        for attempt in 0..TRIES {
            if attempt > 0 {
                jobs::or_cancel(tokio::time::sleep(PAUSE)).await?;
            }
            let have = part.metadata().map(|m| m.len()).unwrap_or(0);
            if have > gift.size {
                std::fs::remove_file(&part).map_err(|e| e.to_string())?;
            }
            if have != gift.size {
                if let Err(e) = jobs::or_cancel(self.pull(endpoint, host, gift, &part, tell)).await? {
                    last = e;
                    continue;
                }
            }
            if Self::right(part.clone(), gift).await? {
                return Ok(());
            }
            last = "файл дошёл повреждённым".into();
            std::fs::remove_file(&part).map_err(|e| e.to_string())?;
        }
        launcher_log::append_line(&format!("Мир друга: мод {} не дошёл — {last}", gift.file));
        Err("Моды от друга не дошли. Попробуй ещё раз, продолжу с того же места, или зайди без них".into())
    }

    async fn pull(&self, endpoint: &Endpoint, host: &EndpointAddr, gift: &Gift, part: &Path, tell: &(dyn Fn(u64) + Sync)) -> Result<(), String> {
        let quiet = |_| "друг замолчал".to_string();
        let connection = tokio::time::timeout(QUIET, endpoint.connect(host.clone(), ALPN)).await.map_err(quiet)?.map_err(|e| e.to_string())?;
        let mut have = part.metadata().map(|m| m.len()).unwrap_or(0);
        let (mut send, mut recv) = connection.open_bi().await.map_err(|e| e.to_string())?;
        wire::send(&mut send, &Want { sha1: gift.sha1.clone(), from: have }).await?;
        let _ = send.finish();
        let answer = tokio::time::timeout(QUIET, wire::receive::<Answer>(&mut recv, ASK_LIMIT)).await.map_err(quiet)??;
        if matches!(answer, Answer::No) {
            return Err("друг не отдал файл".into());
        }
        let mut file = tokio::fs::OpenOptions::new().create(true).append(true).open(part).await.map_err(|e| e.to_string())?;
        let mut chunk = vec![0u8; CHUNK];
        while have < gift.size {
            let room = CHUNK.min((gift.size - have) as usize);
            let got = tokio::time::timeout(QUIET, recv.read(&mut chunk[..room])).await.map_err(quiet)?.map_err(|e| e.to_string())?;
            let Some(n) = got else { break };
            file.write_all(&chunk[..n]).await.map_err(|e| e.to_string())?;
            have += n as u64;
            tell(have);
        }
        file.flush().await.map_err(|e| e.to_string())?;
        connection.close(0u32.into(), b"thanks");
        if have == gift.size { Ok(()) } else { Err("связь прервалась".into()) }
    }

    pub async fn put(&self, gift: &Gift, mods: &Path) -> Result<(), String> {
        std::fs::create_dir_all(mods).map_err(|e| e.to_string())?;
        let fresh = mods.join(format!("{}.part", gift.sha1.to_lowercase()));
        tokio::fs::copy(self.part(gift), &fresh).await.map_err(|e| format!("{}: {e}", gift.file))?;
        if !Self::right(fresh.clone(), gift).await? {
            let _ = std::fs::remove_file(&fresh);
            return Err(format!("{}: файл повреждён", gift.file));
        }
        std::fs::rename(&fresh, mods.join(&gift.file)).map_err(|e| format!("{}: {e}", gift.file))?;
        let _ = std::fs::remove_file(self.part(gift));
        Ok(())
    }
}
