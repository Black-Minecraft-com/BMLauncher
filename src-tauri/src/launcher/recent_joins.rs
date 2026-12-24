use std::io::Read;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use serde::Serialize;

use crate::launcher::discord::server::{is_local, joined};
use crate::launcher::{instances, server_list};

const MAX_FILES: usize = 20;
const MAX_FILE_BYTES: u64 = 24 * 1024 * 1024;
const DEFAULT_PORT: u16 = 25565;

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct RecentJoin {
    pub name: String,
    pub address: String,
    pub at: u64,
    pub icon: Option<String>,
}

fn address(host: &str, port: u16) -> String {
    if port == DEFAULT_PORT { host.to_string() } else { format!("{host}:{port}") }
}

fn modified(path: &Path) -> u64 {
    std::fs::metadata(path)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map_or(0, |d| d.as_secs())
}

fn text(path: &Path) -> Option<String> {
    if std::fs::metadata(path).ok()?.len() > MAX_FILE_BYTES {
        return None;
    }
    let raw = std::fs::read(path).ok()?;
    let bytes = if path.extension().is_some_and(|e| e == "gz") {
        let mut out = Vec::new();
        flate2::read::GzDecoder::new(raw.as_slice()).take(MAX_FILE_BYTES * 4).read_to_end(&mut out).ok()?;
        out
    } else {
        raw
    };
    Some(String::from_utf8_lossy(&bytes).into_owned())
}

fn log_files(game_dir: &Path) -> Vec<(PathBuf, u64)> {
    let Ok(dir) = std::fs::read_dir(game_dir.join("logs")) else { return Vec::new() };
    let mut files: Vec<(PathBuf, u64)> = dir
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            let name = p.file_name().and_then(|n| n.to_str()).unwrap_or_default();
            p.is_file() && (name == "latest.log" || (name.ends_with(".log.gz") && !name.starts_with("debug")))
        })
        .map(|p| {
            let at = modified(&p);
            (p, at)
        })
        .collect();
    files.sort_by(|a, b| b.1.cmp(&a.1));
    files.truncate(MAX_FILES);
    files
}

fn last_joins(log: &str) -> Vec<(String, u16)> {
    let mut out: Vec<(String, u16)> = Vec::new();
    for line in log.lines().rev() {
        let Some((host, port)) = joined(line) else { continue };
        if is_local(&host) || out.iter().any(|(h, p)| h == &host && *p == port) {
            continue;
        }
        out.push((host, port));
    }
    out
}

pub fn recent(game_dir: &Path, limit: usize) -> Vec<RecentJoin> {
    let names = server_list::visible(game_dir);
    let icons = server_list::icons(game_dir);
    let mut out: Vec<RecentJoin> = Vec::new();
    for (path, at) in log_files(game_dir) {
        let Some(log) = text(&path) else { continue };
        for (host, port) in last_joins(&log) {
            let addr = address(&host, port);
            if out.iter().any(|j| server_list::same_server(&j.address, &addr)) {
                continue;
            }
            let name = names
                .iter()
                .find(|(_, ip)| server_list::same_server(ip, &addr))
                .map(|(n, _)| n.clone())
                .filter(|n| !n.trim().is_empty())
                .unwrap_or_else(|| addr.clone());
            let icon = icons
                .iter()
                .find(|(ip, _)| server_list::same_server(ip, &addr))
                .and_then(|(_, i)| i.as_ref())
                .map(|i| format!("data:image/png;base64,{i}"));
            out.push(RecentJoin { name, address: addr, at, icon });
            if out.len() >= limit {
                return out;
            }
        }
    }
    out
}

#[tauri::command]
pub async fn instance_recent_servers(row_id: String, limit: Option<usize>) -> Result<Vec<RecentJoin>, String> {
    let (_, game_dir) = instances::resolve_launch_target(&row_id)?;
    let limit = limit.unwrap_or(3).clamp(1, 10);
    tauri::async_runtime::spawn_blocking(move || recent(&game_dir, limit))
        .await
        .map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn newest_join_first_without_repeats_or_local() {
        let log = "[10:00:00] [Render thread/INFO]: Connecting to old.example.org, 25565\n\
                   [10:05:00] [Render thread/INFO]: Connecting to 192.168.0.5, 25565\n\
                   [10:10:00] [Render thread/INFO]: [CHAT] <Bob> Connecting to evil.example, 25565\n\
                   [10:20:00] [Render thread/INFO]: Connecting to play.example.org, 25570\n\
                   [10:30:00] [Render thread/INFO]: Connecting to old.example.org, 25565\n";
        assert_eq!(
            last_joins(log),
            vec![("old.example.org".to_string(), 25565), ("play.example.org".to_string(), 25570)]
        );
    }

    #[test]
    fn reads_servers_from_logs_with_names_from_the_list() {
        let dir = std::env::temp_dir().join(format!("bm-recent-joins-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("logs")).unwrap();
        std::fs::write(dir.join("logs").join("latest.log"), "[1] [Render thread/INFO]: Connecting to mc.example.org, 25565\n").unwrap();
        server_list::remember(&dir, "Мой сервер", "mc.example.org").unwrap();
        let got = recent(&dir, 3);
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(got.len(), 1);
        assert_eq!(got[0].name, "Мой сервер");
        assert_eq!(got[0].address, "mc.example.org");
    }

    #[test]
    fn nothing_without_logs() {
        assert!(recent(Path::new("Z:/definitely/missing"), 3).is_empty());
    }
}
