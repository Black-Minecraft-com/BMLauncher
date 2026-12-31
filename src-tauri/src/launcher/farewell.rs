use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use crate::launcher::{discord, launcher_log};

const PATIENCE: Duration = Duration::from_secs(8);

static HURRIED: AtomicBool = AtomicBool::new(false);
static RESTARTING: AtomicBool = AtomicBool::new(false);

pub fn restarting() {
    RESTARTING.store(true, Ordering::SeqCst);
}

pub fn staying() {
    RESTARTING.store(false, Ordering::SeqCst);
}

pub fn leaving() -> bool {
    RESTARTING.load(Ordering::SeqCst) || HURRIED.load(Ordering::SeqCst)
}

fn ends_for_good() -> bool {
    !RESTARTING.load(Ordering::SeqCst)
}

pub fn hurry() {
    if !ends_for_good() || HURRIED.swap(true, Ordering::SeqCst) {
        return;
    }
    std::thread::spawn(|| {
        std::thread::sleep(PATIENCE);
        if ends_for_good() {
            launcher_log::append_line("Окно: выход застрял, закрываю лаунчер принудительно");
            end_now();
        }
    });
}

pub fn finish() {
    launcher_log::append_line("Окно: лаунчер закрывается");
    discord::leave();
}

#[cfg(windows)]
fn end_now() {
    use windows_sys::Win32::System::Threading::{GetCurrentProcess, TerminateProcess};
    unsafe {
        TerminateProcess(GetCurrentProcess(), 0);
    }
}

#[cfg(not(windows))]
fn end_now() {
    std::process::exit(0);
}

#[cfg(test)]
mod tests {
    use super::*;

    const INSIDE: &str = "BM_FAREWELL_TEST";

    #[test]
    fn the_process_really_ends() {
        if std::env::var_os(INSIDE).is_some() {
            end_now();
            std::thread::sleep(Duration::from_secs(30));
            std::process::exit(7);
        }
        let done = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "launcher::farewell::tests::the_process_really_ends"])
            .env(INSIDE, "1")
            .output()
            .unwrap();
        assert_eq!(done.status.code(), Some(0));
        assert!(!String::from_utf8_lossy(&done.stdout).contains("test result"));
    }
}
