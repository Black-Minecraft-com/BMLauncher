use std::collections::{BTreeMap, BTreeSet};
use std::io::{Cursor, Read};
use std::path::Path;

use serde::Serialize;
use serde_json::Value;

use crate::launcher::banners::art::Files;
use crate::launcher::banners::names::asset;
use crate::launcher::banners::versions::Source;

const FONTS: &str = "assets/minecraft/font/";
const SHEETS: &str = "assets/minecraft/textures/";
const MOST_LETTERS: usize = 256;
const DEEPEST: u8 = 4;

#[derive(Debug, Clone, Serialize)]
pub struct Sheet {
    pub art: String,
    pub height: i64,
    pub ascent: i64,
    pub rows: Vec<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Hex {
    pub bits: String,
    pub span: Option<(i64, i64)>,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct Rare {
    pub hex: BTreeMap<char, Hex>,
    pub pages: BTreeMap<String, String>,
    pub sizes: BTreeMap<char, u8>,
}

fn bare(id: &str) -> &str {
    id.strip_prefix("minecraft:").unwrap_or(id)
}

fn turned_on(provider: &Value) -> bool {
    provider.get("filter").and_then(Value::as_object).is_none_or(|f| !f.values().any(|v| v.as_bool() == Some(true)))
}

fn forgiving(bytes: &[u8]) -> Option<Value> {
    serde_json::from_slice(bytes).ok().or_else(|| {
        let mut out = String::new();
        let (mut quoted, mut slashed) = (false, false);
        for c in std::str::from_utf8(bytes).ok()?.chars() {
            if !quoted && matches!(c, ']' | '}') && out.trim_end().ends_with(',') {
                out.truncate(out.trim_end().len() - 1);
            }
            quoted ^= c == '"' && !slashed;
            slashed = quoted && c == '\\' && !slashed;
            out.push(c);
        }
        serde_json::from_str(&out).ok()
    })
}

fn providers(read: &dyn Fn(&str) -> Option<Vec<u8>>, name: &str, deep: u8) -> Vec<Value> {
    let found = read(&format!("font/{name}.json")).and_then(|b| forgiving(&b));
    let list = found.as_ref().and_then(|v| v.get("providers")).and_then(Value::as_array).cloned().unwrap_or_default();
    list.into_iter()
        .filter(turned_on)
        .flat_map(|p| match (p.get("type").and_then(Value::as_str), p.get("id").and_then(Value::as_str)) {
            (Some("reference"), Some(id)) if deep < DEEPEST => providers(read, bare(id), deep + 1),
            _ => vec![p],
        })
        .collect()
}

fn kind(provider: &Value, wanted: &str) -> bool {
    provider.get("type").and_then(Value::as_str) == Some(wanted)
}

fn plain_rows() -> Vec<String> {
    (0..16u8)
        .map(|y| (0..16u8).map(|x| y * 16 + x).map(|c| if (0x20..0x7f).contains(&c) { c as char } else { '\0' }).collect())
        .collect()
}

pub fn sheets(files: &Files) -> Vec<Sheet> {
    let jar = |name: &str| files.bytes(&format!("assets/minecraft/{name}"));
    let found: Vec<Sheet> = providers(&jar, "default", 0)
        .iter()
        .filter(|p| kind(p, "bitmap"))
        .filter_map(|p| {
            Some(Sheet {
                art: files.picture(&format!("{SHEETS}{}", bare(p.get("file")?.as_str()?)))?,
                height: p.get("height").and_then(Value::as_i64).unwrap_or(8),
                ascent: p.get("ascent")?.as_i64()?,
                rows: p.get("chars")?.as_array()?.iter().filter_map(|r| r.as_str().map(str::to_owned)).collect(),
            })
        })
        .collect();
    if !found.is_empty() {
        return found;
    }
    files
        .picture(&format!("{SHEETS}font/ascii.png"))
        .map(|art| Sheet { art, height: 8, ascent: 7, rows: plain_rows() })
        .into_iter()
        .collect()
}

fn span(provider: &Value, letter: char) -> Option<(i64, i64)> {
    provider.get("size_overrides")?.as_array()?.iter().find_map(|o| {
        let edge = |key: &str| o.get(key)?.as_str()?.chars().next();
        (edge("from")?..=edge("to")?).contains(&letter).then_some(())?;
        Some((o.get("left")?.as_i64()?, o.get("right")?.as_i64()?))
    })
}

fn unihex(zip: Vec<u8>, provider: &Value, wanted: &BTreeSet<char>, out: &mut BTreeMap<char, Hex>) -> Option<()> {
    let mut zip = zip::ZipArchive::new(Cursor::new(zip)).ok()?;
    for at in 0..zip.len() {
        let mut file = zip.by_index(at).ok()?;
        if !file.name().is_ok_and(|n| n.ends_with(".hex")) {
            continue;
        }
        let mut text = String::new();
        file.read_to_string(&mut text).ok()?;
        for (code, bits) in text.lines().filter_map(|l| l.split_once(':')) {
            let Some(letter) = u32::from_str_radix(code, 16).ok().and_then(char::from_u32) else { continue };
            if wanted.contains(&letter) && !out.contains_key(&letter) {
                out.insert(letter, Hex { bits: bits.trim().to_owned(), span: span(provider, letter) });
            }
        }
    }
    Some(())
}

pub fn rare(root: &Path, source: &Source, letters: &str) -> Result<Rare, String> {
    let files = Files::new(&source.jar).ok_or("Не удалось открыть файлы этой версии")?;
    let wanted: BTreeSet<char> = letters.chars().filter(|c| !c.is_control()).take(MOST_LETTERS).collect();
    let mut found = Rare::default();
    if wanted.is_empty() {
        return Ok(found);
    }
    let read = |name: &str| {
        let own = source.asset_index.as_deref().and_then(|index| asset(root, index, &[&format!("minecraft/{name}")]));
        own.map(|(_, bytes)| bytes).or_else(|| files.bytes(&format!("assets/minecraft/{name}")))
    };
    for provider in providers(&read, "default", 0).iter().filter(|p| kind(p, "unihex")) {
        let zip = provider.get("hex_file").and_then(Value::as_str).and_then(|f| read(bare(f)));
        if let Some(zip) = zip {
            unihex(zip, provider, &wanted, &mut found.hex);
        }
    }
    if let Some(sizes) = files.bytes(&format!("{FONTS}glyph_sizes.bin")) {
        for letter in wanted {
            let Some(size) = sizes.get(letter as usize).copied().filter(|s| *s != 0) else { continue };
            let page = format!("{:02x}", letter as u32 >> 8);
            if !found.pages.contains_key(&page) {
                let Some(art) = files.picture(&format!("{SHEETS}font/unicode_page_{page}.png")) else { continue };
                found.pages.insert(page, art);
            }
            found.sizes.insert(letter, size);
        }
    }
    Ok(found)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::launcher::banners::art::tests::write_jar;

    fn place(test: &str) -> std::path::PathBuf {
        let root = std::env::temp_dir().join("bm-launcher-tests").join(test);
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        root
    }

    #[test]
    fn rare_letters_come_from_the_hex_archive() {
        let root = place("text-hex");
        let hex = root.join("hex.zip");
        write_jar(&hex, &[("a.hex", b"0416:00FF\n0041:0101\n1F600:0202\n")]);
        let jar = root.join("v.jar");
        let default = br#"{"providers":[{"type":"unihex","hex_file":"minecraft:font/none.zip","filter":{"jp":true}},{"type":"unihex","hex_file":"minecraft:font/unifont.zip","size_overrides":[{"from":"\u0410","to":"\u0420","left":1,"right":6}]}]}"#;
        write_jar(&jar, &[("assets/minecraft/font/default.json", default), ("assets/minecraft/font/unifont.zip", &std::fs::read(&hex).unwrap())]);
        let found = rare(&root, &Source::bare("v", &jar), "Ж😀я").unwrap();
        assert_eq!(found.hex.len(), 2);
        assert_eq!(found.hex[&'Ж'], Hex { bits: "00FF".into(), span: Some((1, 6)) });
        assert_eq!(found.hex[&'😀'].span, None);
    }

    #[test]
    fn spare_commas_in_game_files_are_forgiven() {
        let read = forgiving(br#"{"a":[1,"],\"",],}"#).unwrap();
        assert_eq!(read, serde_json::json!({ "a": [1, "],\""] }));
        assert!(forgiving(b"{").is_none());
    }

    #[test]
    fn older_versions_give_pages_and_sizes() {
        let root = place("text-pages");
        let mut sizes = vec![0u8; 65536];
        sizes['Ж' as usize] = 0x17;
        let jar = root.join("v.jar");
        write_jar(&jar, &[("assets/minecraft/font/glyph_sizes.bin", &sizes), ("assets/minecraft/textures/font/unicode_page_04.png", b"png")]);
        let found = rare(&root, &Source::bare("v", &jar), "Жя😀").unwrap();
        assert_eq!(found.pages.keys().collect::<Vec<_>>(), ["04"]);
        assert_eq!(found.sizes.into_iter().collect::<Vec<_>>(), [('Ж', 0x17)]);
    }
}
