use std::path::Path;

use serde_json::Value;

use crate::launcher::home;
use crate::launcher::paths;

const ENGLISH: &str = "en_us";
const PREFERRED: &[(&str, &str)] = &[("en", ENGLISH), ("zh", "zh_cn"), ("nb", "no_no"), ("iw", "he_il"), ("in", "id_id"), ("tl", "fil_ph")];
const MAX_PARENTS: usize = 4;

pub struct GameLangs(Vec<String>);

impl GameLangs {
    pub fn of_version(version: &str) -> Option<Self> {
        let home = home::load_home().ok()?;
        let root = paths::resolve_minecraft_data_root(home.minecraft_directory.as_deref()).ok()?;
        Self::read(&root, version)
    }

    pub fn read(root: &Path, version: &str) -> Option<Self> {
        let index = Self::index_id(root, version)?;
        let json = Self::json(&root.join("assets").join("indexes").join(format!("{index}.json")))?;
        let names = json["objects"].as_object()?.keys().filter_map(|key| {
            let file = key.strip_prefix("minecraft/lang/")?;
            file.strip_suffix(".json").or_else(|| file.strip_suffix(".lang")).map(str::to_string)
        });
        let mut names: Vec<String> = names.collect();
        if names.is_empty() {
            return None;
        }
        if !names.iter().any(|n| n.eq_ignore_ascii_case(ENGLISH)) {
            let old = names.iter().any(|n| n.bytes().any(|b| b.is_ascii_uppercase()));
            names.push(if old { "en_US".into() } else { ENGLISH.into() });
        }
        names.sort();
        Some(Self(names))
    }

    fn json(path: &Path) -> Option<Value> {
        serde_json::from_slice(&std::fs::read(path).ok()?).ok()
    }

    fn index_id(root: &Path, version: &str) -> Option<String> {
        let mut id = version.to_string();
        for _ in 0..MAX_PARENTS {
            let json = Self::json(&root.join("versions").join(&id).join(format!("{id}.json")))?;
            if let Some(index) = json.pointer("/assetIndex/id").and_then(Value::as_str) {
                return Some(index.to_string());
            }
            id = json["inheritsFrom"].as_str()?.to_string();
        }
        None
    }

    fn named(&self, code: &str) -> Option<String> {
        self.0.iter().find(|n| n.eq_ignore_ascii_case(code)).cloned()
    }

    pub fn pick(&self, tag: &str) -> Option<String> {
        let tag = tag.trim().to_ascii_lowercase().replace('-', "_");
        let mut parts = tag.split('_');
        let base = parts.next().filter(|b| (2..=3).contains(&b.len()))?;
        let rest: Vec<&str> = parts.collect();
        let region = rest.iter().find(|p| p.len() == 2 || p.len() == 3).map(|r| format!("{base}_{r}"));
        let script = match (base, rest.first()) {
            ("zh", Some(&"hant")) => Some("zh_tw"),
            ("sr", Some(&"cyrl")) => Some("sr_sp"),
            ("sr", Some(&"latn")) => Some("sr_cs"),
            _ => None,
        };
        let preferred = PREFERRED.iter().find(|(b, _)| *b == base).map(|(_, code)| *code);
        self.named(&tag)
            .or_else(|| self.named(region.as_deref()?))
            .or_else(|| self.named(script?))
            .or_else(|| self.named(preferred?))
            .or_else(|| self.named(&format!("{base}_{base}")))
            .or_else(|| self.0.iter().find(|n| n.to_ascii_lowercase().strip_prefix(base).is_some_and(|r| r.is_empty() || r.starts_with('_'))).cloned())
    }

    #[cfg(test)]
    pub fn from_names(names: &[&str]) -> Self {
        Self(names.iter().map(|n| n.to_string()).collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn system_language_finds_its_game_language() {
        let game = GameLangs::from_names(&[
            "be_by", "be_latn", "de_at", "de_de", "en_au", "en_pt", "en_us", "kk_kz", "no_no", "pt_br", "pt_pt", "ru_ru", "sr_cs", "sr_sp", "tr_tr", "uk_ua", "zh_cn", "zh_hk", "zh_tw",
        ]);
        for (tag, code) in [
            ("tr-TR", "tr_tr"), ("tr", "tr_tr"), ("kk-KZ", "kk_kz"), ("ru-KZ", "ru_ru"), ("en-KZ", "en_us"), ("en-AU", "en_au"), ("de-CH", "de_de"), ("pt", "pt_pt"),
            ("pt-BR", "pt_br"), ("nb-NO", "no_no"), ("zh-Hans-CN", "zh_cn"), ("zh-Hant", "zh_tw"), ("zh-Hant-HK", "zh_hk"), ("sr-Cyrl-RS", "sr_sp"), ("uk", "uk_ua"),
        ] {
            assert_eq!(game.pick(tag).as_deref(), Some(code), "{tag}");
        }
        for tag in ["", "xx-XX", "непонятно", "sw-KE"] {
            assert_eq!(game.pick(tag), None, "{tag}");
        }
    }

    #[test]
    fn old_game_keeps_its_own_spelling_and_loader_version_asks_its_parent() {
        let root = std::env::temp_dir().join(format!("blau-game-langs-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let write = |at: &str, body: &str| {
            let path = root.join(at);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, body).unwrap();
        };
        write("versions/1.8.9/1.8.9.json", r#"{"assetIndex":{"id":"1.8"}}"#);
        write("versions/1.8.9-forge/1.8.9-forge.json", r#"{"inheritsFrom":"1.8.9"}"#);
        write("assets/indexes/1.8.json", r#"{"objects":{"minecraft/lang/tr_TR.lang":{},"minecraft/lang/ru_RU.lang":{},"minecraft/sounds/a.ogg":{}}}"#);
        let game = GameLangs::read(&root, "1.8.9-forge").unwrap();
        assert_eq!(game.pick("tr-TR").as_deref(), Some("tr_TR"));
        assert_eq!(game.pick("en-GB").as_deref(), Some("en_US"));
        assert!(GameLangs::read(&root, "нет такой").is_none());
        let _ = std::fs::remove_dir_all(&root);
    }
}
