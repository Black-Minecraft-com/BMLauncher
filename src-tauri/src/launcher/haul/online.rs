use std::time::{Duration, Instant};

use futures_util::future::select_ok;
use tokio::sync::Mutex;

use crate::launcher::net::{self, Service};

const FRESH: Duration = Duration::from_secs(8);
const PATIENCE: Duration = Duration::from_secs(6);
const DOORS: [&str; 3] = ["https://piston-meta.mojang.com/", "https://playbm.app/", "https://api.modrinth.com/"];

static LAST: Mutex<Option<(Instant, bool)>> = Mutex::const_new(None);

#[cfg(test)]
pub(super) static TEST_ONLINE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);

pub(super) async fn check() -> bool {
    #[cfg(test)]
    return TEST_ONLINE.load(std::sync::atomic::Ordering::SeqCst);
    #[cfg(not(test))]
    ask().await
}

#[cfg_attr(test, allow(dead_code))]
async fn ask() -> bool {
    let mut last = LAST.lock().await;
    if let Some((_, known)) = last.filter(|(at, _)| at.elapsed() < FRESH) {
        return known;
    }
    let client = net::client_builder(Service::Minecraft).and_then(|b| b.timeout(PATIENCE).build().map_err(|e| e.to_string()));
    let online = match client {
        Ok(c) => select_ok(DOORS.map(|url| c.head(url).send())).await.is_ok(),
        Err(_) => false,
    };
    *last = Some((Instant::now(), online));
    online
}
