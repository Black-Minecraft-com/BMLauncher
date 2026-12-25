use std::collections::BTreeMap;
use std::path::Path;

use serde::Serialize;
use serde_json::Value;

use crate::launcher::banners::art::Files;
use crate::launcher::banners::names::Names;
use crate::launcher::banners::versions::Source;

const PAINTINGS: &str = "assets/minecraft/textures/painting/";
const VARIANTS: &str = "data/minecraft/painting_variant/";
const TEXTURES: &str = "assets/minecraft/textures/";
const ROOM: [&str; 5] = ["block/cherry_planks", "block/cherry_log", "block/cherry_log_top", "block/cherry_leaves", "painting/back"];
const CELL: u32 = 16;

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Painting {
    pub id: String,
    pub name: String,
    pub wide: u32,
    pub high: u32,
    pub art: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DecorKit {
    pub version: String,
    pub totem: Option<String>,
    pub totem_name: Option<String>,
    pub paintings: Vec<Painting>,
    pub room: BTreeMap<String, String>,
}

fn png_size(bytes: &[u8]) -> Option<(u32, u32)> {
    let side = |at: usize| Some(u32::from_be_bytes(bytes.get(at..at + 4)?.try_into().ok()?));
    bytes.starts_with(b"\x89PNG").then_some(())?;
    Some((side(16)?, side(20)?))
}

fn variant_size(files: &Files, id: &str) -> Option<(u32, u32)> {
    let about: Value = serde_json::from_slice(&files.bytes(&format!("{VARIANTS}{id}.json"))?).ok()?;
    let side = |key: &str| about.get(key)?.as_u64()?.try_into().ok();
    Some((side("width")?, side("height")?))
}

fn spaced(id: &str) -> String {
    let words = id.replace('_', " ");
    let mut letters = words.chars();
    letters.next().map(|c| c.to_uppercase().chain(letters).collect()).unwrap_or_default()
}

fn painting(files: &Files, names: &Names, id: &str) -> Option<Painting> {
    let file = format!("{PAINTINGS}{id}.png");
    let (wide, high) = variant_size(files, id).or_else(|| png_size(&files.bytes(&file)?).map(|(w, h)| (w / CELL, h / CELL)))?;
    if wide == 0 || high == 0 {
        return None;
    }
    let name = names.one(&format!("painting.minecraft.{id}.title")).unwrap_or_else(|| spaced(id));
    Some(Painting { id: id.into(), name, wide, high, art: files.picture(&file)? })
}

pub fn read(root: &Path, source: &Source, language: &str) -> Result<DecorKit, String> {
    let files = Files::new(&source.jar).ok_or("Не удалось открыть файлы этой версии")?;
    let names = Names::read(root, source.asset_index.as_deref(), language, |name| files.bytes(name));
    let mut paintings: Vec<Painting> =
        files.under(PAINTINGS, ".png").into_iter().filter(|id| *id != "back" && !id.contains('/')).filter_map(|id| painting(&files, &names, id)).collect();
    if paintings.is_empty() {
        return Err("В этой версии не нашлось картин".into());
    }
    paintings.sort_by(|a, b| (a.wide * a.high, a.high, &a.id).cmp(&(b.wide * b.high, b.high, &b.id)));
    let texture = |name: &str| files.picture(&format!("{TEXTURES}{name}.png"));
    Ok(DecorKit {
        version: source.game.clone(),
        totem: texture("item/totem_of_undying"),
        totem_name: names.one("item.minecraft.totem_of_undying"),
        paintings,
        room: ROOM.iter().filter_map(|n| Some(((*n).to_owned(), texture(n)?))).collect(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::launcher::banners::art::tests::write_jar;

    fn png(wide: u32, high: u32) -> Vec<u8> {
        let mut out = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR".to_vec();
        out.extend(wide.to_be_bytes());
        out.extend(high.to_be_bytes());
        out
    }

    #[test]
    fn sizes_come_from_variants_and_then_from_pictures() {
        let dir = std::env::temp_dir().join("bm-launcher-tests/decor-kit");
        std::fs::create_dir_all(&dir).unwrap();
        let jar = dir.join("game.jar");
        let size = br#"{"asset_id":"minecraft:tides","width":3,"height":4}"#;
        let lang = br#"{"painting.minecraft.kebab.title":"Kebab med tre pepperoni"}"#;
        write_jar(
            &jar,
            &[
                ("assets/minecraft/textures/painting/back.png", &png(16, 16)),
                ("assets/minecraft/textures/painting/tides.png", &png(16, 16)),
                ("assets/minecraft/textures/painting/kebab.png", &png(16, 16)),
                ("assets/minecraft/textures/painting/burning_skull.png", &png(64, 64)),
                ("data/minecraft/painting_variant/tides.json", size),
                ("assets/minecraft/lang/en_us.json", lang),
            ],
        );
        let kit = read(&dir, &Source::bare("1.21.4", &jar), "en").unwrap();
        let seen: Vec<_> = kit.paintings.iter().map(|p| (p.id.as_str(), p.name.as_str(), p.wide, p.high)).collect();
        assert_eq!(seen, [("kebab", "Kebab med tre pepperoni", 1, 1), ("tides", "Tides", 3, 4), ("burning_skull", "Burning skull", 4, 4)]);
        assert_eq!(kit.totem, None);
        assert!(kit.room.contains_key("painting/back"));
    }
}
