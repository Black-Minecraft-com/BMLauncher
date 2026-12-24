use std::io::Cursor;
use std::path::{Path, PathBuf};

use flate2::read::GzDecoder;
use sha2::{Digest, Sha256};
use zip::ZipArchive;

use crate::launcher::install_control;
use crate::launcher::paths;

use super::packages::Checksum;

pub(super) fn verify_checksum(data: &[u8], expected: &Checksum) -> Result<(), String> {
    let (got, want) = match expected {
        Checksum::Sha256(h) => (format!("{:x}", <Sha256 as Digest>::digest(data)), h),
        Checksum::Sha1(h) => (format!("{:x}", <sha1::Sha1 as sha1::Digest>::digest(data)), h),
    };
    if got != want.to_lowercase() {
        return Err("Контрольная сумма JRE не совпала".into());
    }
    Ok(())
}

pub(super) fn extract_zip(bytes: &[u8], out: &Path) -> Result<(), String> {
    let r = Cursor::new(bytes);
    let mut archive = ZipArchive::new(r).map_err(|e| e.to_string())?;
    for i in 0..archive.len() {
        let mut file = archive.by_index(i).map_err(|e| e.to_string())?;
        let Some(rel) = file.enclosed_name().map(|p| p.to_owned()) else {
            continue;
        };
        let target = out.join(rel);
        if file.is_dir() {
            std::fs::create_dir_all(&target).map_err(|e| e.to_string())?;
        } else {
            if let Some(p) = target.parent() {
                std::fs::create_dir_all(p).map_err(|e| e.to_string())?;
            }
            let mut outf = std::fs::File::create(&target).map_err(|e| e.to_string())?;
            std::io::copy(&mut file, &mut outf).map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}

pub(super) fn extract_tar_gz(bytes: &[u8], out: &Path) -> Result<(), String> {
    let c = Cursor::new(bytes);
    let dec = GzDecoder::new(c);
    let mut archive = tar::Archive::new(dec);
    archive.unpack(out).map_err(|e| e.to_string())
}

pub(super) fn discover_java_home(search_root: &Path) -> Result<PathBuf, String> {
    fn has_bin_java(dir: &Path) -> bool {
        dir.join("bin").join(paths::java_bin_filename()).is_file()
    }
    fn walk(dir: &Path, depth: u32) -> Option<PathBuf> {
        if has_bin_java(dir) {
            return Some(dir.to_path_buf());
        }
        if depth == 0 {
            return None;
        }
        let rd = std::fs::read_dir(dir).ok()?;
        for e in rd.flatten() {
            if e.file_type().map(|t| t.is_dir()).unwrap_or(false) {
                if let Some(found) = walk(&e.path(), depth - 1) {
                    return Some(found);
                }
            }
        }
        None
    }
    walk(search_root, 4).ok_or_else(|| "В архиве JRE не найден каталог с bin/java".into())
}

fn copy_dir_all(src: &Path, dst: &Path) -> Result<(), String> {
    std::fs::create_dir_all(dst).map_err(|e| e.to_string())?;
    for e in std::fs::read_dir(src).map_err(|e| e.to_string())? {
        let e = e.map_err(|e| e.to_string())?;
        let t = dst.join(e.file_name());
        if e.file_type().map_err(|e| e.to_string())?.is_dir() {
            copy_dir_all(&e.path(), &t)?;
        } else {
            std::fs::copy(e.path(), &t).map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}

pub(super) fn move_java_home(src: &Path, dst: &Path) -> Result<(), String> {
    if dst.exists() {
        install_control::java_idle(dst, "Замена Java")?;
        let name = dst.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
        let old = dst.with_file_name(format!("{name}.old-{}", rand::random::<u32>()));
        std::fs::rename(dst, &old).map_err(|e| format!("Не получилось заменить Java: {e}"))?;
        let _ = std::fs::remove_dir_all(&old);
    }
    if std::fs::rename(src, dst).is_ok() {
        return Ok(());
    }
    copy_dir_all(src, dst)?;
    std::fs::remove_dir_all(src).map_err(|e| e.to_string())?;
    Ok(())
}
