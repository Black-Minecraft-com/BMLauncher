use std::sync::Arc;
use std::time::Duration;

use super::context::{current, or_cancel};
use super::job::Job;

pub(crate) struct Loading(Option<Arc<Job>>);

impl Drop for Loading {
    fn drop(&mut self) {
        if let Some(j) = &self.0 {
            j.load_ends();
        }
    }
}

pub(crate) fn loading() -> Loading {
    let job = current();
    if let Some(j) = &job {
        j.load_begins();
    }
    Loading(job)
}

pub(crate) async fn unpaused() -> Result<(), String> {
    match current() {
        Some(job) => or_cancel(job.until_resumed()).await,
        None => Ok(()),
    }
}

pub(crate) async fn until_paused() {
    match current() {
        Some(job) => job.until_paused().await,
        None => std::future::pending().await,
    }
}

pub(crate) async fn nap(pause: Duration) -> Result<(), String> {
    or_cancel(async {
        tokio::select! {
            _ = until_paused() => {}
            _ = tokio::time::sleep(pause) => {}
        }
    })
    .await
}
