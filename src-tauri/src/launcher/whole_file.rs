use std::path::{Path, PathBuf};

fn part_of(dest: &Path) -> PathBuf {
    let name = dest.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
    dest.with_file_name(format!("{name}.part"))
}

pub(crate) fn write(dest: &Path, bytes: &[u8]) -> Result<(), String> {
    if let Some(parent) = dest.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let part = part_of(dest);
    std::fs::write(&part, bytes).map_err(|e| e.to_string())?;
    std::fs::rename(&part, dest).map_err(|e| e.to_string())
}

pub(crate) fn copy(from: &Path, dest: &Path) -> Result<(), String> {
    let part = part_of(dest);
    std::fs::copy(from, &part).map_err(|e| e.to_string())?;
    std::fs::rename(&part, dest).map_err(|e| e.to_string())
}

pub(crate) async fn save(dest: &Path, bytes: &[u8]) -> Result<(), String> {
    let _pass = crate::launcher::haul::gate::WRITE.enter().await;
    if let Some(parent) = dest.parent() {
        tokio::fs::create_dir_all(parent).await.map_err(|e| e.to_string())?;
    }
    let part = part_of(dest);
    tokio::fs::write(&part, bytes).await.map_err(|e| e.to_string())?;
    tokio::fs::rename(&part, dest).await.map_err(|e| e.to_string())
}
