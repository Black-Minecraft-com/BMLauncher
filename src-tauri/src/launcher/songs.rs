use std::path::{Path, PathBuf};

use serde::Serialize;
use tauri::ipc::Response;
use tauri::AppHandle;

use super::folder_pick;
use super::paths;

const FOLDER: &str = "songs";
const KINDS: [&str; 5] = ["mp3", "ogg", "wav", "m4a", "flac"];
const LIMIT: u64 = 60 * 1024 * 1024;
const MOST: usize = 200;
const LONGEST: usize = 80;
const TOO_BIG: &str = "Песня слишком большая, выбери до 60 МБ";
const NOT_SONG: &str = "Это не песня: подойдут MP3, OGG, WAV, M4A и FLAC";
const TOO_MANY: &str = "Песен уже много, сначала удали лишние";

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct SongFile {
    file: String,
    title: String,
}

fn folder() -> Result<PathBuf, String> {
    Ok(paths::app_dir()?.join(FOLDER))
}

fn kind(head: &[u8]) -> Option<&'static str> {
    if head.starts_with(b"ID3") || (head.len() > 1 && head[0] == 0xFF && head[1] & 0xE0 == 0xE0 && head[1] & 0x06 != 0) {
        Some("mp3")
    } else if head.starts_with(b"OggS") {
        Some("ogg")
    } else if head.len() >= 12 && head.starts_with(b"RIFF") && &head[8..12] == b"WAVE" {
        Some("wav")
    } else if head.len() >= 8 && &head[4..8] == b"ftyp" {
        Some("m4a")
    } else if head.starts_with(b"fLaC") {
        Some("flac")
    } else {
        None
    }
}

fn read_name(file: &str) -> Option<SongFile> {
    if file.contains(['/', '\\', ':']) || file.contains("..") {
        return None;
    }
    let (stamp, rest) = file.split_once('-')?;
    let (title, ext) = rest.rsplit_once('.')?;
    let ours = !stamp.is_empty() && stamp.bytes().all(|b| b.is_ascii_digit()) && !title.is_empty() && KINDS.contains(&ext);
    ours.then(|| SongFile { file: file.to_string(), title: title.to_string() })
}

fn title_of(path: &Path) -> String {
    let stem = path.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
    let clean: String = stem.chars().map(|c| if c.is_control() || "/\\:*?\"<>|".contains(c) { ' ' } else { c }).collect();
    let clean = clean.replace("..", " ");
    let short: String = clean.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(LONGEST).collect();
    let short = short.trim_matches(['.', ' ']);
    if short.is_empty() { "music".into() } else { short.into() }
}

fn list(dir: &Path) -> Vec<SongFile> {
    let entries = std::fs::read_dir(dir).into_iter().flatten().flatten();
    let mut songs: Vec<SongFile> = entries.filter_map(|e| e.file_name().into_string().ok()).filter_map(|n| read_name(&n)).collect();
    songs.sort_by_key(|s| s.file.split('-').next().and_then(|stamp| stamp.parse::<u64>().ok()));
    songs
}

fn check(from: &Path) -> Result<&'static str, String> {
    use std::io::Read;
    let unread = |e: std::io::Error| format!("Песня не открылась: {e}");
    let file = std::fs::File::open(from).map_err(unread)?;
    if file.metadata().map_err(unread)?.len() > LIMIT {
        return Err(TOO_BIG.into());
    }
    let mut head = Vec::new();
    file.take(16).read_to_end(&mut head).map_err(unread)?;
    kind(&head).ok_or_else(|| NOT_SONG.into())
}

fn keep_all(from: &[PathBuf], dir: &Path, stamp: i64) -> Result<Vec<SongFile>, String> {
    if list(dir).len() + from.len() > MOST {
        return Err(TOO_MANY.into());
    }
    let kinds = from.iter().map(|p| check(p)).collect::<Result<Vec<_>, _>>()?;
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    for ((path, ext), at) in from.iter().zip(kinds).zip(stamp..) {
        let to = dir.join(format!("{at}-{}.{ext}", title_of(path)));
        if let Err(e) = std::fs::copy(path, &to) {
            let _ = std::fs::remove_file(&to);
            return Err(format!("Песня не сохранилась: {e}"));
        }
    }
    Ok(list(dir))
}

fn known(file: &str) -> Result<PathBuf, String> {
    read_name(file).ok_or(NOT_SONG)?;
    Ok(folder()?.join(file))
}

#[tauri::command]
pub async fn songs_list() -> Result<Vec<SongFile>, String> {
    let dir = folder()?;
    tokio::task::spawn_blocking(move || list(&dir)).await.map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn songs_add(app: AppHandle, title: String) -> Result<Vec<SongFile>, String> {
    let from = folder_pick::pick_songs(&app, &title, &KINDS).await?;
    let dir = folder()?;
    let stamp = chrono::Utc::now().timestamp_millis();
    tokio::task::spawn_blocking(move || keep_all(&from, &dir, stamp)).await.map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn songs_read(file: String) -> Result<Response, String> {
    let path = known(&file)?;
    let bytes = tokio::fs::read(path).await.map_err(|e| format!("Песня не открылась: {e}"))?;
    Ok(Response::new(bytes))
}

#[tauri::command]
pub fn songs_remove(file: String) -> Result<(), String> {
    match std::fs::remove_file(known(&file)?) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(format!("Песня не удалилась: {e}")),
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Scratch(PathBuf);

    impl Scratch {
        fn new(tag: &str) -> Self {
            let dir = std::env::temp_dir().join(format!("blau-songs-{tag}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).unwrap();
            Self(dir)
        }

        fn path(&self) -> &Path {
            &self.0
        }
    }

    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn keeps_songs_with_their_names_and_order() {
        let from = Scratch::new("from");
        let to = Scratch::new("to");
        let first = from.path().join("Моя песня - live.v2.MP3");
        let second = from.path().join("b.flac");
        std::fs::write(&first, b"ID3xxxxxxxx").unwrap();
        std::fs::write(&second, b"fLaCxxxx").unwrap();
        let songs = keep_all(&[first.clone(), second], to.path(), 1000).unwrap();
        assert_eq!(songs.iter().map(|s| s.title.as_str()).collect::<Vec<_>>(), ["Моя песня - live.v2", "b"]);
        assert!(songs[0].file.ends_with(".mp3"));
        assert!(first.exists(), "песня игрока остаётся на месте");
    }

    #[test]
    fn one_wrong_file_keeps_nothing() {
        let from = Scratch::new("bad-from");
        let to = Scratch::new("bad-to");
        let good = from.path().join("a.ogg");
        let bad = from.path().join("virus.mp3");
        std::fs::write(&good, b"OggSxxxx").unwrap();
        std::fs::write(&bad, b"MZ not a song").unwrap();
        assert_eq!(keep_all(&[good, bad], to.path(), 1).unwrap_err(), NOT_SONG);
        assert!(list(to.path()).is_empty());
    }

    #[test]
    fn names_never_lead_out_of_the_folder() {
        for bad in ["../1-a.mp3", "1-..\\a.mp3", "1-C:a.mp3", "a-b.mp3", "1-.mp3", "1-a.exe", "1-a/b.mp3", ""] {
            assert!(read_name(bad).is_none(), "{bad}");
        }
        assert_eq!(title_of(Path::new("...mp3")), "music");
        assert!(read_name(&format!("1-{}.mp3", title_of(Path::new("a..b<>.mp3")))).is_some());
    }
}
