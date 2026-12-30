use std::path::{Path, PathBuf};

use crate::launcher::game_langs::GameLangs;
use crate::launcher::instances;
use crate::launcher::play_stats;
use crate::launcher::transfer_prefs::{TransferPrefs, KEEP_LANG};

pub const OPTIONS_FILE: &str = "options.txt";

const CONTROL_KEYS: &[&str] = &[
    "mouseSensitivity",
    "invertYMouse",
    "autoJump",
    "toggleCrouch",
    "toggleSprint",
    "rawMouseInput",
    "mouseWheelSensitivity",
    "discrete_mouse_scroll",
    "touchscreen",
];

pub struct GameOptions {
    lines: Vec<(String, String)>,
}

impl GameOptions {
    pub fn read(game_dir: &Path) -> Option<Self> {
        let raw = std::fs::read_to_string(game_dir.join(OPTIONS_FILE)).ok()?;
        let lines = raw
            .lines()
            .filter_map(|l| l.split_once(':'))
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect::<Vec<_>>();
        (!lines.is_empty()).then_some(Self { lines })
    }

    pub fn pairs(&self) -> impl Iterator<Item = (&str, &str)> {
        self.lines.iter().map(|(k, v)| (k.as_str(), v.as_str()))
    }

    pub fn get(&self, key: &str) -> Option<&str> {
        self.lines.iter().find(|(k, _)| k == key).map(|(_, v)| v.as_str())
    }

    pub fn put(&mut self, key: &str, value: String) {
        match self.lines.iter_mut().find(|(k, _)| k == key) {
            Some(slot) => slot.1 = value,
            None => self.lines.push((key.to_string(), value)),
        }
    }

    pub fn from_lines(lines: Vec<(String, String)>) -> Self {
        Self { lines }
    }

    pub fn controls(&self) -> Vec<(String, String)> {
        self.lines.iter().filter(|(k, _)| Self::is_control(k)).cloned().collect()
    }

    pub fn modern_keys(&self) -> Option<bool> {
        let keys: Vec<&str> = self.lines.iter().filter(|(k, _)| k.starts_with("key_")).map(|(_, v)| v.as_str()).collect();
        if keys.iter().any(|v| v.parse::<i64>().is_ok()) {
            return Some(false);
        }
        keys.iter().any(|v| v.starts_with("key.")).then_some(true)
    }

    pub fn differences(&self, other: &GameOptions) -> usize {
        other
            .lines
            .iter()
            .filter(|(k, _)| Self::is_control(k))
            .filter(|(k, v)| self.get(k) != Some(v.as_str()))
            .count()
    }

    pub fn is_control(key: &str) -> bool {
        key.starts_with("key_") || CONTROL_KEYS.contains(&key)
    }

    pub fn has_controls(&self) -> bool {
        self.lines.iter().any(|(k, _)| Self::is_control(k))
    }

    pub fn take_from(&mut self, other: &GameOptions, pick: impl Fn(&str) -> bool) {
        for (key, value) in other.lines.iter().filter(|(k, _)| pick(k) && k != "version") {
            match self.lines.iter_mut().find(|(k, _)| k == key) {
                Some(slot) => slot.1 = value.clone(),
                None => self.lines.push((key.clone(), value.clone())),
            }
        }
    }

    pub fn only(other: &GameOptions, pick: impl Fn(&str) -> bool) -> Self {
        let lines = other
            .lines
            .iter()
            .filter(|(k, _)| k == "version" || pick(k))
            .cloned()
            .collect();
        Self { lines }
    }

    pub fn write(&self, game_dir: &Path) -> Result<(), String> {
        std::fs::create_dir_all(game_dir).map_err(|e| e.to_string())?;
        let body: String = self.lines.iter().map(|(k, v)| format!("{k}:{v}\n")).collect();
        let path = game_dir.join(OPTIONS_FILE);
        let tmp = game_dir.join(".options.txt.part");
        std::fs::write(&tmp, body).map_err(|e| e.to_string())?;
        std::fs::rename(&tmp, &path).map_err(|e| e.to_string())
    }
}

