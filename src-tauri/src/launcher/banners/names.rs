use std::collections::HashMap;
use std::path::Path;

use serde_json::Value;

pub struct Names(HashMap<String, String>);

fn game_language(language: &str) -> &'static str {
    match language {
        "ru" => "ru_ru",
        "de" => "de_de",
        "it" => "it_it",
        "fr" => "fr_fr",
        "es" => "es_es",
        "pt" => "pt_br",
        "pl" => "pl_pl",
        "uk" => "uk_ua",
        "be" => "be_by",
        "lv" => "lv_lv",
        "sv" => "sv_se",
        "zh" => "zh_cn",
        "ja" => "ja_jp",
        "vi" => "vi_vn",
        "kk" => "kk_kz",
        "tr" => "tr_tr",
        "ko" => "ko_kr",
        "cs" => "cs_cz",
        "hu" => "hu_hu",
        "nl" => "nl_nl",
        "tt" => "tt_ru",
        "zh-Hant" => "zh_tw",
        _ => "en_us",
    }
}

fn parse(bytes: &[u8], json: bool) -> HashMap<String, String> {
    if json {
        return serde_json::from_slice(bytes).unwrap_or_default();
    }
    String::from_utf8_lossy(bytes)
        .lines()
        .filter_map(|line| line.split_once('='))
        .map(|(k, v)| (k.trim().to_owned(), v.trim().to_owned()))
        .collect()
}

pub fn asset(root: &Path, index: &str, wanted: &[&str]) -> Option<(String, Vec<u8>)> {
    let assets = root.join("assets");
    let index: Value = serde_json::from_slice(&std::fs::read(assets.join("indexes").join(format!("{index}.json"))).ok()?).ok()?;
    let objects = index.get("objects")?.as_object()?;
    let (key, entry) = wanted
        .iter()
        .find_map(|want| objects.iter().find(|(k, _)| k.eq_ignore_ascii_case(want)))?;
    let hash = entry.get("hash")?.as_str()?;
    if hash.len() < 2 || !hash.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let bytes = std::fs::read(assets.join("objects").join(&hash[..2]).join(hash)).ok()?;
    Some((key.clone(), bytes))
}

fn from_assets(root: &Path, index: &str, language: &str) -> Option<HashMap<String, String>> {
    let (key, bytes) = asset(root, index, &[&format!("minecraft/lang/{language}.json"), &format!("minecraft/lang/{language}.lang")])?;
    Some(parse(&bytes, key.ends_with(".json")))
}

impl Names {
    pub fn read(root: &Path, index: Option<&str>, language: &str, jar: impl Fn(&str) -> Option<Vec<u8>>) -> Self {
        let mut names = ["en_us.json", "en_us.lang", "en_US.lang"]
            .iter()
            .find_map(|file| Some(parse(&jar(&format!("assets/minecraft/lang/{file}"))?, file.ends_with(".json"))))
            .unwrap_or_default();
        let language = game_language(language);
        if language != "en_us" {
            if let Some(own) = index.and_then(|i| from_assets(root, i, language)) {
                names.extend(own);
            }
        }
        Self(names)
    }

    pub fn first(&self, keys: &[String]) -> Option<String> {
        keys.iter().find_map(|k| self.0.get(k)).filter(|v| !v.is_empty()).cloned()
    }

    pub fn one(&self, key: &str) -> Option<String> {
        self.0.get(key).filter(|v| !v.is_empty()).cloned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn translation_covers_english_and_old_lang_files_parse() {
        let root = std::env::temp_dir().join("bm-launcher-tests").join("banner-names");
        let _ = std::fs::remove_dir_all(&root);
        let hash = "ab00000000000000000000000000000000000000";
        std::fs::create_dir_all(root.join("assets/indexes")).unwrap();
        std::fs::create_dir_all(root.join("assets/objects/ab")).unwrap();
        std::fs::write(root.join("assets/indexes/1.8.json"), format!(r#"{{"objects":{{"minecraft/lang/ru_RU.lang":{{"hash":"{hash}"}}}}}}"#)).unwrap();
        std::fs::write(root.join("assets/objects/ab").join(hash), "loom=Ткацкий станок\n").unwrap();
        let jar = |name: &str| (name == "assets/minecraft/lang/en_US.lang").then(|| b"loom=Loom\nshield=Shield".to_vec());
        let names = Names::read(&root, Some("1.8"), "ru", jar);
        assert_eq!(names.one("loom").as_deref(), Some("Ткацкий станок"));
        assert_eq!(names.first(&["none".into(), "shield".into()]).as_deref(), Some("Shield"));
        let _ = std::fs::remove_dir_all(&root);
    }
}
