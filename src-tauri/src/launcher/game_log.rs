use std::collections::{HashMap, VecDeque};
use std::io::{BufRead, BufReader, Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;
use std::time::{Duration, UNIX_EPOCH};

use flate2::read::GzDecoder;
use serde::Serialize;

use crate::launcher::instances;
use crate::launcher::net;
use crate::launcher::paths;

const LIVE_CAP: usize = 50_000;
const KEEP_SESSIONS: usize = 6;
const POLL_MAX_LINES: usize = 20_000;
const FILE_MAX_BYTES: u64 = 48 << 20;
const FILE_MAX_LINES: usize = 150_000;
const MAX_LINE_CHARS: usize = 8_000;
const MAX_FILES: usize = 80;
const MCLOGS_MAX_LINES: usize = 25_000;
const MCLOGS_HEAD: usize = 10_000;
const MCLOGS_TAIL: usize = 14_900;

pub const PLAIN: u8 = 0;
pub const DEBUG: u8 = 1;
pub const INFO: u8 = 2;
pub const WARN: u8 = 3;
pub const ERROR: u8 = 4;
pub const FATAL: u8 = 5;
pub const LAUNCHER: u8 = 6;

struct Session {
    id: u64,
    pid: u32,
    first: u64,
    lines: VecDeque<(u8, String)>,
    running: bool,
    last_level: u8,
    touched: u64,
}

impl Session {
    fn next(&self) -> u64 {
        self.first + self.lines.len() as u64
    }

    fn add(&mut self, level: u8, text: String) {
        if self.lines.len() >= LIVE_CAP {
            self.lines.pop_front();
            self.first += 1;
        }
        self.lines.push_back((level, text));
    }
}

static SESSIONS: Mutex<Option<HashMap<String, Session>>> = Mutex::new(None);
static NEXT_ID: AtomicU64 = AtomicU64::new(1);

fn with_sessions<T>(f: impl FnOnce(&mut HashMap<String, Session>) -> T) -> Option<T> {
    let mut g = SESSIONS.lock().ok()?;
    Some(f(g.get_or_insert_with(HashMap::new)))
}

#[derive(Clone)]
pub struct GameLog {
    row: String,
    id: u64,
}

pub fn begin(row_id: &str, pid: u32) -> GameLog {
    let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
    with_sessions(|all| {
        if all.len() >= KEEP_SESSIONS && !all.contains_key(row_id) {
            let oldest = all
                .iter()
                .filter(|(_, s)| !s.running)
                .min_by_key(|(_, s)| s.touched)
                .map(|(k, _)| k.clone());
            if let Some(k) = oldest {
                all.remove(&k);
            }
        }
        all.insert(
            row_id.to_string(),
            Session { id, pid, first: 0, lines: VecDeque::new(), running: true, last_level: PLAIN, touched: id },
        );
    });
    GameLog { row: row_id.to_string(), id }
}

impl GameLog {
    pub fn push(&self, line: &str, stderr: bool) {
        with_sessions(|all| {
            let Some(s) = all.get_mut(&self.row).filter(|s| s.id == self.id) else {
                return;
            };
            let level = classify(line, s.last_level, stderr);
            s.last_level = level;
            s.add(level, clip(line));
        });
    }
}

pub fn finish(row_id: &str, pid: u32, note: &str) {
    with_sessions(|all| {
        if let Some(s) = all.get_mut(row_id).filter(|s| s.pid == pid) {
            s.add(LAUNCHER, note.to_string());
            s.running = false;
        }
    });
}

pub fn read_lines(source: impl Read, mut each: impl FnMut(&str)) {
    let mut reader = BufReader::with_capacity(64 * 1024, source);
    let mut buf = Vec::with_capacity(512);
    loop {
        buf.clear();
        match reader.read_until(b'\n', &mut buf) {
            Ok(0) | Err(_) => break,
            Ok(_) => {}
        }
        while matches!(buf.last(), Some(b'\n' | b'\r')) {
            buf.pop();
        }
        let text = String::from_utf8_lossy(&buf);
        if text.contains('\u{1b}') {
            each(&strip_ansi(&text));
        } else {
            each(&text);
        }
    }
}

fn strip_ansi(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars().peekable();
    while let Some(c) = chars.next() {
        if c != '\u{1b}' {
            out.push(c);
            continue;
        }
        if chars.peek() == Some(&'[') {
            chars.next();
            for c in chars.by_ref() {
                if ('@'..='~').contains(&c) {
                    break;
                }
            }
        }
    }
    out
}

fn clip(line: &str) -> String {
    if line.len() <= MAX_LINE_CHARS {
        return line.to_string();
    }
    let mut end = MAX_LINE_CHARS;
    while !line.is_char_boundary(end) {
        end -= 1;
    }
    format!("{}…", &line[..end])
}

fn level_word(w: &str) -> Option<u8> {
    Some(match w {
        "TRACE" | "DEBUG" | "FINE" | "FINER" | "FINEST" | "CONFIG" => DEBUG,
        "INFO" => INFO,
        "WARN" | "WARNING" => WARN,
        "ERROR" | "SEVERE" => ERROR,
        "FATAL" => FATAL,
        _ => return None,
    })
}

fn header_level(line: &str) -> Option<u8> {
    let head = &line.as_bytes()[..line.len().min(200)];
    for (i, &b) in head.iter().enumerate() {
        if b != b']' && b != b':' {
            continue;
        }
        let start = head[..i]
            .iter()
            .rposition(|&c| matches!(c, b'/' | b'[' | b' '))
            .map(|p| p + 1)
            .unwrap_or(0);
        if i - start < 4 || i - start > 7 {
            continue;
        }
        if b == b':' && start != 0 {
            continue;
        }
        if let Some(l) = std::str::from_utf8(&head[start..i]).ok().and_then(level_word) {
            return Some(l);
        }
    }
    None
}

fn looks_like_throwable(t: &str) -> bool {
    let name = t.split([':', ' ']).next().unwrap_or("");
    name.contains('.')
        && (name.ends_with("Exception") || name.ends_with("Error") || name.ends_with("Throwable"))
        && name.chars().all(|c| c.is_alphanumeric() || matches!(c, '.' | '$' | '_'))
}

pub fn classify(line: &str, prev: u8, stderr: bool) -> u8 {
    if let Some(l) = header_level(line) {
        return l;
    }
    let t = line.trim_start();
    if t.is_empty() {
        return prev;
    }
    let indented = line.starts_with([' ', '\t']);
    if t.starts_with("at ") || t.starts_with("Caused by:") || t.starts_with("Suppressed:") || (t.starts_with("...") && t.ends_with("more")) {
        return if prev >= WARN { prev } else { ERROR };
    }
    if t.starts_with("Exception in thread") || looks_like_throwable(t) {
        return if prev == FATAL { FATAL } else { ERROR };
    }
    if t.starts_with("---- Minecraft Crash Report") {
        return FATAL;
    }
    if indented && prev != PLAIN {
        return prev;
    }
    if stderr && prev >= WARN {
        return prev;
    }
    PLAIN
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LogChunk {
    pub session: Option<u64>,
    pub first: u64,
    pub next: u64,
    pub text: String,
    pub levels: String,
    pub running: bool,
}

fn pack<'a>(lines: impl Iterator<Item = &'a (u8, String)>) -> (String, String) {
    let mut text = String::new();
    let mut levels = String::new();
    for (i, (l, s)) in lines.enumerate() {
        if i > 0 {
            text.push('\n');
        }
        text.push_str(s);
        levels.push((b'0' + *l) as char);
    }
    (text, levels)
}

pub fn poll(row_id: &str, session: Option<u64>, after: u64) -> LogChunk {
    with_sessions(|all| {
        let Some(s) = all.get_mut(row_id) else {
            return None;
        };
        s.touched = NEXT_ID.load(Ordering::Relaxed);
        let from = if session == Some(s.id) { after.clamp(s.first, s.next()) } else { s.first };
        let skip = (from - s.first) as usize;
        let take = s.lines.len().saturating_sub(skip).min(POLL_MAX_LINES);
        let (text, levels) = pack(s.lines.range(skip..skip + take));
        Some(LogChunk {
            session: Some(s.id),
            first: from,
            next: from + take as u64,
            text,
            levels,
            running: s.running,
        })
    })
    .flatten()
    .unwrap_or(LogChunk { session: None, first: 0, next: 0, text: String::new(), levels: String::new(), running: false })
}

pub fn clear(row_id: &str) {
    with_sessions(|all| {
        if let Some(s) = all.get_mut(row_id) {
            s.first = s.next();
            s.lines.clear();
        }
    });
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LogFile {
    pub rel: String,
    pub size: u64,
    pub modified: Option<i64>,
    pub crash: bool,
}

fn modified_secs(meta: &std::fs::Metadata) -> Option<i64> {
    meta.modified().ok()?.duration_since(UNIX_EPOCH).ok().map(|d| d.as_secs() as i64)
}

fn is_log_name(name: &str) -> bool {
    let n = name.to_ascii_lowercase();
    n.ends_with(".log") || n.ends_with(".log.gz") || n.ends_with(".txt")
}

pub fn files(row_id: &str) -> Result<Vec<LogFile>, String> {
    let mut out = Vec::new();
    for (folder, crash) in [("logs", false), ("crash-reports", true)] {
        let Ok(dir) = instances::browse_target_path(row_id, Some(folder)) else {
            continue;
        };
        let Ok(entries) = std::fs::read_dir(&dir) else {
            continue;
        };
        for e in entries.flatten() {
            let Ok(meta) = e.metadata() else {
                continue;
            };
            let name = e.file_name().to_string_lossy().to_string();
            if !meta.is_file() || !is_log_name(&name) {
                continue;
            }
            out.push(LogFile { rel: format!("{folder}/{name}"), size: meta.len(), modified: modified_secs(&meta), crash });
        }
    }
    out.sort_by(|a, b| b.modified.cmp(&a.modified));
    out.truncate(MAX_FILES);
    Ok(out)
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LogDoc {
    pub text: String,
    pub levels: String,
    pub cut: bool,
}

fn read_capped(path: &Path) -> Result<(String, bool), String> {
    let mut f = std::fs::File::open(path).map_err(|e| e.to_string())?;
    let gz = path.to_string_lossy().to_ascii_lowercase().ends_with(".gz");
    let mut bytes = Vec::new();
    let mut cut = false;
    if gz {
        GzDecoder::new(f).take(FILE_MAX_BYTES * 4).read_to_end(&mut bytes).map_err(|e| e.to_string())?;
        if bytes.len() as u64 > FILE_MAX_BYTES {
            bytes.drain(..bytes.len() - FILE_MAX_BYTES as usize);
            cut = true;
        }
    } else {
        let len = f.metadata().map(|m| m.len()).unwrap_or(0);
        if len > FILE_MAX_BYTES {
            f.seek(SeekFrom::Start(len - FILE_MAX_BYTES)).map_err(|e| e.to_string())?;
            cut = true;
        }
        f.take(FILE_MAX_BYTES).read_to_end(&mut bytes).map_err(|e| e.to_string())?;
    }
    if cut {
        if let Some(p) = bytes.iter().position(|&b| b == b'\n') {
            bytes.drain(..=p);
        }
    }
    Ok((String::from_utf8_lossy(&bytes).into_owned(), cut))
}

fn doc_from_text(text: &str, mut cut: bool) -> LogDoc {
    let mut lines: Vec<&str> = text.lines().collect();
    if lines.len() > FILE_MAX_LINES {
        lines.drain(..lines.len() - FILE_MAX_LINES);
        cut = true;
    }
    let mut prev = PLAIN;
    let parsed: Vec<(u8, String)> = lines
        .iter()
        .map(|l| {
            let clean = if l.contains('\u{1b}') { strip_ansi(l) } else { l.to_string() };
            prev = classify(&clean, prev, false);
            (prev, clip(&clean))
        })
        .collect();
    let (text, levels) = pack(parsed.iter());
    LogDoc { text, levels, cut }
}

fn safe_rel(rel: &str) -> Result<&str, String> {
    let rel = rel.trim().trim_start_matches(['/', '\\']);
    let ok_dir = rel.starts_with("logs/") || rel.starts_with("crash-reports/");
    let name = rel.rsplit('/').next().unwrap_or("");
    if !ok_dir || rel.contains("..") || rel.contains('\\') || !is_log_name(name) {
        return Err("Этот файл не лог".into());
    }
    Ok(rel)
}

pub fn file_path(row_id: &str, rel: &str) -> Result<PathBuf, String> {
    instances::browse_target_path(row_id, Some(safe_rel(rel)?))
}

pub fn read_file(row_id: &str, rel: &str) -> Result<LogDoc, String> {
    let path = file_path(row_id, rel)?;
    let (text, cut) = read_capped(&path)?;
    Ok(doc_from_text(&text, cut))
}

pub fn read_launcher() -> Result<LogDoc, String> {
    let path = paths::launcher_latest_log_path()?;
    if !path.is_file() {
        return Ok(LogDoc { text: String::new(), levels: String::new(), cut: false });
    }
    let (text, cut) = read_capped(&path)?;
    Ok(doc_from_text(&text, cut))
}

fn mask_after(text: &mut String, marker: &str, end: char, with: &str) {
    let mut from = 0;
    while let Some(p) = text[from..].find(marker) {
        let start = from + p + marker.len();
        let stop = text[start..].find(end).map(|e| start + e).unwrap_or(text.len());
        text.replace_range(start..stop, with);
        from = start + with.len();
    }
}

fn mask_token_arg(text: &mut String, flag: &str) {
    let mut from = 0;
    while let Some(p) = text[from..].find(flag) {
        let start = from + p + flag.len();
        let rest = &text[start..];
        let gap = rest.len() - rest.trim_start_matches([' ', ',', '=']).len();
        let begin = start + gap;
        let stop = text[begin..].find([' ', ',', ']', '\n', '"']).map(|e| begin + e).unwrap_or(text.len());
        text.replace_range(begin..stop, "<TOKEN>");
        from = begin + "<TOKEN>".len();
    }
}

fn home_variants() -> Vec<(String, String)> {
    let Some(home) = dirs::home_dir() else {
        return Vec::new();
    };
    let home = home.to_string_lossy().trim_end_matches(['\\', '/']).to_string();
    let Some(cut) = home.rfind(['\\', '/']) else {
        return Vec::new();
    };
    let user = &home[cut + 1..];
    if user.len() < 2 {
        return Vec::new();
    }
    let masked = format!("{}{}", &home[..cut + 1], "********");
    let mut out = vec![(home.clone(), masked.clone())];
    if home.contains('\\') {
        out.push((home.replace('\\', "/"), masked.replace('\\', "/")));
        out.push((home.replace('\\', "\\\\"), masked.replace('\\', "\\\\")));
    }
    out
}

pub fn anonymize(text: &str) -> String {
    let mut out = text.to_string();
    for (from, to) in home_variants() {
        if from.is_ascii() {
            out = replace_ignore_ascii_case(&out, &from, &to);
        } else {
            out = out.replace(&from, &to);
        }
    }
    mask_after(&mut out, "(Session ID is ", ')', "<SESSION_TOKEN>");
    mask_token_arg(&mut out, "--accessToken");
    mask_token_arg(&mut out, "--xuid");
    crate::launcher::log_mask::mask(&out)
}

pub(crate) fn replace_ignore_ascii_case(hay: &str, needle: &str, with: &str) -> String {
    let lower = hay.to_ascii_lowercase();
    let n = needle.to_ascii_lowercase();
    let mut out = String::with_capacity(hay.len());
    let mut last = 0;
    for (i, _) in lower.match_indices(&n) {
        out.push_str(&hay[last..i]);
        out.push_str(with);
        last = i + n.len();
    }
    out.push_str(&hay[last..]);
    out
}

fn fit_mclogs(text: String) -> String {
    let lines: Vec<&str> = text.lines().collect();
    if lines.len() <= MCLOGS_MAX_LINES {
        return text;
    }
    let skipped = lines.len() - MCLOGS_HEAD - MCLOGS_TAIL;
    let mut out = lines[..MCLOGS_HEAD].join("\n");
    out.push_str(&format!(
        "\n\n------------------------------------------------------------\n Log truncated: {skipped} lines in the middle were left out\n to fit mclo.gs limits.\n------------------------------------------------------------\n\n"
    ));
    out.push_str(&lines[lines.len() - MCLOGS_TAIL..].join("\n"));
    out
}

const USER_AGENT: &str = concat!("bm-launcher/", env!("CARGO_PKG_VERSION"));

fn client() -> Result<reqwest::Client, String> {
    net::client_builder_as(crate::launcher::net::Service::Logs, USER_AGENT)?
        .timeout(Duration::from_secs(60))
        .build()
        .map_err(|e| e.to_string())
}

fn upload_error(service: &str, e: impl std::fmt::Display) -> String {
    format!("Не получилось отправить лог на {service}: {e}")
}

pub async fn upload(service: &str, text: &str) -> Result<String, String> {
    if text.trim().is_empty() {
        return Err("Лог пустой — отправлять нечего".into());
    }
    let body = crate::launcher::hidden_accounts::mask(anonymize(text));
    let c = client()?;
    match service {
        "mclogs" => {
            let resp = c
                .post("https://api.mclo.gs/1/log")
                .json(&serde_json::json!({ "content": fit_mclogs(body) }))
                .send()
                .await
                .map_err(|e| upload_error("mclo.gs", e))?;
            let v: serde_json::Value = resp.json().await.map_err(|e| upload_error("mclo.gs", e))?;
            if v["success"].as_bool() == Some(true) {
                if let Some(url) = v["url"].as_str() {
                    return Ok(url.to_string());
                }
            }
            Err(upload_error("mclo.gs", v["error"].as_str().unwrap_or("сервис не вернул ссылку")))
        }
        "hastebin" => {
            let resp = c
                .post("https://hst.sh/documents")
                .header("Content-Type", "text/plain; charset=utf-8")
                .body(body)
                .send()
                .await
                .map_err(|e| upload_error("hst.sh", e))?;
            let v: serde_json::Value = resp.json().await.map_err(|e| upload_error("hst.sh", e))?;
            match v["key"].as_str() {
                Some(key) if !key.is_empty() => Ok(format!("https://hst.sh/{key}")),
                _ => Err(upload_error("hst.sh", v["message"].as_str().unwrap_or("сервис не вернул ссылку"))),
            }
        }
        "pastegg" => {
            let expires = (chrono::Utc::now() + chrono::Duration::days(100)).to_rfc3339_opts(chrono::SecondsFormat::Secs, true);
            let resp = c
                .post("https://api.paste.gg/v1/pastes")
                .json(&serde_json::json!({
                    "expires": expires,
                    "files": [{ "name": "log.txt", "content": { "format": "text", "value": body } }]
                }))
                .send()
                .await
                .map_err(|e| upload_error("paste.gg", e))?;
            let v: serde_json::Value = resp.json().await.map_err(|e| upload_error("paste.gg", e))?;
            match (v["status"].as_str(), v["result"]["id"].as_str()) {
                (Some("success"), Some(id)) => Ok(format!("https://paste.gg/p/anonymous/{id}")),
                _ => Err(upload_error(
                    "paste.gg",
                    v["message"].as_str().or(v["error"].as_str()).unwrap_or("сервис не вернул ссылку"),
                )),
            }
        }
        _ => Err("Неизвестный сервис".into()),
    }
}

#[tauri::command]
pub fn game_log_poll(row_id: String, session: Option<u64>, after: u64) -> LogChunk {
    poll(row_id.trim(), session, after)
}

#[tauri::command]
pub fn game_log_clear(row_id: String) {
    clear(row_id.trim());
}

#[tauri::command]
pub fn game_log_files(row_id: String) -> Result<Vec<LogFile>, String> {
    files(row_id.trim())
}

#[tauri::command]
pub async fn game_log_read(row_id: String, rel: String) -> Result<LogDoc, String> {
    tokio::task::spawn_blocking(move || read_file(row_id.trim(), &rel)).await.map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn launcher_log_read() -> Result<LogDoc, String> {
    tokio::task::spawn_blocking(read_launcher).await.map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn log_upload(service: String, text: String) -> Result<String, String> {
    let url = upload(&service, &text).await?;
    crate::launcher::launcher_log::append_line(&format!("Лог отправлен: {url}"));
    Ok(url)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn levels_from_common_headers() {
        assert_eq!(classify("[12:00:01] [Render thread/INFO]: Setting user: x", PLAIN, false), INFO);
        assert_eq!(classify("[12:00:01] [main/WARN] [mixin/]: Reference map", PLAIN, false), WARN);
        assert_eq!(classify("[11Dec2026 12:00:01.123] [main/ERROR] [net.Foo/]: boom", PLAIN, false), ERROR);
        assert_eq!(classify("[12:00:01 INFO]: old style", PLAIN, false), INFO);
        assert_eq!(classify("[12:00:01] [Server thread/FATAL]: dead", PLAIN, false), FATAL);
        assert_eq!(classify("[main] DEBUG some.Logger - x", PLAIN, false), PLAIN);
    }

    #[test]
    fn stack_traces_follow_the_error() {
        assert_eq!(classify("java.lang.NullPointerException: x", INFO, true), ERROR);
        assert_eq!(classify("\tat net.minecraft.Foo.bar(Foo.java:1)", ERROR, true), ERROR);
        assert_eq!(classify("\tat net.minecraft.Foo.bar(Foo.java:1)", WARN, false), WARN);
        assert_eq!(classify("Caused by: java.io.IOException", ERROR, false), ERROR);
        assert_eq!(classify("\t... 12 more", ERROR, false), ERROR);
        assert_eq!(classify("plain text", ERROR, false), PLAIN);
    }

    #[test]
    fn ansi_is_stripped() {
        assert_eq!(strip_ansi("\u{1b}[32mgreen\u{1b}[0m text"), "green text");
    }

    #[test]
    fn tokens_are_masked() {
        let s = anonymize("(Session ID is token:abc:def) --accessToken eyJhbGc rest");
        assert!(s.contains("(Session ID is <SESSION_TOKEN>)"));
        assert!(s.contains("--accessToken <TOKEN> rest"));
    }

    #[test]
    fn rel_paths_are_checked() {
        assert!(safe_rel("logs/latest.log").is_ok());
        assert!(safe_rel("crash-reports/crash-1.txt").is_ok());
        assert!(safe_rel("logs/../options.txt").is_err());
        assert!(safe_rel("mods/a.jar").is_err());
    }

    #[test]
    fn live_session_polls_in_order() {
        let log = begin("test-row", 1);
        for i in 0..5 {
            log.push(&format!("[t] [main/INFO]: {i}"), false);
        }
        let a = poll("test-row", None, 0);
        assert_eq!(a.levels, "22222");
        assert_eq!(a.next, 5);
        log.push("[t] [main/WARN]: w", false);
        let b = poll("test-row", a.session, a.next);
        assert_eq!(b.text, "[t] [main/WARN]: w");
        finish("test-row", 1, "bye");
        let c = poll("test-row", a.session, b.next);
        assert!(!c.running);
        assert_eq!(c.levels, "6");
    }
}
