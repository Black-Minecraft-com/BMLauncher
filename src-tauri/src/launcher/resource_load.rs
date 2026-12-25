use std::fs;
use std::io::Read;
use std::path::Path;

const OPTIONS_FILE: &str = "options.txt";
const PACKS_DIR: &str = "resourcepacks";
const TEXTURE_DIRS: [&str; 2] = ["assets/minecraft/textures/block/", "assets/minecraft/textures/blocks/"];
const SAMPLE: usize = 64;
const PNG_HEADER: usize = 24;
const BYTES_IN_MB: u64 = 1024 * 1024;

#[derive(serde::Serialize, Default, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct PackLoad {
    pub resolution: u32,
    pub blind_size_mb: u64,
}

fn enabled_packs(game_dir: &Path) -> Vec<String> {
    let Ok(text) = fs::read_to_string(game_dir.join(OPTIONS_FILE)) else { return Vec::new() };
    let Some(raw) = text.lines().find_map(|l| l.strip_prefix("resourcePacks:")) else { return Vec::new() };
    let names: Vec<String> = serde_json::from_str(raw.trim()).unwrap_or_default();
    names
        .iter()
        .map(|n| n.strip_prefix("file/").unwrap_or(n).to_string())
        .filter(|n| !n.is_empty() && n != "." && n != ".." && !n.contains(['/', '\\', ':']))
        .collect()
}

fn png_width(header: &[u8]) -> Option<u32> {
    if header.len() < PNG_HEADER || !header.starts_with(b"\x89PNG") {
        return None;
    }
    Some(u32::from_be_bytes(header[16..20].try_into().ok()?))
}

fn header_of(reader: impl Read) -> Option<u32> {
    let mut header = Vec::with_capacity(PNG_HEADER);
    reader.take(PNG_HEADER as u64).read_to_end(&mut header).ok()?;
    png_width(&header)
}

fn is_block_texture(name: &str) -> bool {
    name.ends_with(".png") && TEXTURE_DIRS.iter().any(|d| name.starts_with(d))
}

fn zip_widths(path: &Path) -> Vec<u32> {
    let Ok(file) = fs::File::open(path) else { return Vec::new() };
    let Ok(mut zip) = zip::ZipArchive::new(file) else { return Vec::new() };
    let names: Vec<String> = zip
        .file_names()
        .filter_map(Result::ok)
        .filter(|n| is_block_texture(n))
        .take(SAMPLE)
        .map(|n| n.to_string())
        .collect();
    names.iter().filter_map(|n| zip.by_name(n).ok().and_then(header_of)).collect()
}

fn folder_widths(pack: &Path) -> Vec<u32> {
    TEXTURE_DIRS
        .iter()
        .filter_map(|d| fs::read_dir(pack.join(d)).ok())
        .flat_map(|entries| entries.filter_map(Result::ok))
        .filter(|e| e.file_name().to_string_lossy().ends_with(".png"))
        .take(SAMPLE)
        .filter_map(|e| fs::File::open(e.path()).ok().and_then(header_of))
        .collect()
}

fn size_of(path: &Path) -> u64 {
    let Ok(meta) = fs::symlink_metadata(path) else { return 0 };
    if meta.is_file() {
        return meta.len();
    }
    if !meta.is_dir() {
        return 0;
    }
    let Ok(entries) = fs::read_dir(path) else { return 0 };
    entries.filter_map(Result::ok).map(|e| size_of(&e.path())).sum()
}

fn median(mut widths: Vec<u32>) -> Option<u32> {
    widths.sort_unstable();
    widths.get(widths.len() / 2).copied()
}

pub fn heaviest(game_dir: &Path) -> Option<String> {
    let weight = |name: &String| {
        let pack = game_dir.join(PACKS_DIR).join(name);
        let widths = if pack.is_dir() { folder_widths(&pack) } else { zip_widths(&pack) };
        (widths.into_iter().max().unwrap_or(0), size_of(&pack))
    };
    enabled_packs(game_dir).into_iter().filter(|n| game_dir.join(PACKS_DIR).join(n).exists()).max_by_key(weight)
}

pub fn measure(game_dir: &Path) -> PackLoad {
    let mut load = PackLoad::default();
    let mut blind_bytes = 0;
    for name in enabled_packs(game_dir) {
        let pack = game_dir.join(PACKS_DIR).join(name);
        let widths = if pack.is_dir() {
            folder_widths(&pack)
        } else if pack.is_file() {
            zip_widths(&pack)
        } else {
            continue;
        };
        match median(widths) {
            Some(width) => load.resolution = load.resolution.max(width),
            None => blind_bytes += size_of(&pack),
        }
    }
    load.blind_size_mb = blind_bytes / BYTES_IN_MB;
    load
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn png(width: u32) -> Vec<u8> {
        let mut bytes = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR".to_vec();
        bytes.extend(width.to_be_bytes());
        bytes.extend(width.to_be_bytes());
        bytes
    }

    #[test]
    fn reads_resolution_of_enabled_packs_only() {
        let dir = std::env::temp_dir().join(format!("blau-pack-load-{}", std::process::id()));
        let folder = dir.join("resourcepacks/Folder/assets/minecraft/textures/block");
        fs::create_dir_all(&folder).unwrap();
        fs::write(folder.join("stone.png"), png(128)).unwrap();
        let mut zip = zip::ZipWriter::new(fs::File::create(dir.join("resourcepacks/Big.zip")).unwrap());
        zip.start_file("assets/minecraft/textures/block/dirt.png", zip::write::SimpleFileOptions::default()).unwrap();
        zip.write_all(&png(512)).unwrap();
        zip.finish().unwrap();

        fs::write(dir.join("options.txt"), "resourcePacks:[\"vanilla\",\"file/Folder\"]\n").unwrap();
        assert_eq!(measure(&dir), PackLoad { resolution: 128, blind_size_mb: 0 });
        fs::write(dir.join("options.txt"), "resourcePacks:[\"file/Folder\",\"Big.zip\",\"file/../x\"]\n").unwrap();
        assert_eq!(measure(&dir), PackLoad { resolution: 512, blind_size_mb: 0 });
        fs::remove_dir_all(&dir).unwrap();
    }
}