pub struct ControlsSeed;

impl ControlsSeed {
    fn source(exclude: &Path) -> Option<GameOptions> {
        if let Some(mine) = crate::launcher::controls_profile::saved_options() {
            return Some(mine);
        }
        let mut stats: Vec<_> = play_stats::load_all().into_iter().filter(|(_, s)| s.last_played > 0).collect();
        stats.sort_by_key(|(_, s)| std::cmp::Reverse(s.last_played));
        stats
            .into_iter()
            .filter_map(|(row_id, _)| instances::existing_game_dir(&row_id))
            .filter(|dir| !same_dir(dir, exclude))
            .filter_map(|dir| GameOptions::read(&dir))
            .find(GameOptions::has_controls)
    }

    pub fn apply(game_dir: &Path, only_if_fresh: bool, version: &str) {
        let prefs = TransferPrefs::load();
        let current = GameOptions::read(game_dir);
        if only_if_fresh && current.is_some() {
            return;
        }
        let mut next = current.unwrap_or_else(|| GameOptions::from_lines(Vec::new()));
        let mut touched = false;
        if prefs.copy_controls_to_new {
            if let Some(source) = Self::source(game_dir) {
                next.take_from(&source, GameOptions::is_control);
                touched = true;
            }
        }
        touched |= Self::look(&mut next, &prefs, version, GameLangs::of_version(version).as_ref());
        if touched {
            let _ = next.write(game_dir);
        }
    }

    fn lang(prefs: &TransferPrefs, game: GameVersion, langs: Option<&GameLangs>) -> Option<String> {
        let wanted = match prefs.new_game_lang.as_deref() {
            Some(KEEP_LANG) => return None,
            Some(code) => vec![code.to_string()],
            None => prefs.launcher_langs.clone(),
        };
        wanted.iter().find_map(|tag| match langs {
            Some(langs) => langs.pick(tag),
            None => Some(tag.to_ascii_lowercase().replace('-', "_")).filter(|c| c == "rpr" || c.contains('_') && valid_lang(c)).and_then(|c| game.lang_code(&c)),
        })
    }

    pub fn look(options: &mut GameOptions, prefs: &TransferPrefs, version: &str, langs: Option<&GameLangs>) -> bool {
        let game = GameVersion::parse(version);
        let mut touched = false;
        if let Some(code) = Self::lang(prefs, game, langs) {
            options.put("lang", code);
            touched = true;
        }
        if prefs.skip_welcome && game.has_welcome_screen() {
            options.put("onboardAccessibility", "false".into());
            touched = true;
        }
        if let Some(scale) = prefs.new_gui_scale.filter(|s| *s <= 6) {
            options.put("guiScale", scale.to_string());
            touched = true;
        }
        touched
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GameVersion {
    major: u32,
    minor: u32,
    known: bool,
}

impl GameVersion {
    pub fn parse(id: &str) -> Self {
        let head = id.split(['-', ' ', '_']).next().unwrap_or_default();
        let mut parts = head.split('.').map(|p| p.parse::<u32>().ok());
        match (parts.next().flatten(), parts.next().flatten()) {
            (Some(major), Some(minor)) => Self { major, minor, known: true },
            _ => Self { major: 0, minor: 0, known: false },
        }
    }

    fn at_least(&self, major: u32, minor: u32) -> bool {
        self.known && (self.major, self.minor) >= (major, minor)
    }

    pub fn has_welcome_screen(&self) -> bool {
        self.at_least(1, 19)
    }

    pub fn lang_code(&self, lang: &str) -> Option<String> {
        if !self.known {
            return None;
        }
        if lang == "rpr" && !self.at_least(1, 13) {
            return None;
        }
        if self.at_least(1, 11) {
            return Some(lang.to_string());
        }
        Some(match lang.split_once('_') {
            Some((a, b)) => format!("{a}_{}", b.to_ascii_uppercase()),
            None => lang.to_string(),
        })
    }
}

pub fn valid_lang(code: &str) -> bool {
    let (a, b) = code.split_once('_').unwrap_or((code, ""));
    (2..=3).contains(&a.len()) && a.bytes().all(|c| c.is_ascii_lowercase()) && (b.is_empty() || (b.len() <= 3 && b.bytes().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit())))
}

fn canonical(p: &Path) -> PathBuf {
    std::fs::canonicalize(p).unwrap_or_else(|_| p.to_path_buf())
}

pub fn same_dir(a: &Path, b: &Path) -> bool {
    canonical(a) == canonical(b)
}

#[cfg(test)]
mod look_tests {
    use super::*;

