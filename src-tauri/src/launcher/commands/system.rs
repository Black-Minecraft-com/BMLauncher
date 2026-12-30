const BYTES_IN_MB: u64 = 1024 * 1024;

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SystemMemory {
    total_mb: u64,
    free_mb: u64,
    os: &'static str,
}

#[tauri::command]
pub async fn system_gpus() -> Vec<crate::launcher::gpu_preference::GpuInfo> {
    tokio::task::spawn_blocking(crate::launcher::gpu_preference::list).await.unwrap_or_default()
}

#[tauri::command]
pub fn system_languages() -> Vec<String> {
    crate::launcher::system_language::wanted()
}

#[tauri::command]
pub fn system_memory() -> SystemMemory {
    match sysinfo::System::new() {
        Ok(mut sys) => {
            sys.refresh_memory();
            SystemMemory {
                total_mb: sys.total_memory() / BYTES_IN_MB,
                free_mb: sys.available_memory() / BYTES_IN_MB,
                os: std::env::consts::OS,
            }
        }
        Err(_) => SystemMemory { total_mb: 0, free_mb: 0, os: std::env::consts::OS },
    }
}

const MB_IN_GB: u64 = 1024;
const OS_RESERVE_MB: u64 = 3 * MB_IN_GB;
const LINUX_RESERVE_MB: u64 = MB_IN_GB + MB_IN_GB / 2;
const OTHER_APPS_SHARE: u64 = 4;
const MOST_RESERVE_SHARE: u64 = 2;
const HARD_CEILING_MB: u64 = 64 * MB_IN_GB;
const SMALLEST_CEILING_MB: u64 = MB_IN_GB;
const MEMORY_STEP_MB: u64 = 512;

fn memory_ceiling_mb(total_mb: u64, os: &str) -> Option<u64> {
    if total_mb == 0 {
        return None;
    }
    let installed = (total_mb + MB_IN_GB / 2) / MB_IN_GB * MB_IN_GB;
    let base = if os == "linux" { LINUX_RESERVE_MB } else { OS_RESERVE_MB };
    let reserve = base.max(installed / OTHER_APPS_SHARE).min(installed / MOST_RESERVE_SHARE);
    let room = (installed - reserve).min(HARD_CEILING_MB) / MEMORY_STEP_MB * MEMORY_STEP_MB;
    Some(room.max(SMALLEST_CEILING_MB))
}

pub(crate) fn capped_memory(mb: Option<u32>) -> Option<u32> {
    let mb = mb?;
    match memory_ceiling_mb(system_memory().total_mb, std::env::consts::OS) {
        Some(cap) => Some(mb.min(u32::try_from(cap).unwrap_or(u32::MAX))),
        None => Some(mb),
    }
}

#[cfg(test)]
mod system_memory_tests {
    #[test]
    fn ceiling_leaves_room_for_system_and_apps() {
        let gb = 1024;
        let windows = |total| super::memory_ceiling_mb(total, "windows");
        assert_eq!(windows(4 * gb - 100), Some(2 * gb));
        assert_eq!(windows(8 * gb - 200), Some(5 * gb));
        assert_eq!(windows(16 * gb - 300), Some(12 * gb));
        assert_eq!(windows(32 * gb - 120), Some(24 * gb));
        assert_eq!(windows(64 * gb), Some(48 * gb));
        assert_eq!(windows(256 * gb), Some(64 * gb));
        assert_eq!(windows(2 * gb), Some(gb));
        assert_eq!(windows(0), None);
        assert_eq!(super::memory_ceiling_mb(8 * gb, "macos"), Some(5 * gb));
        assert_eq!(super::memory_ceiling_mb(8 * gb, "linux"), Some(6 * gb));
        assert_eq!(super::memory_ceiling_mb(4 * gb, "linux"), Some(5 * gb / 2));
    }

    #[test]
    fn reports_real_memory() {
        let m = super::system_memory();
        assert!(m.total_mb > 0);
        assert!(m.free_mb <= m.total_mb);
    }
}
