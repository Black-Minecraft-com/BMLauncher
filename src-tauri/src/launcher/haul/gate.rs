use std::sync::{Mutex, MutexGuard};
use std::time::{Duration, Instant};

use tokio::sync::Notify;

pub const DOWNLOADS: u32 = 16;
pub const DOWNLOADS_MOST: u32 = 32;
pub const WRITES: u32 = 16;
pub const WRITES_MOST: u32 = 50;
pub const SPEED_MOST: u32 = 200;
const SLICE: Duration = Duration::from_millis(500);

struct Room {
    limit: u32,
    busy: u32,
}

pub(crate) struct Gate {
    room: Mutex<Room>,
    bell: Notify,
}

pub(crate) struct Pass<'a>(&'a Gate);

struct Flow {
    per_second: u64,
    free_at: Option<Instant>,
}

pub(crate) static DOWNLOAD: Gate = Gate::new(DOWNLOADS);
pub(crate) static WRITE: Gate = Gate::new(WRITES);
static FLOW: Mutex<Flow> = Mutex::new(Flow { per_second: 0, free_at: None });

impl Gate {
    pub(crate) const fn new(limit: u32) -> Self {
        Self { room: Mutex::new(Room { limit, busy: 0 }), bell: Notify::const_new() }
    }

    fn room(&self) -> MutexGuard<'_, Room> {
        self.room.lock().unwrap_or_else(|e| e.into_inner())
    }

    pub(crate) fn resize(&self, limit: u32) {
        self.room().limit = limit.max(1);
        self.bell.notify_waiters();
    }

    fn step_in(&self) -> bool {
        let mut room = self.room();
        let free = room.busy < room.limit;
        if free {
            room.busy += 1;
        }
        free
    }

    pub(crate) async fn enter(&self) -> Pass<'_> {
        loop {
            let mut bell = std::pin::pin!(self.bell.notified());
            bell.as_mut().enable();
            if self.step_in() {
                return Pass(self);
            }
            bell.await;
        }
    }
}

impl Drop for Pass<'_> {
    fn drop(&mut self) {
        self.0.room().busy -= 1;
        self.0.bell.notify_waiters();
    }
}

impl Flow {
    fn take(&mut self, bytes: u64, now: Instant) -> Duration {
        if self.per_second == 0 {
            self.free_at = None;
            return Duration::ZERO;
        }
        let from = self.free_at.filter(|t| *t > now).unwrap_or(now);
        let until = from + Duration::from_secs_f64(bytes as f64 / self.per_second as f64);
        self.free_at = Some(until);
        until - now
    }
}

pub(crate) async fn pace(bytes: u64) {
    let mut left = FLOW.lock().unwrap_or_else(|e| e.into_inner()).take(bytes, Instant::now());
    while !left.is_zero() {
        let nap = left.min(SLICE);
        tokio::time::sleep(nap).await;
        left -= nap;
        if FLOW.lock().unwrap_or_else(|e| e.into_inner()).per_second == 0 {
            return;
        }
    }
}

pub(crate) fn set_limits(downloads: u32, writes: u32, megabytes_per_second: u32) {
    DOWNLOAD.resize(downloads.clamp(1, DOWNLOADS_MOST));
    WRITE.resize(writes.clamp(1, WRITES_MOST));
    let mut flow = FLOW.lock().unwrap_or_else(|e| e.into_inner());
    flow.per_second = u64::from(megabytes_per_second.min(SPEED_MOST)) * 1024 * 1024;
    flow.free_at = None;
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicU32, Ordering};

    #[tokio::test]
    async fn no_more_than_the_limit_get_in_and_a_new_limit_works_at_once() {
        let gate = Arc::new(Gate::new(2));
        let (inside, most) = (Arc::new(AtomicU32::new(0)), Arc::new(AtomicU32::new(0)));
        let run = |count: usize| {
            let (gate, inside, most) = (gate.clone(), inside.clone(), most.clone());
            async move {
                let crowd = (0..count).map(|_| {
                    let (gate, inside, most) = (gate.clone(), inside.clone(), most.clone());
                    tokio::spawn(async move {
                        let _pass = gate.enter().await;
                        most.fetch_max(inside.fetch_add(1, Ordering::SeqCst) + 1, Ordering::SeqCst);
                        tokio::time::sleep(Duration::from_millis(5)).await;
                        inside.fetch_sub(1, Ordering::SeqCst);
                    })
                });
                for guest in crowd.collect::<Vec<_>>() {
                    guest.await.unwrap();
                }
            }
        };
        run(12).await;
        assert_eq!(most.load(Ordering::SeqCst), 2);
        gate.resize(5);
        run(20).await;
        assert_eq!(most.load(Ordering::SeqCst), 5);
        assert_eq!(gate.room().busy, 0);
    }

    #[tokio::test]
    async fn a_guest_who_left_the_queue_takes_no_place() {
        let gate = Gate::new(1);
        let first = gate.enter().await;
        assert!(tokio::time::timeout(Duration::from_millis(10), gate.enter()).await.is_err());
        drop(first);
        assert!(tokio::time::timeout(Duration::from_millis(50), gate.enter()).await.is_ok());
    }

    #[test]
    fn speed_is_shared_by_everyone() {
        let now = Instant::now();
        let mut flow = Flow { per_second: 1000, free_at: None };
        assert_eq!(flow.take(500, now).as_millis(), 500);
        assert_eq!(flow.take(500, now).as_millis(), 1000);
        let later = now + Duration::from_secs(10);
        assert_eq!(flow.take(1000, later).as_millis(), 1000);
        flow.per_second = 0;
        assert_eq!(flow.take(1 << 30, later), Duration::ZERO);
    }
}
