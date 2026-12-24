use std::fs::{self, File};
use std::io::{BufWriter, Write};
use std::path::{Path, PathBuf};

use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipWriter};

use super::names;

const STORED_EXT: &[&str] = &["jar", "zip", "png", "jpg", "jpeg", "ogg", "gz", "mrpack"];

pub trait ExportSink {
    fn add_bytes(&mut self, name: &str, data: &[u8]) -> Result<(), String>;
    fn add_file(&mut self, name: &str, src: &Path) -> Result<bool, String>;
    fn add_executable(&mut self, name: &str, data: &[u8]) -> Result<(), String> {
        self.add_bytes(name, data)
    }
    fn finish(self: Box<Self>) -> Result<PathBuf, String>;
}

fn write_error(e: impl std::fmt::Display) -> String {
    format!("Не получилось записать выгрузку: {e}")
}

pub struct ZipSink {
    writer: Option<ZipWriter<BufWriter<File>>>,
    part: PathBuf,
    dest: PathBuf,
}

impl ZipSink {
    pub fn create(dest: PathBuf) -> Result<Self, String> {
        let part = names::part_path(&dest);
        let file = File::create(&part).map_err(write_error)?;
        Ok(Self { writer: Some(ZipWriter::new(BufWriter::new(file))), part, dest })
    }

    fn options(name: &str, size: u64) -> SimpleFileOptions {
        let ext = name.rsplit('.').next().unwrap_or_default().to_ascii_lowercase();
        let method = if STORED_EXT.contains(&ext.as_str()) { CompressionMethod::Stored } else { CompressionMethod::Deflated };
        SimpleFileOptions::default().compression_method(method).large_file(size >= u32::MAX as u64)
    }

    fn writer(&mut self) -> Result<&mut ZipWriter<BufWriter<File>>, String> {
        self.writer.as_mut().ok_or_else(|| write_error("архив уже закрыт"))
    }
}

impl ExportSink for ZipSink {
    fn add_bytes(&mut self, name: &str, data: &[u8]) -> Result<(), String> {
        let opts = Self::options(name, data.len() as u64);
        let w = self.writer()?;
        w.start_file(name, opts).map_err(write_error)?;
        w.write_all(data).map_err(write_error)
    }

    fn add_executable(&mut self, name: &str, data: &[u8]) -> Result<(), String> {
        let opts = Self::options(name, data.len() as u64).system(zip::System::Unix).unix_permissions(0o755);
        let w = self.writer()?;
        w.start_file(name, opts).map_err(write_error)?;
        w.write_all(data).map_err(write_error)
    }

    fn add_file(&mut self, name: &str, src: &Path) -> Result<bool, String> {
        let Ok(mut input) = File::open(src) else { return Ok(false) };
        let size = input.metadata().map(|m| m.len()).unwrap_or(0);
        let opts = Self::options(name, size);
        let w = self.writer()?;
        w.start_file(name, opts).map_err(write_error)?;
        std::io::copy(&mut input, w).map_err(write_error)?;
        Ok(true)
    }

    fn finish(mut self: Box<Self>) -> Result<PathBuf, String> {
        let writer = self.writer.take().ok_or_else(|| write_error("архив уже закрыт"))?;
        let mut inner = writer.finish().map_err(write_error)?;
        inner.flush().map_err(write_error)?;
        drop(inner);
        fs::rename(&self.part, &self.dest).map_err(write_error)?;
        Ok(self.dest.clone())
    }
}

impl Drop for ZipSink {
    fn drop(&mut self) {
        if self.part.exists() {
            self.writer.take();
            let _ = fs::remove_file(&self.part);
        }
    }
}

pub struct FolderSink {
    part: PathBuf,
    dest: PathBuf,
    done: bool,
}

impl FolderSink {
    pub fn create(dest: PathBuf) -> Result<Self, String> {
        let part = names::part_path(&dest);
        fs::create_dir_all(&part).map_err(write_error)?;
        Ok(Self { part, dest, done: false })
    }

    fn target(&self, name: &str) -> Result<PathBuf, String> {
        let parts = super::scan::clean_segments(name).ok_or_else(|| write_error(name))?;
        let path = parts.iter().fold(self.part.clone(), |acc, p| acc.join(p));
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(write_error)?;
        }
        Ok(path)
    }
}

impl ExportSink for FolderSink {
    fn add_bytes(&mut self, name: &str, data: &[u8]) -> Result<(), String> {
        let path = self.target(name)?;
        fs::write(path, data).map_err(write_error)
    }

    fn add_executable(&mut self, name: &str, data: &[u8]) -> Result<(), String> {
        let path = self.target(name)?;
        fs::write(&path, data).map_err(write_error)?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).map_err(write_error)?;
        }
        Ok(())
    }

    fn add_file(&mut self, name: &str, src: &Path) -> Result<bool, String> {
        let path = self.target(name)?;
        match fs::copy(src, &path) {
            Ok(_) => Ok(true),
            Err(_) if fs::metadata(src).is_err() => Ok(false),
            Err(e) => Err(write_error(e)),
        }
    }

    fn finish(mut self: Box<Self>) -> Result<PathBuf, String> {
        fs::rename(&self.part, &self.dest).map_err(write_error)?;
        self.done = true;
        Ok(self.dest.clone())
    }
}

impl Drop for FolderSink {
    fn drop(&mut self) {
        if !self.done && self.part.is_dir() {
            let _ = fs::remove_dir_all(&self.part);
        }
    }
}
