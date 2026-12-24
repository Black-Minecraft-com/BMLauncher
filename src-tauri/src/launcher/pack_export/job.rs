use std::sync::atomic::{AtomicBool, Ordering};

static RUNNING: AtomicBool = AtomicBool::new(false);
static CANCEL: AtomicBool = AtomicBool::new(false);

pub const CANCELLED: &str = "Отменено";

pub struct ExportJob;

impl ExportJob {
    pub fn start() -> Result<Self, String> {
        RUNNING
            .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
            .map_err(|_| "Выгрузка уже идёт — подожди, пока закончится".to_string())?;
        CANCEL.store(false, Ordering::SeqCst);
        Ok(Self)
    }

    pub fn request_cancel() {
        if RUNNING.load(Ordering::SeqCst) {
            CANCEL.store(true, Ordering::SeqCst);
        }
    }

    pub fn check() -> Result<(), String> {
        if CANCEL.load(Ordering::SeqCst) || crate::launcher::jobs::cancelled() {
            Err(CANCELLED.into())
        } else {
            Ok(())
        }
    }
}

impl Drop for ExportJob {
    fn drop(&mut self) {
        CANCEL.store(false, Ordering::SeqCst);
        RUNNING.store(false, Ordering::SeqCst);
    }
}
