use std::path::{Path, PathBuf};

use tauri::AppHandle;

use super::folder_pick;
use super::paths;

const FOLDER: &str = "backdrop";
const LIMIT: u64 = 30 * 1024 * 1024;
const TOO_BIG: &str = "Картинка слишком большая, выбери до 30 МБ";
const NOT_PICTURE: &str = "Это не картинка: подойдут PNG, JPG, WebP и GIF";
const MOST: usize = 40;
const TOO_MANY: &str = "Фонов уже много, сначала удали лишние";

fn folder() -> Result<PathBuf, String> {
    Ok(paths::app_dir()?.join(FOLDER))
}

fn kind(bytes: &[u8]) -> Option<&'static str> {
    if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        Some("png")
    } else if bytes.starts_with(&[0xFF, 0xD8, 0xFF]) {
        Some("jpg")
    } else if bytes.len() > 12 && bytes.starts_with(b"RIFF") && &bytes[8..12] == b"WEBP" {
        Some("webp")
    } else if bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a") {
        Some("gif")
    } else {
        None
    }
}

fn mime(name: &str) -> Option<&'static str> {
    let (stem, ext) = name.split_once('.')?;
    if stem.is_empty() || !stem.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    match ext {
        "png" => Some("image/png"),
        "jpg" => Some("image/jpeg"),
        "webp" => Some("image/webp"),
        "gif" => Some("image/gif"),
        _ => None,
    }
}

fn list(dir: &Path) -> Vec<String> {
    let entries = std::fs::read_dir(dir).into_iter().flatten().flatten();
    let mut names: Vec<String> = entries.filter_map(|e| e.file_name().into_string().ok()).filter(|n| mime(n).is_some()).collect();
    names.sort_by_key(|n| n.split('.').next().and_then(|stamp| stamp.parse::<u64>().ok()));
    names
}

fn keep_all(from: &[PathBuf], dir: &Path, stamp: i64) -> Result<Vec<String>, String> {
    if list(dir).len() + from.len() > MOST {
        return Err(TOO_MANY.into());
    }
    let mut added = Vec::new();
    for (path, at) in from.iter().zip(stamp..) {
        match keep_copy(path, dir, at) {
            Ok(name) => added.push(name),
            Err(e) => {
                for name in added {
                    let _ = std::fs::remove_file(dir.join(name));
                }
                return Err(e);
            }
        }
    }
    Ok(added)
}

fn keep_copy(from: &Path, dir: &Path, stamp: i64) -> Result<String, String> {
    let size = std::fs::metadata(from).map_err(|e| format!("Картинка не открылась: {e}"))?.len();
    if size > LIMIT {
        return Err(TOO_BIG.into());
    }
    let bytes = std::fs::read(from).map_err(|e| format!("Картинка не открылась: {e}"))?;
    let name = format!("{stamp}.{}", kind(&bytes).ok_or(NOT_PICTURE)?);
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    std::fs::write(dir.join(&name), bytes).map_err(|e| format!("Картинка не сохранилась: {e}"))?;
    Ok(name)
}

pub fn serve(name: &str) -> Option<(Vec<u8>, &'static str)> {
    let mime = mime(name)?;
    std::fs::read(folder().ok()?.join(name)).ok().map(|bytes| (bytes, mime))
}

#[tauri::command]
pub async fn backdrop_list() -> Result<Vec<String>, String> {
    let dir = folder()?;
    tokio::task::spawn_blocking(move || list(&dir)).await.map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn backdrop_add(app: AppHandle, title: String) -> Result<Vec<String>, String> {
    let from = folder_pick::pick_pictures(&app, &title).await?;
    let dir = folder()?;
    let stamp = chrono::Utc::now().timestamp_millis();
    tokio::task::spawn_blocking(move || keep_all(&from, &dir, stamp)).await.map_err(|e| e.to_string())?
}

#[tauri::command]
pub fn backdrop_remove(name: String) -> Result<(), String> {
    mime(&name).ok_or(NOT_PICTURE)?;
    match std::fs::remove_file(folder()?.join(&name)) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(format!("Фон не удалился: {e}")),
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_picture_stays_and_only_pictures_are_taken() {
        let dir = std::env::temp_dir().join(format!("blau-backdrop-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let source = dir.join("photo.bin");
        std::fs::write(&source, b"\x89PNG\r\n\x1a\nrest").unwrap();
        assert_eq!(keep_copy(&source, &dir, 1).unwrap(), "1.png");
        std::fs::write(&source, [0xFF, 0xD8, 0xFF, 0xE0]).unwrap();
        assert_eq!(keep_copy(&source, &dir, 2).unwrap(), "2.jpg");
        std::fs::write(&source, b"GIF89a...").unwrap();
        assert_eq!(keep_copy(&source, &dir, 10).unwrap(), "10.gif");
        assert!(source.exists());
        std::fs::write(&source, b"MZ program").unwrap();
        assert!(keep_copy(&source, &dir, 3).is_err());
        assert_eq!(list(&dir), ["1.png", "2.jpg", "10.gif"]);
        let good = dir.join("good.bin");
        std::fs::write(&good, b"GIF89a...").unwrap();
        assert!(keep_all(&[good.clone(), source.clone()], &dir, 20).is_err());
        assert_eq!(keep_all(&[good.clone(), good], &dir, 30).unwrap(), ["30.gif", "31.gif"]);
        assert_eq!(list(&dir).len(), 5);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn strange_names_are_not_served() {
        for name in ["../accounts.json", "1.exe", "a.png", ".png", "1.png/../x", "1.2.png"] {
            assert!(mime(name).is_none(), "{name}");
        }
    }
}
