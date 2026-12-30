use std::collections::{BTreeMap, HashMap};
use std::fs::File;
use std::io::Read;
use std::path::Path;

use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use serde::{Deserialize, Serialize};

use super::names::Names;
use super::versions::Source;

const ART: &str = "assets/minecraft/textures/entity/";
const DATA: &str = "data/minecraft/banner_pattern/";
const TAGS: &str = "data/minecraft/tags/banner_pattern/";
const STATES: &str = "assets/minecraft/blockstates/";
const ITEM_MODELS: &str = "assets/minecraft/models/item/";
const CLOTH: &str = "base";
pub const RECIPES: [&str; 2] = ["data/minecraft/recipe/crafting_table.json", "data/minecraft/recipes/crafting_table.json"];
const NOT_PATTERNS: [&str; 4] = [CLOTH, "banner_base", "shield_base", "shield_base_nopattern"];

type Jar = zip::ZipArchive<File>;

#[derive(Debug, Clone, Copy, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub enum Format {
    Components,
    Tag,
    Numeric,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Dye {
    pub id: String,
    pub name: Option<String>,
    pub dye: Option<String>,
    pub banner: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Pattern {
    pub id: String,
    pub needs_item: bool,
    pub item: Option<String>,
    pub names: BTreeMap<String, String>,
    pub art: String,
    pub shield_art: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Surface {
    pub body: String,
    pub cloth: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BannerKit {
    pub version: String,
    pub format: Format,
    pub loom: Option<String>,
    pub shield_name: Option<String>,
    pub dyes: Vec<Dye>,
    pub patterns: Vec<Pattern>,
    pub banner: Surface,
    pub shield: Option<Surface>,
}

#[derive(Deserialize)]
struct Tag {
    values: Vec<String>,
}

fn open(jar: &Path) -> Option<Jar> {
    zip::ZipArchive::new(File::open(jar).ok()?).ok()
}

const BRUTE: &str = "assets/minecraft/textures/entity/piglin/piglin_brute.png";

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Abilities {
    pub banners: bool,
    pub paintings: bool,
    pub recipes: bool,
    pub bosses: bool,
}

pub fn abilities(jar: &Path) -> Option<Abilities> {
    let zip = open(jar)?;
    let has = |name: &str| zip.index_for_name(name).is_some();
    Some(Abilities { banners: has(&format!("{ART}banner/{CLOTH}.png")), paintings: has("assets/minecraft/textures/painting/kebab.png"), recipes: RECIPES.iter().any(|r| has(r)), bosses: has(BRUTE) })
}

pub struct Files {
    zip: std::cell::RefCell<Jar>,
    names: Vec<String>,
}

impl Files {
    pub fn new(jar: &Path) -> Option<Self> {
        let zip = open(jar)?;
        let names = zip.file_names().flatten().map(|n| n.into_owned()).collect();
        Some(Self { zip: std::cell::RefCell::new(zip), names })
    }

    pub fn bytes(&self, name: &str) -> Option<Vec<u8>> {
        let mut out = Vec::new();
        self.zip.borrow_mut().by_name(name).ok()?.read_to_end(&mut out).ok()?;
        Some(out)
    }

    pub fn has(&self, name: &str) -> bool {
        self.zip.borrow().index_for_name(name).is_some()
    }

    pub fn picture(&self, name: &str) -> Option<String> {
        self.bytes(name).map(|b| format!("data:image/png;base64,{}", STANDARD.encode(b)))
    }

    pub fn under(&self, folder: &str, tail: &str) -> Vec<&str> {
        self.names.iter().filter_map(|n| n.strip_prefix(folder)?.strip_suffix(tail)).filter(|n| !n.is_empty()).collect()
    }

    fn first_picture(&self, names: &[&str]) -> Option<String> {
        names.iter().find_map(|n| self.picture(&format!("{ART}{n}.png")))
    }

    fn inside(&self, folder: &str, tail: &str) -> Vec<String> {
        let mut found: Vec<String> = self
            .names
            .iter()
            .filter_map(|n| n.strip_prefix(folder)?.strip_suffix(tail))
            .filter(|n| !n.is_empty() && !n.contains('/'))
            .map(str::to_owned)
            .collect();
        found.sort();
        found
    }

    fn tag(&self, name: &str) -> Vec<String> {
        self.bytes(name)
            .and_then(|b| serde_json::from_slice::<Tag>(&b).ok())
            .map(|t| t.values.iter().map(|v| v.trim_start_matches("minecraft:").to_owned()).collect())
            .unwrap_or_default()
    }

    pub fn format(&self) -> Format {
        if self.names.iter().any(|n| n.starts_with(DATA)) {
            Format::Components
        } else if self.has(&format!("{STATES}white_banner.json")) {
            Format::Tag
        } else {
            Format::Numeric
        }
    }

    fn pattern_items(&self) -> HashMap<String, String> {
        let folder = format!("{TAGS}pattern_item/");
        let tagged = self.inside(&folder, ".json");
        if tagged.is_empty() {
            return self
                .inside(ITEM_MODELS, "_banner_pattern.json")
                .into_iter()
                .map(|n| (n.clone(), n))
                .collect();
        }
        tagged
            .into_iter()
            .flat_map(|item| self.tag(&format!("{folder}{item}.json")).into_iter().map(move |p| (p, item.clone())))
            .collect()
    }
}

fn old_dye(id: &str) -> &str {
    match id {
        "light_blue" => "lightBlue",
        "light_gray" => "silver",
        other => other,
    }
}

fn item_name(names: &Names, item: &str) -> Option<String> {
    let key = format!("item.minecraft.{item}_banner_pattern");
    let name = names.one(&key)?;
    Some(match names.one(&format!("{key}.desc")) {
        Some(about) => format!("{name} ({about})"),
        None => name,
    })
}

fn dyes(files: &Files, names: &Names) -> Vec<Dye> {
    let mut found = files.inside(STATES, "_wool.json");
    for id in &mut found {
        if id == "silver" {
            *id = "light_gray".into();
        }
    }
    found
        .into_iter()
        .map(|id| Dye {
            name: names.first(&[format!("color.minecraft.{id}"), format!("item.fireworksCharge.{}", old_dye(&id))]),
            dye: names.one(&format!("item.minecraft.{id}_dye")),
            banner: names.first(&[format!("block.minecraft.{id}_banner"), format!("item.banner.{}.name", old_dye(&id))]),
            id,
        })
        .collect()
}

pub fn read(root: &Path, source: &Source, language: &str) -> Result<BannerKit, String> {
    let files = Files::new(&source.jar).ok_or("Не удалось открыть файлы этой версии")?;
    let names = Names::read(root, source.asset_index.as_deref(), language, |name| files.bytes(name));
    let format = files.format();
    let dyes = dyes(&files, &names);
    let items = files.pattern_items();
    let known = files.inside(DATA, ".json");
    let free = files.tag(&format!("{TAGS}no_item_required.json"));
    let playable = |id: &str| {
        if !known.is_empty() {
            return known.iter().any(|k| k == id);
        }
        free.is_empty() || free.iter().any(|k| k == id) || items.contains_key(id)
    };
    let patterns = files
        .inside(&format!("{ART}banner/"), ".png")
        .into_iter()
        .filter(|id| !NOT_PATTERNS.contains(&id.as_str()) && playable(id))
        .filter_map(|id| {
            Some(Pattern {
                art: files.picture(&format!("{ART}banner/{id}.png"))?,
                shield_art: files.picture(&format!("{ART}shield/{id}.png")),
                needs_item: items.contains_key(&id),
                item: items.get(&id).and_then(|item| item_name(&names, item)),
                names: dyes
                    .iter()
                    .filter_map(|d| {
                        let name = names.first(&[
                            format!("block.minecraft.banner.{id}.{}", d.id),
                            format!("item.banner.{id}.{}", old_dye(&d.id)),
                        ])?;
                        Some((d.id.clone(), name))
                    })
                    .collect(),
                id,
            })
        })
        .collect();
    let surface = |bodies: &[&str], cloth: &str| {
        Some(Surface { body: files.first_picture(bodies)?, cloth: files.first_picture(&[cloth])? })
    };
    Ok(BannerKit {
        version: source.game.clone(),
        format,
        loom: files
            .has(&format!("{STATES}loom.json"))
            .then(|| names.one("block.minecraft.loom").unwrap_or_else(|| "Loom".into())),
        shield_name: names.first(&["item.minecraft.shield".into(), "item.shield.name".into()]),
        banner: surface(&["banner/banner_base", "banner_base"], "banner/base").ok_or("В этой версии нет баннеров")?,
        shield: surface(&["shield/shield_base", "shield_base"], "shield/base"),
        dyes,
        patterns,
    })
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use std::io::Write;

    pub fn write_jar(path: &Path, files: &[(&str, &[u8])]) {
        let mut zip = zip::ZipWriter::new(File::create(path).unwrap());
        for (name, bytes) in files {
            zip.start_file(*name, zip::write::SimpleFileOptions::default()).unwrap();
            zip.write_all(bytes).unwrap();
        }
        zip.finish().unwrap();
    }

    fn kit(test: &str, files: &[(&str, &[u8])]) -> BannerKit {
        let root = std::env::temp_dir().join("bm-launcher-tests").join(test);
        let _ = std::fs::remove_dir_all(&root);
        let dir = root.join("versions/v");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("v.json"), "{}").unwrap();
        let mut all: Vec<(&str, &[u8])> = vec![
            ("assets/minecraft/textures/entity/banner/base.png", b"cloth"),
            ("assets/minecraft/textures/entity/banner/creeper.png", b"creeper"),
            ("assets/minecraft/textures/entity/banner/border.png", b"border"),
            ("assets/minecraft/textures/entity/banner/flow.png", b"flow"),
        ];
        all.extend(files);
        write_jar(&dir.join("v.jar"), &all);
        let source = super::super::versions::find(&root, "v").unwrap();
        let kit = read(&root, &source, "en").unwrap();
        let _ = std::fs::remove_dir_all(&root);
        kit
    }

    #[test]
    fn new_version_takes_patterns_from_data_and_items_from_tags() {
        let kit = kit(
            "banner-kit-new",
            &[
                ("assets/minecraft/textures/entity/banner/banner_base.png", b"body"),
                ("assets/minecraft/textures/entity/shield/shield_base.png", b"shield"),
                ("assets/minecraft/textures/entity/shield/base.png", b"plate"),
                ("assets/minecraft/blockstates/white_banner.json", b"{}"),
                ("assets/minecraft/blockstates/loom.json", b"{}"),
                ("assets/minecraft/blockstates/red_wool.json", b"{}"),
                ("data/minecraft/banner_pattern/creeper.json", b"{}"),
                ("data/minecraft/banner_pattern/border.json", b"{}"),
                ("data/minecraft/tags/banner_pattern/pattern_item/creeper.json", br#"{"values":["minecraft:creeper"]}"#),
                (
                    "assets/minecraft/lang/en_us.json",
                    br#"{"block.minecraft.loom":"Loom","color.minecraft.red":"Red","block.minecraft.banner.creeper.red":"Red Creeper Charge","item.minecraft.creeper_banner_pattern":"Banner Pattern","item.minecraft.creeper_banner_pattern.desc":"Creeper Charge"}"#,
                ),
            ],
        );
        assert_eq!(kit.format, Format::Components);
        assert_eq!(kit.loom.as_deref(), Some("Loom"));
        assert!(kit.shield.is_some());
        let ids: Vec<&str> = kit.patterns.iter().map(|p| p.id.as_str()).collect();
        assert_eq!(ids, ["border", "creeper"]);
        let creeper = &kit.patterns[1];
        assert!(creeper.needs_item && !kit.patterns[0].needs_item);
        assert_eq!(creeper.item.as_deref(), Some("Banner Pattern (Creeper Charge)"));
        assert_eq!(creeper.names["red"], "Red Creeper Charge");
    }

    #[test]
    fn middle_and_ancient_versions_are_told_apart_by_files() {
        let middle = kit(
            "banner-kit-middle",
            &[
                ("assets/minecraft/textures/entity/banner_base.png", b"body"),
                ("assets/minecraft/blockstates/white_banner.json", b"{}"),
                ("assets/minecraft/models/item/creeper_banner_pattern.json", b"{}"),
            ],
        );
        assert_eq!(middle.format, Format::Tag);
        assert!(middle.loom.is_none() && middle.shield.is_none());
        assert!(middle.patterns.iter().find(|p| p.id == "creeper").unwrap().needs_item);
        let ancient = kit(
            "banner-kit-ancient",
            &[
                ("assets/minecraft/textures/entity/banner_base.png", b"body"),
                ("assets/minecraft/blockstates/silver_wool.json", b"{}"),
            ],
        );
        assert_eq!(ancient.format, Format::Numeric);
        assert_eq!(ancient.dyes[0].id, "light_gray");
    }

    #[test]
    #[ignore]
    fn kits_of_real_versions() {
        let var = |name: &str| std::env::var(name).unwrap_or_default();
        let root = std::path::PathBuf::from(var("BANNER_ROOT"));
        let language = var("BANNER_LANGUAGE");
        let mut sources: Vec<Source> = super::super::versions::list(&root)
            .iter()
            .filter_map(|v| super::super::versions::find(&root, &v.id))
            .collect();
        for entry in std::fs::read_dir(var("BANNER_JARS")).into_iter().flatten().flatten() {
            let jar = entry.path().join("minecraft-client.jar");
            if abilities(&jar).is_some_and(|a| a.banners) {
                sources.push(Source::bare(&entry.file_name().to_string_lossy(), &jar));
            }
        }
        for source in sources {
            let kit = read(&root, &source, &language).unwrap();
            println!(
                "{} {:?} patterns {} items {} dyes {} loom {:?} {:?}",
                kit.version,
                kit.format,
                kit.patterns.len(),
                kit.patterns.iter().filter(|p| p.needs_item).count(),
                kit.dyes.len(),
                kit.loom,
                kit.patterns[0].names.get("red")
            );
            assert!(kit.dyes.len() == 16 && kit.patterns.len() >= 38 && kit.patterns.iter().all(|p| p.names.len() == 16));
            let out = var("BANNER_KITS");
            if !out.is_empty() {
                std::fs::write(Path::new(&out).join(format!("{}.json", kit.version)), serde_json::to_vec(&kit).unwrap()).unwrap();
            }
        }
    }
}
