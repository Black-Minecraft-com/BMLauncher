use std::collections::BTreeMap;

use serde::Serialize;
use serde_json::Value;

use crate::launcher::banners::art::Files;
use crate::launcher::banners::names::Names;
use crate::launcher::recipes::kit::json;
use crate::launcher::recipes::look::plain;

use super::kit::Things;

const SKINS: &str = "assets/minecraft/textures/";
const PATTERNS: &str = "data/minecraft/trim_pattern/";
const MATERIALS: &str = "data/minecraft/trim_material/";
const SETS: [(&str, &[&str]); 8] = [
    ("leather", &["leather"]),
    ("chainmail", &["chainmail"]),
    ("iron", &["iron"]),
    ("gold", &["gold"]),
    ("diamond", &["diamond"]),
    ("netherite", &["netherite"]),
    ("turtle", &["turtle_scute", "turtle"]),
    ("copper", &["copper"]),
];

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Layer {
    pub skin: String,
    pub dyed: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Suit {
    pub outer: Vec<Layer>,
    pub inner: Vec<Layer>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Pattern {
    pub id: String,
    pub name: String,
    pub item: Option<String>,
    pub outer: String,
    pub inner: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Material {
    pub id: String,
    pub name: String,
    pub item: Option<String>,
    pub color: Option<String>,
    pub palette: String,
    pub darker: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Trims {
    pub base: Option<String>,
    pub patterns: Vec<Pattern>,
    pub materials: Vec<Material>,
}

fn known(files: &Files, wanted: &[String]) -> Option<String> {
    wanted.iter().find(|w| files.has(&format!("{SKINS}{w}.png"))).cloned()
}

fn layers(files: &Files, names: &[&str], inner: bool) -> Vec<Layer> {
    let skin = |tail: &str| {
        let spots = names.iter().flat_map(|n| {
            let (folder, number) = if inner { ("humanoid_leggings", 2) } else { ("humanoid", 1) };
            [format!("entity/equipment/{folder}/{n}{tail}"), format!("models/armor/{n}_layer_{number}{tail}")]
        });
        known(files, &spots.collect::<Vec<_>>())
    };
    let cover = skin("_overlay");
    let dyed = cover.is_some();
    skin("").map(|skin| Layer { skin, dyed }).into_iter().chain(cover.map(|skin| Layer { skin, dyed: false })).collect()
}

pub fn suits(files: &Files) -> BTreeMap<String, Suit> {
    SETS.iter()
        .map(|(id, names)| ((*id).to_owned(), Suit { outer: layers(files, names, false), inner: layers(files, names, true) }))
        .filter(|(_, suit)| !suit.outer.is_empty())
        .collect()
}

fn text(about: &Value, path: &str) -> Option<String> {
    about.pointer(path).and_then(Value::as_str).map(str::to_owned)
}

pub fn trims(files: &Files, names: &Names, things: &Things) -> Trims {
    let is_thing = |id: &str| files.has(&format!("assets/minecraft/items/{id}.json")) || files.has(&format!("assets/minecraft/models/item/{id}.json"));
    let mut patterns: Vec<Pattern> = files
        .under(PATTERNS, ".json")
        .into_iter()
        .filter_map(|id| {
            let about = json(files, &format!("{PATTERNS}{id}.json"))?;
            let asset = text(&about, "/asset_id").map_or_else(|| id.to_owned(), |a| plain(&a).to_owned());
            let item = text(&about, "/template_item").map_or_else(|| format!("{id}_armor_trim_smithing_template"), |i| plain(&i).to_owned());
            Some(Pattern {
                id: id.into(),
                name: names.one(&text(&about, "/description/translate")?)?,
                item: is_thing(&item).then_some(item),
                outer: known(files, &[format!("trims/entity/humanoid/{asset}"), format!("trims/models/armor/{asset}")])?,
                inner: known(files, &[format!("trims/entity/humanoid_leggings/{asset}"), format!("trims/models/armor/{asset}_leggings")])?,
            })
        })
        .collect();
    patterns.sort_by_cached_key(|p| (p.name.to_lowercase(), p.id.clone()));
    let palette = |asset: &str| known(files, &[format!("palettes/trim/{asset}"), format!("trims/color_palettes/{asset}")]);
    let mut materials: Vec<Material> = files
        .under(MATERIALS, ".json")
        .into_iter()
        .filter_map(|id| {
            let about = json(files, &format!("{MATERIALS}{id}.json"))?;
            let asset = text(&about, "/asset_name")
                .or_else(|| text(&about, "/palette_id").and_then(|p| plain(&p).rsplit('/').next().map(str::to_owned)))
                .unwrap_or_else(|| id.to_owned());
            let guesses = ["", "_ingot", "_shard", "_lazuli", "_brick"].map(|tail| format!("{id}{tail}"));
            let item = text(&about, "/ingredient").map(|i| plain(&i).to_owned()).or_else(|| guesses.into_iter().find(|g| is_thing(g)));
            Some(Material {
                id: id.into(),
                name: names.one(&text(&about, "/description/translate")?)?,
                item,
                color: text(&about, "/description/color"),
                palette: palette(&asset)?,
                darker: palette(&format!("{asset}_darker")),
            })
        })
        .collect();
    materials.sort_by_cached_key(|m| (m.name.to_lowercase(), m.id.clone()));
    if patterns.is_empty() || materials.is_empty() || things.is_empty() {
        return Trims::default();
    }
    Trims { base: known(files, &["palettes/trim_base".into(), "trims/color_palettes/trim_palette".into()]), patterns, materials }
}

impl Trims {
    pub fn skins(&self) -> impl Iterator<Item = &String> {
        let patterns = self.patterns.iter().flat_map(|p| [&p.outer, &p.inner]);
        self.base.iter().chain(patterns).chain(self.materials.iter().flat_map(|m| std::iter::once(&m.palette).chain(&m.darker)))
    }
}
