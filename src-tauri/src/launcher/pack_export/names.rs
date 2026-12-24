use std::path::{Path, PathBuf};

const RESERVED: &[&str] = &[
    "CON", "PRN", "AUX", "NUL", "COM1", "COM2", "COM3", "COM4", "COM5", "COM6", "COM7", "COM8", "COM9", "LPT1", "LPT2",
    "LPT3", "LPT4", "LPT5", "LPT6", "LPT7", "LPT8", "LPT9",
];
const MAX_STEM: usize = 80;

pub fn file_stem(raw: &str, fallback: &str) -> String {
    let cleaned: String = raw
        .chars()
        .map(|c| match c {
            '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*' => '_',
            c if c.is_control() => '_',
            c => c,
        })
        .collect();
    let mut stem: String = cleaned.trim().chars().take(MAX_STEM).collect();
    stem = stem.trim().trim_end_matches(['.', ' ']).to_string();
    if stem.chars().all(|c| c == '_' || c == '.') {
        stem = fallback.to_string();
    }
    let head = stem.split('.').next().unwrap_or_default().trim().to_ascii_uppercase();
    if RESERVED.contains(&head.as_str()) {
        stem = format!("_{stem}");
    }
    stem
}

pub fn unique_path(dir: &Path, stem: &str, ext: Option<&str>) -> PathBuf {
    let build = |n: u32| {
        let base = if n < 2 { stem.to_string() } else { format!("{stem} ({n})") };
        match ext {
            Some(e) => dir.join(format!("{base}.{e}")),
            None => dir.join(base),
        }
    };
    (1..1000)
        .map(build)
        .find(|p| !p.exists() && !part_path(p).exists())
        .unwrap_or_else(|| build(chrono::Utc::now().timestamp() as u32))
}

pub fn part_path(p: &Path) -> PathBuf {
    let mut s = p.as_os_str().to_os_string();
    s.push(".part");
    PathBuf::from(s)
}

pub fn output_dir() -> Result<PathBuf, String> {
    let dir = dirs::download_dir()
        .or_else(dirs::desktop_dir)
        .or_else(dirs::home_dir)
        .ok_or("Не нашёл, куда сохранить выгрузку")?;
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    Ok(dir)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strips_forbidden_characters() {
        assert_eq!(file_stem("Мир: начало?", "pack"), "Мир_ начало_");
        assert_eq!(file_stem("  ...  ", "pack"), "pack");
        assert_eq!(file_stem("con", "pack"), "_con");
        assert_eq!(file_stem("a/b\\c", "pack"), "a_b_c");
        assert_eq!(file_stem("Сборка.", "pack"), "Сборка");
    }
}
