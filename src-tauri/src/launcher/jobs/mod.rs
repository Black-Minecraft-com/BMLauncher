mod commands;
mod context;
mod history;
mod job;
mod journal;
mod locks;
mod registry;
mod pause;
mod task;
#[cfg(test)]
mod tests;
#[cfg(test)]
pub(crate) mod testing;
mod view;

pub use commands::{jobs_cancel, jobs_clear, jobs_list, jobs_pause, jobs_restore, jobs_resume, jobs_retry, launcher_close_as, launcher_leave, launcher_stay};
pub(crate) use context::{also, blocking, cancelled, carry, current, or_cancel, seal};
pub(crate) use job::Spec;
pub(crate) use locks::{Hold, hold, row_free, row_key, version_free, version_key};
pub(crate) use pause::{loading, nap, unpaused, until_paused};
pub(crate) use registry::{cancel_all, guarded, run, unfinished};
pub(crate) use task::Task;
pub(crate) use view::{Kind, Trouble};

pub(crate) const CANCELLED: &str = "Отменено";

pub(crate) fn unless_cancelled(error: String, what: &str) -> String {
    if error == CANCELLED { error } else { format!("{what}: {error}") }
}
