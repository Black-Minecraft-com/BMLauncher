use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use tokio::sync::{Mutex as Gate, OwnedMutexGuard};

use super::context::{current, or_cancel};
use super::job::Job;
use super::registry;

const ROW_WORKS: &str = "В эту сборку сейчас ставятся файлы — подожди или отмени загрузку";

static GATES: Mutex<Option<HashMap<String, Arc<Gate<()>>>>> = Mutex::new(None);

pub(crate) fn row_key(row_id: &str) -> String {
    format!("row:{row_id}")
}

pub(crate) fn version_key(version_id: &str) -> String {
    format!("version:{version_id}")
}

fn gate(key: &str) -> Arc<Gate<()>> {
    let mut g = GATES.lock().unwrap_or_else(|p| p.into_inner());
    g.get_or_insert_default().entry(key.to_string()).or_default().clone()
}

fn busy(key: &str) -> bool {
    !current().is_some_and(|j| j.holds(key)) && gate(key).try_lock().is_err()
}

pub(crate) fn row_free(row_id: &str) -> Result<(), String> {
    if busy(&row_key(row_id)) {
        return Err(ROW_WORKS.into());
    }
    Ok(())
}

pub(crate) fn version_free(version_id: &str) -> Result<(), String> {
    if busy(&version_key(version_id)) {
        return Err(ROW_WORKS.into());
    }
    Ok(())
}

pub(crate) struct Hold {
    pub(crate) waited: bool,
    key: String,
    job: Option<Arc<Job>>,
    _gate: Option<OwnedMutexGuard<()>>,
}

impl Drop for Hold {
    fn drop(&mut self) {
        if let Some(j) = &self.job {
            j.gave_back(&self.key);
        }
    }
}

pub(crate) async fn hold(key: String) -> Result<Hold, String> {
    let job = current();
    if job.as_ref().is_some_and(|j| j.holds(&key)) {
        return Ok(Hold { waited: false, key, job: None, _gate: None });
    }
    let gate = gate(&key);
    let (guard, waited) = match gate.clone().try_lock_owned() {
        Ok(g) => (g, false),
        Err(_) => {
            if !key.starts_with("row:") {
                registry::wake_holder(&key);
            }
            if let Some(j) = &job {
                j.wait(true);
            }
            let got = or_cancel(gate.lock_owned()).await;
            if let Some(j) = &job {
                j.wait(false);
            }
            (got?, true)
        }
    };
    if let Some(j) = &job {
        j.took(&key);
    }
    Ok(Hold { waited, key, job, _gate: Some(guard) })
}
