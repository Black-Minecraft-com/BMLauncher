use std::path::{Path, PathBuf};

use serde_json::{json, Value};

use crate::launcher::{paths, whole_file};

const MOST_BYTES: usize = 24 * 1024 * 1024;

pub fn path(file: &str) -> Result<PathBuf, String> {
    Ok(paths::launcher_settings_dir()?.join(file))
}

pub fn load(path: &Path) -> Result<Value, String> {
    let bytes = match std::fs::read(path) {
        Ok(bytes) => bytes,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(json!([])),
        Err(e) => return Err(e.to_string()),
    };
    match serde_json::from_slice::<Value>(&bytes) {
        Ok(list) if list.is_array() => Ok(list),
        _ => {
            whole_file::copy(path, &path.with_extension("broken.json"))?;
            Ok(json!([]))
        }
    }
}

pub fn save(path: &Path, shelf: &Value) -> Result<(), String> {
    if !shelf.is_array() {
        return Err("Сохранённые работы должны быть списком".into());
    }
    let bytes = serde_json::to_vec(shelf).map_err(|e| e.to_string())?;
    if bytes.len() > MOST_BYTES {
        return Err("Слишком много сохранённых работ".into());
    }
    whole_file::write(path, &bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shelf_survives_a_broken_file() {
        let dir = std::env::temp_dir().join("bm-launcher-tests").join("banner-shelf");
        let _ = std::fs::remove_dir_all(&dir);
        let file = dir.join("banners.json");
        assert_eq!(load(&file).unwrap(), json!([]));
        save(&file, &json!([{ "name": "Дракон" }])).unwrap();
        assert_eq!(load(&file).unwrap()[0]["name"], "Дракон");
        assert!(save(&file, &json!({})).is_err());
        std::fs::write(&file, b"{oops").unwrap();
        assert_eq!(load(&file).unwrap(), json!([]));
        assert_eq!(std::fs::read(dir.join("banners.broken.json")).unwrap(), b"{oops");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
