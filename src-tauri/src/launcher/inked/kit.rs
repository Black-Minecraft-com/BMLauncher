use std::path::Path;

use serde::Serialize;
use serde_json::Value;

use super::font::{self, Sheet};
use crate::launcher::banners::art::{Files, Format};
use crate::launcher::banners::names::Names;
use crate::launcher::banners::versions::Source;

const ITEMS: [&str; 8] = ["diamond_sword", "diamond_pickaxe", "name_tag", "bow", "elytra", "fishing_rod", "cookie", "stick"];

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Item {
    pub id: String,
    pub name: String,
    pub art: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TextKit {
    pub version: String,
    pub format: Format,
    pub data: Option<u32>,
    pub sign: String,
    pub sheets: Vec<Sheet>,
    pub items: Vec<Item>,
}

fn data_version(files: &Files) -> Option<u32> {
    let about: Value = serde_json::from_slice(&files.bytes("version.json")?).ok()?;
    about.get("world_version")?.as_u64()?.try_into().ok()
}

pub fn read(root: &Path, source: &Source, language: &str) -> Result<TextKit, String> {
    let files = Files::new(&source.jar).ok_or("Не удалось открыть файлы этой версии")?;
    let names = Names::read(root, source.asset_index.as_deref(), language, |name| files.bytes(name));
    let sheets = font::sheets(&files);
    if sheets.is_empty() {
        return Err("В этой версии не нашёлся шрифт".into());
    }
    Ok(TextKit {
        version: source.game.clone(),
        format: files.format(),
        data: data_version(&files),
        sign: if files.has("assets/minecraft/models/item/oak_sign.json") { "oak_sign" } else { "sign" }.into(),
        sheets,
        items: ITEMS
            .iter()
            .filter_map(|id| {
                Some(Item {
                    id: (*id).into(),
                    name: names.one(&format!("item.minecraft.{id}"))?,
                    art: files.picture(&format!("assets/minecraft/textures/item/{id}.png"))?,
                })
            })
            .collect(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::launcher::banners::art::tests::write_jar;

    fn kit(test: &str, files: &[(&str, &[u8])]) -> TextKit {
        let root = std::env::temp_dir().join("bm-launcher-tests").join(test);
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        let jar = root.join("v.jar");
        write_jar(&jar, files);
        read(&root, &Source::bare("v", &jar), "en").unwrap()
    }

    #[test]
    fn fresh_version_gives_font_items_and_data_version() {
        let kit = kit(
            "text-fresh",
            &[
                ("version.json", br#"{"world_version":4325}"#),
                ("data/minecraft/banner_pattern/flow.json", b"{}"),
                ("assets/minecraft/models/item/oak_sign.json", b"{}"),
                ("assets/minecraft/lang/en_us.json", br#"{"item.minecraft.bow":"Bow","item.minecraft.stick":"Stick"}"#),
                ("assets/minecraft/textures/item/bow.png", b"png"),
                ("assets/minecraft/font/default.json", br#"{"providers":[{"type":"reference","id":"minecraft:include/default","filter":{"uniform":false}}]}"#),
                (
                    "assets/minecraft/font/include/default.json",
                    br#"{"providers":[{"type":"bitmap","file":"minecraft:font/ascii.png","ascent":7,"chars":["ab"]},{"type":"bitmap","file":"minecraft:font/gone.png","ascent":7,"chars":["c"]}]}"#,
                ),
                ("assets/minecraft/textures/font/ascii.png", b"png"),
            ],
        );
        assert_eq!((kit.data, kit.format, kit.sign.as_str()), (Some(4325), Format::Components, "oak_sign"));
        assert_eq!(kit.sheets.len(), 1);
        assert_eq!((kit.sheets[0].height, kit.sheets[0].ascent, kit.sheets[0].rows.as_slice()), (8, 7, ["ab".to_owned()].as_slice()));
        assert_eq!(kit.items.iter().map(|i| i.name.as_str()).collect::<Vec<_>>(), ["Bow"]);
    }

    #[test]
    fn ancient_version_gets_the_plain_sheet() {
        let kit = kit("text-ancient", &[("assets/minecraft/textures/font/ascii.png", b"png")]);
        assert_eq!((kit.data, kit.format, kit.sign.as_str()), (None, Format::Numeric, "sign"));
        assert_eq!(kit.sheets[0].rows.len(), 16);
        assert_eq!(kit.sheets[0].rows[4].chars().nth(1), Some('A'));
        assert!(kit.items.is_empty());
    }

    #[test]
    #[ignore = "читает настоящие версии: TEXT_ROOT, TEXT_JARS, TEXT_KITS, TEXT_LETTERS"]
    fn kits_of_real_versions() {
        use crate::launcher::banners::versions;
        let var = |name: &str| std::env::var(name).unwrap_or_default();
        let root = std::path::PathBuf::from(var("TEXT_ROOT"));
        let mut sources: Vec<Source> = versions::list(&root).iter().filter_map(|v| versions::find(&root, &v.id)).collect();
        for entry in std::fs::read_dir(var("TEXT_JARS")).into_iter().flatten().flatten() {
            let jar = entry.path().join("minecraft-client.jar");
            if jar.is_file() {
                sources.push(Source::bare(&entry.file_name().to_string_lossy(), &jar));
            }
        }
        for source in sources {
            let kit = read(&root, &source, "ru").unwrap();
            let rare = font::rare(&root, &source, &var("TEXT_LETTERS")).unwrap();
            println!("{} {:?} {:?} {} sheets {} items {} hex {} pages {}", kit.version, kit.format, kit.data, kit.sign, kit.sheets.len(), kit.items.len(), rare.hex.len(), rare.pages.len());
            assert!(kit.sheets.len() >= 3 && kit.items.len() == ITEMS.len());
            let out = var("TEXT_KITS");
            if !out.is_empty() {
                let both = serde_json::json!({ "kit": kit, "rare": rare });
                std::fs::write(Path::new(&out).join(format!("{}.json", kit.version)), both.to_string()).unwrap();
            }
        }
    }
}
