use std::collections::BTreeMap;
use std::io::Write;
use std::path::Path;

use base64::{engine::general_purpose::STANDARD, Engine};
use serde_json::{json, Value};

use crate::launcher::packs::{self, wanted, Side};
use crate::launcher::whole_file;

pub type Sheets = BTreeMap<String, String>;

const FILE: &str = "bm-decor.zip";
const ABOUT: &str = "BM Launcher";
const ICON: &str = "pack.png";
const HOME: &str = "assets/minecraft/";
const MOST_FILES: usize = 400;
const MOST_BYTES: usize = 64 * 1024 * 1024;
const FIRST_WITH_RANGE: u32 = 65;

fn meta(game: &str) -> Result<Value, String> {
    let (major, minor) = wanted(game, Side::Resource).ok_or("Не понял, какой ресурспак нужен этой версии")?;
    let mut pack = json!({ "pack_format": major, "description": ABOUT });
    if major >= FIRST_WITH_RANGE {
        pack["min_format"] = json!([major, minor]);
        pack["max_format"] = json!([major, minor]);
    }
    Ok(json!({ "pack": pack }))
}

fn allowed(name: &str) -> bool {
    let plain = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit() || matches!(c, '_' | '-' | '.' | '/');
    name == ICON || name.starts_with(HOME) && name.chars().all(plain) && !name.contains("..") && !name.contains("//") && (name.ends_with(".png") || name.ends_with(".json"))
}

pub fn zipped(game: &str, sheets: &Sheets) -> Result<Vec<u8>, String> {
    if sheets.is_empty() {
        return Err("Ресурспак пустой".into());
    }
    if sheets.len() > MOST_FILES || sheets.values().map(String::len).sum::<usize>() > MOST_BYTES {
        return Err("Слишком большой ресурспак".into());
    }
    let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let options = zip::write::SimpleFileOptions::default();
    let mut add = |name: &str, bytes: &[u8]| -> Result<(), String> {
        zip.start_file(name, options).map_err(|e| e.to_string())?;
        zip.write_all(bytes).map_err(|e| e.to_string())
    };
    add("pack.mcmeta", meta(game)?.to_string().as_bytes())?;
    for (name, body) in sheets {
        if !allowed(name) {
            return Err("В ресурспаке лишний файл".into());
        }
        let bytes = STANDARD.decode(body).map_err(|_| "Картинка не читается")?;
        if name.ends_with(".png") && !bytes.starts_with(b"\x89PNG") {
            return Err("Картинка не читается".into());
        }
        add(name, &bytes)?;
    }
    Ok(zip.finish().map_err(|e| e.to_string())?.into_inner())
}

pub fn inside(game_dir: &Path) -> bool {
    game_dir.join("resourcepacks").join(FILE).is_file()
}

pub fn put(game_dir: &Path, game: &str, sheets: &Sheets) -> Result<(), String> {
    let dir = game_dir.join("resourcepacks");
    let file = dir.join(FILE);
    if sheets.is_empty() {
        packs::disable(game_dir, FILE)?;
        return match std::fs::remove_file(&file) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e.to_string()),
            _ => Ok(()),
        };
    }
    let bytes = zipped(game, sheets)?;
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    whole_file::write(&file, &bytes)?;
    packs::enable(game_dir, game, FILE)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sheets(name: &str) -> Sheets {
        Sheets::from([(name.to_owned(), STANDARD.encode(b"\x89PNG\r\n"))])
    }

    #[test]
    fn pack_is_put_turned_on_and_taken_back() {
        let game = std::env::temp_dir().join("bm-launcher-tests/decor-pack");
        let _ = std::fs::remove_dir_all(&game);
        std::fs::create_dir_all(&game).unwrap();
        std::fs::write(game.join("options.txt"), "lang:ru_ru\nresourcePacks:[\"vanilla\",\"file/mine.zip\"]\n").unwrap();
        for version in ["1.16.5", "1.21.4", "1.21.11"] {
            put(&game, version, &sheets("assets/minecraft/textures/painting/kebab.png")).unwrap();
            let look = packs::look(&game.join("resourcepacks").join(FILE)).ok().unwrap();
            assert!(look.range.unwrap().fits(wanted(version, Side::Resource).unwrap()), "{version}");
            assert!(packs::active(&game).contains(&FILE.to_owned()));
        }
        assert!(inside(&game));
        put(&game, "1.21.4", &Sheets::new()).unwrap();
        assert!(!inside(&game));
        let options = std::fs::read_to_string(game.join("options.txt")).unwrap();
        assert!(options.contains("lang:ru_ru") && options.contains("file/mine.zip") && !options.contains(FILE), "{options}");
    }

    #[test]
    fn strangers_do_not_get_in() {
        for name in ["assets/minecraft/../x.png", "data/minecraft/a.json", "assets/minecraft/a.txt", "assets/minecraft/A.png"] {
            assert!(zipped("1.21.4", &sheets(name)).is_err(), "{name}");
        }
        let broken = Sheets::from([("assets/minecraft/textures/painting/kebab.png".to_owned(), STANDARD.encode("text"))]);
        assert!(zipped("1.21.4", &broken).is_err());
    }
}
