use std::path::{Path, PathBuf};

use super::super::archive::measure;
use super::super::transfer::{LocalFile, Meter};
use super::{Fault, RemoteFile, APP_FOLDER, GONE, PART, SPOILED};

pub struct Folder {
    dir: PathBuf,
}

impl Folder {
    pub async fn open(path: &str) -> Result<Self, Fault> {
        let base = PathBuf::from(path.trim());
        if path.trim().is_empty() || !base.is_absolute() || !base.is_dir() {
            return Err("Папка для копий недоступна — проверь, подключён ли диск".into());
        }
        let dir = base.join(APP_FOLDER);
        tokio::fs::create_dir_all(&dir).await.map_err(|e| Fault::Text(format!("Не получилось записать в папку для копий: {e}")))?;
        Ok(Self { dir })
    }

    pub async fn list(&mut self) -> Result<Vec<RemoteFile>, Fault> {
        let mut out = Vec::new();
        let mut rd = tokio::fs::read_dir(&self.dir).await.map_err(|e| e.to_string())?;
        while let Some(e) = rd.next_entry().await.map_err(|e| e.to_string())? {
            let Ok(meta) = e.metadata().await else { continue };
            if meta.is_file() {
                let name = e.file_name().to_string_lossy().to_string();
                out.push(RemoteFile { id: name.clone(), name, size: meta.len() });
            }
        }
        Ok(out)
    }

    pub async fn put(&mut self, name: &str, file: &LocalFile, meter: &Meter) -> Result<(), Fault> {
        let part = self.dir.join(format!("{name}{PART}"));
        let sent = self.write(&part, file, meter).await;
        if sent.is_err() {
            let _ = tokio::fs::remove_file(&part).await;
            return sent;
        }
        tokio::fs::rename(&part, self.dir.join(name)).await.map_err(|e| Fault::net(&e))
    }

    async fn write(&self, part: &Path, file: &LocalFile, meter: &Meter) -> Result<(), Fault> {
        let mut src = tokio::fs::File::open(&file.path).await.map_err(|e| e.to_string())?;
        let mut dst = tokio::fs::File::create(part).await.map_err(|e| Fault::Text(format!("Не получилось записать в папку для копий: {e}")))?;
        meter.pump(&mut src, &mut dst).await?;
        dst.sync_all().await.map_err(|e| Fault::net(&e))?;
        drop(dst);
        let path = part.to_path_buf();
        let got = tokio::task::spawn_blocking(move || measure(&path)).await.map_err(|e| e.to_string())??;
        if got.sha256 == file.sha256 { Ok(()) } else { Err(SPOILED.into()) }
    }

    pub async fn get(&mut self, id: &str, dest: &Path, meter: &Meter) -> Result<(), Fault> {
        let mut src = tokio::fs::File::open(self.dir.join(id)).await.map_err(|_| Fault::from(GONE))?;
        let mut dst = tokio::fs::File::create(dest).await.map_err(|e| e.to_string())?;
        meter.pump(&mut src, &mut dst).await
    }

    pub async fn delete(&mut self, id: &str) -> Result<(), Fault> {
        tokio::fs::remove_file(self.dir.join(id)).await.map_err(|e| Fault::net(&e))
    }
}