    fn prefs() -> TransferPrefs {
        TransferPrefs { new_game_lang: Some("ru_ru".into()), new_gui_scale: Some(2), ..TransferPrefs::default() }
    }

    #[test]
    fn modern_game_gets_lang_scale_and_no_welcome() {
        let mut o = GameOptions::from_lines(Vec::new());
        assert!(ControlsSeed::look(&mut o, &prefs(), "26.4-forge", None));
        assert_eq!(o.get("lang"), Some("ru_ru"));
        assert_eq!(o.get("guiScale"), Some("2"));
        assert_eq!(o.get("onboardAccessibility"), Some("false"));
    }

    #[test]
    fn old_game_gets_old_lang_and_no_welcome_key() {
        let mut o = GameOptions::from_lines(Vec::new());
        ControlsSeed::look(&mut o, &prefs(), "1.8.9", None);
        assert_eq!(o.get("lang"), Some("ru_RU"));
        assert_eq!(o.get("onboardAccessibility"), None);
        let mut o = GameOptions::from_lines(Vec::new());
        ControlsSeed::look(&mut o, &prefs(), "1.12.2-forge", None);
        assert_eq!(o.get("lang"), Some("ru_ru"));
        assert_eq!(o.get("onboardAccessibility"), None);
    }

    #[test]
    fn launcher_lang_is_the_default_and_a_choice_wins() {
        let lang = |chosen: Option<&str>| {
            let prefs = TransferPrefs { new_game_lang: chosen.map(Into::into), launcher_langs: vec!["ru-RU".into()], ..TransferPrefs::default() };
            let mut o = GameOptions::from_lines(Vec::new());
            ControlsSeed::look(&mut o, &prefs, "26.4", None);
            o.get("lang").map(str::to_string)
        };
        assert_eq!(lang(None).as_deref(), Some("ru_ru"));
        assert_eq!(lang(Some("de_de")).as_deref(), Some("de_de"));
        assert_eq!(lang(Some("keep")), None);
    }

    #[test]
    fn game_language_unknown_to_the_launcher_is_still_set() {
        let game = GameLangs::from_names(&["en_us", "tr_tr"]);
        let prefs = TransferPrefs { launcher_langs: vec!["tr-TR".into(), "en-US".into()], ..TransferPrefs::default() };
        let mut o = GameOptions::from_lines(Vec::new());
        ControlsSeed::look(&mut o, &prefs, "26.4", Some(&game));
        assert_eq!(o.get("lang"), Some("tr_tr"));
    }

    #[test]
    fn unknown_lang_is_skipped_quietly() {
        let game = GameLangs::from_names(&["en_us", "ru_ru"]);
        for launcher_langs in [vec![], vec!["непонятно".to_string()], vec!["sw-KE".to_string()], vec![String::new()]] {
            let prefs = TransferPrefs { launcher_langs, ..TransferPrefs::default() };
            let mut o = GameOptions::from_lines(Vec::new());
            ControlsSeed::look(&mut o, &prefs, "26.4", Some(&game));
            assert_eq!(o.get("lang"), None);
        }
    }

    #[test]
    fn unknown_version_leaves_lang_alone() {
        let mut o = GameOptions::from_lines(Vec::new());
        ControlsSeed::look(&mut o, &prefs(), "weird", None);
        assert_eq!(o.get("lang"), None);
        assert_eq!(o.get("guiScale"), Some("2"));
    }
}
