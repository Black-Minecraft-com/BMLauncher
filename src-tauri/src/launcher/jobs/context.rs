use std::future::Future;
use std::sync::Arc;

use super::job::Job;
use super::CANCELLED;

tokio::task_local! {
    static CURRENT: Arc<Job>;
}

pub(crate) fn current() -> Option<Arc<Job>> {
    CURRENT.try_with(Arc::clone).ok()
}

pub(super) async fn within<F: Future>(job: Arc<Job>, work: F) -> F::Output {
    CURRENT.scope(job, work).await
}

pub(crate) fn carry<F: Future>(work: F) -> impl Future<Output = F::Output> {
    let job = current();
    async move {
        match job {
            Some(j) => CURRENT.scope(j, work).await,
            None => work.await,
        }
    }
}

pub(crate) async fn blocking<T: Send + 'static>(work: impl FnOnce() -> Result<T, String> + Send + 'static) -> Result<T, String> {
    let job = current();
    tokio::task::spawn_blocking(move || match job {
        Some(j) => CURRENT.sync_scope(j, work),
        None => work(),
    })
    .await
    .map_err(|e| e.to_string())?
}

pub(crate) fn cancelled() -> bool {
    current().is_some_and(|j| j.cancelled())
}

pub(crate) async fn or_cancel<F: Future>(work: F) -> Result<F::Output, String> {
    let Some(job) = current() else { return Ok(work.await) };
    tokio::select! {
        biased;
        _ = job.until_cancelled() => Err(CANCELLED.into()),
        out = work => Ok(out),
    }
}

pub(crate) fn also(name: &str) {
    if let Some(job) = current() {
        job.also(name);
    }
}

pub(crate) fn seal() -> Result<(), String> {
    current().map_or(Ok(()), |j| j.seal())
}
