use base64::engine::general_purpose::STANDARD;
use base64::Engine;

use crate::launcher::{paths, shell_open, whole_file};

const PNG: &[u8] = b"\x89PNG\r\n\x1a\n";

fn stem(kind: &str, name: &str) -> String {
    let clean: String = name
        .chars()
        .map(|c| if c.is_control() || r#"<>:"/\|?*"#.contains(c) { '_' } else { c })
        .take(60)
        .collect();
    let clean = clean.trim_matches(|c: char| c == '.' || c.is_whitespace());
    if clean.is_empty() {
        kind.into()
    } else {
        format!("{kind} {clean}")
    }
}

pub fn decode(png_base64: &str) -> Result<Vec<u8>, String> {
    let bytes = STANDARD.decode(png_base64).map_err(|e| e.to_string())?;
    if !bytes.starts_with(PNG) {
        return Err("Это не картинка PNG".into());
    }
    Ok(bytes)
}

pub fn keep(bytes: &[u8], kind: &str, name: &str) -> Result<String, String> {
    keep_file(bytes, dirs::picture_dir(), kind, name, "png")
}

pub fn keep_file(bytes: &[u8], place: Option<std::path::PathBuf>, kind: &str, name: &str, tail: &str) -> Result<String, String> {
    let dir = place
        .or_else(dirs::download_dir)
        .or_else(dirs::home_dir)
        .ok_or("Не нашёл, куда сохранить файл")?
        .join("BM Launcher");
    let stem = stem(kind, name);
    let dest = (1..10_000)
        .map(|n| dir.join(if n == 1 { format!("{stem}.{tail}") } else { format!("{stem} {n}.{tail}") }))
        .find(|p| !p.exists())
        .ok_or("Не нашёл свободное имя для файла")?;
    whole_file::write(&dest, bytes)?;
    shell_open::reveal_file(&dest)?;
    Ok(paths::path_for_display(&dest))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_are_safe() {
        assert_eq!(stem("banner", "Мой: флаг/1"), "banner Мой_ флаг_1");
        assert_eq!(stem("skin", "b0bOb0"), "skin b0bOb0");
        assert_eq!(stem("skin", " .. "), "skin");
    }

    #[test]
    fn only_png_is_kept() {
        assert!(decode("AAAA").is_err());
        assert!(decode("iVBORw0KGgo=").is_ok());
    }
}
