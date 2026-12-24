use std::io::{Read, Write};
use std::path::{Path, PathBuf};

const LEVEL: &str = "level.dat";
const LOCK: &str = "session.lock";
const NAME_TAG: &[u8] = b"\x08\x00\x09LevelName";
const MOST_TWINS: u32 = 100;

fn copy_all(from: &Path, to: &Path, skip: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(to)?;
    for e in std::fs::read_dir(from)? {
        let e = e?;
        let path = e.path();
        if path == skip || e.file_name() == LOCK {
            continue;
        }
        let kind = e.file_type()?;
        if kind.is_dir() {
            copy_all(&path, &to.join(e.file_name()), skip)?;
        } else if kind.is_file() {
            std::fs::copy(&path, to.join(e.file_name()))?;
        }
    }
    Ok(())
}

fn renamed(raw: &[u8], mark: &str) -> Option<Vec<u8>> {
    let at = raw.windows(NAME_TAG.len()).position(|w| w == NAME_TAG)? + NAME_TAG.len();
    let old = u16::from_be_bytes(raw.get(at..at + 2)?.try_into().ok()?) as usize;
    let end = at + 2 + old;
    let mut name = raw.get(at + 2..end)?.to_vec();
    name.extend(mark.as_bytes());
    let mut out = raw[..at].to_vec();
    out.extend(u16::try_from(name.len()).ok()?.to_be_bytes());
    out.extend(name);
    out.extend(&raw[end..]);
    Some(out)
}

fn mark_level(level: &Path, mark: &str) -> Option<()> {
    let mut raw = Vec::new();
    flate2::read::GzDecoder::new(std::fs::File::open(level).ok()?).read_to_end(&mut raw).ok()?;
    let mut packed = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
    packed.write_all(&renamed(&raw, mark)?).ok()?;
    std::fs::write(level, packed.finish().ok()?).ok()
}

fn free_place(saves: &Path, world: &str) -> Option<(PathBuf, String)> {
    (2..MOST_TWINS).map(|n| format!(" {n}")).map(|mark| (saves.join(format!("{world}{mark}")), mark)).find(|(p, _)| !p.exists())
}

pub(crate) fn without_pack(game_dir: &Path, world: &str, pack: &str) -> Result<String, String> {
    let odd = |s: &str| s.is_empty() || s == "." || s == ".." || s.contains(['/', '\\', ':']);
    if odd(world) || odd(pack) {
        return Err("Непонятное имя мира или датапака".into());
    }
    let saves = game_dir.join("saves");
    let from = saves.join(world);
    if !from.join(LEVEL).is_file() {
        return Err(format!("Мира «{world}» нет"));
    }
    let (to, mark) = free_place(&saves, world).ok_or("Слишком много копий этого мира")?;
    if let Err(e) = copy_all(&from, &to, &from.join("datapacks").join(pack)) {
        let _ = std::fs::remove_dir_all(&to);
        return Err(format!("Не получилось скопировать мир: {e}"));
    }
    let _ = mark_level(&to.join(LEVEL), &mark);
    Ok(format!("{world}{mark}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn twin_has_no_pack_and_its_own_name() {
        let dir = std::env::temp_dir().join("bm-launcher-tests").join(format!("twin-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let world = dir.join("saves/Дом");
        std::fs::create_dir_all(world.join("datapacks")).unwrap();
        std::fs::write(world.join("datapacks/bad.zip"), b"x").unwrap();
        std::fs::write(world.join("datapacks/good.zip"), b"y").unwrap();
        std::fs::write(world.join("session.lock"), b"z").unwrap();
        let mut raw = NAME_TAG.to_vec();
        raw.extend([0, 4]);
        raw.extend(b"Home\x01tail");
        let mut gz = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
        gz.write_all(&raw).unwrap();
        let level = gz.finish().unwrap();
        std::fs::write(world.join(LEVEL), &level).unwrap();

        assert_eq!(without_pack(&dir, "Дом", "bad.zip").unwrap(), "Дом 2");
        let twin = dir.join("saves/Дом 2");
        assert!(twin.join("datapacks/good.zip").is_file() && !twin.join("datapacks/bad.zip").exists() && !twin.join(LOCK).exists());
        let mut text = Vec::new();
        flate2::read::GzDecoder::new(std::fs::File::open(twin.join(LEVEL)).unwrap()).read_to_end(&mut text).unwrap();
        assert!(text.ends_with(b"\x00\x06Home 2\x01tail"));
        assert_eq!(std::fs::read(world.join(LEVEL)).unwrap(), level);
        assert!(world.join("datapacks/bad.zip").is_file());
        assert_eq!(without_pack(&dir, "Дом", "bad.zip").unwrap(), "Дом 3");
        assert!(without_pack(&dir, "..", "bad.zip").is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
