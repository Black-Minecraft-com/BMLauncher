use std::future::Future;

use serde_json::Value;

use super::Spec;
use super::registry;

pub(crate) async fn run<T>(spec: Spec, work: impl Future<Output = Result<T, String>>) -> Result<T, String> {
    registry::run_here(spec, work).await
}

pub(crate) fn find(title: &str) -> Option<Value> {
    registry::list().into_iter().filter(|j| j.state.live()).find(|j| j.title == title).and_then(|j| serde_json::to_value(j).ok())
}

pub(crate) fn pause(id: u64, on: bool) -> bool {
    registry::pause(id, on)
}

pub(crate) fn cancel(id: u64) -> bool {
    registry::cancel(id)
}
