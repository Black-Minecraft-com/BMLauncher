use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use crate::launcher::content;
use crate::launcher::content_scan::ContentFile;

pub(super) struct DownloadCache;

static DOWNLOADS: Mutex<Vec<(String, Arc<Vec<u8>>)>> = Mutex::new(Vec::new());

impl DownloadCache {
    const MAX_ENTRIES: usize = 6;
    const MAX_BYTES: usize = 160 * 1024 * 1024;

    pub(super) fn get(sha1: &str) -> Option<Arc<Vec<u8>>> {
        if sha1.is_empty() {
            return None;
        }
        let guard = DOWNLOADS.lock().ok()?;
        guard.iter().find(|(k, _)| k.eq_ignore_ascii_case(sha1)).map(|(_, v)| v.clone())
    }

    pub(super) fn put(sha1: &str, bytes: Arc<Vec<u8>>) {
        if sha1.is_empty() {
            return;
        }
        let Ok(mut guard) = DOWNLOADS.lock() else {
            return;
        };
        guard.retain(|(k, _)| !k.eq_ignore_ascii_case(sha1));
        guard.push((sha1.to_lowercase(), bytes));
        while guard.len() > Self::MAX_ENTRIES || guard.iter().map(|(_, b)| b.len()).sum::<usize>() > Self::MAX_BYTES {
            if guard.len() <= 1 {
                break;
            }
            guard.remove(0);
        }
    }
}

pub(super) struct FileSwap<'a> {
    pub(super) game_dir: &'a Path,
    pub(super) file: &'a ContentFile,
}

impl FileSwap<'_> {
    fn backup_dir(&self) -> PathBuf {
        self.game_dir.join(".blau").join("update-backup")
    }

    pub(super) fn apply(&self, new_name: &str, bytes: &[u8]) -> Result<String, String> {
        let new_name = content::safe_file_name(new_name)?;
        let target_name = if self.file.enabled { new_name.to_string() } else { format!("{new_name}.disabled") };
        let dir = self.game_dir.join(self.file.folder());
        let old = dir.join(self.file.file_name());
        let dest = dir.join(&target_name);
        let tmp = dir.join(format!("{target_name}.blau-part"));
        let backup_dir = self.backup_dir();
        fs::create_dir_all(&backup_dir).map_err(|e| e.to_string())?;
        let old_backup = backup_dir.join(self.file.file_name());
        let dest_backup = backup_dir.join(format!("{target_name}.replaced"));

        fs::write(&tmp, bytes).map_err(|e| e.to_string())?;
        let _ = fs::remove_file(&old_backup);
        if let Err(e) = fs::rename(&old, &old_backup) {
            let _ = fs::remove_file(&tmp);
            return Err(friendly_io(e));
        }
        let mut moved_dest = false;
        if dest != old && dest.exists() {
            let _ = fs::remove_file(&dest_backup);
            if let Err(e) = fs::rename(&dest, &dest_backup) {
                let _ = fs::rename(&old_backup, &old);
                let _ = fs::remove_file(&tmp);
                return Err(friendly_io(e));
            }
            moved_dest = true;
        }
        if let Err(e) = fs::rename(&tmp, &dest) {
            if moved_dest {
                let _ = fs::rename(&dest_backup, &dest);
            }
            let _ = fs::rename(&old_backup, &old);
            let _ = fs::remove_file(&tmp);
            return Err(friendly_io(e));
        }
        let _ = fs::remove_file(&old_backup);
        if moved_dest {
            let _ = fs::remove_file(&dest_backup);
        }
        Ok(target_name)
    }
}

fn friendly_io(e: std::io::Error) -> String {
    if e.kind() == std::io::ErrorKind::PermissionDenied || e.raw_os_error() == Some(32) {
        "Файл занят — закрой игру и попробуй ещё раз".into()
    } else {
        e.to_string()
    }
}
