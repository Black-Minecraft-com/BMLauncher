use std::sync::OnceLock;

use serde::Deserialize;

use super::diagnosis::{CrashKind, Finding, Sure};
use super::jar_book::JarBook;

#[derive(Deserialize)]
#[allow(dead_code)]
pub(super) struct Sign {
    pub(super) id: String,
    pub(super) kind: CrashKind,
    any: Vec<String>,
    #[serde(default)]
    also: Vec<String>,
    sure: Sure,
    pub(super) source: String,
}

#[derive(Deserialize)]
#[allow(dead_code)]
pub(super) struct NativeLib {
    starts: String,
    #[serde(default)]
    ends: String,
    who: String,
    kind: CrashKind,
    pub(super) source: String,
}

#[derive(Deserialize)]
#[allow(dead_code)]
pub(super) struct Feud {
    drop: String,
    with: String,
    pub(super) source: String,
}

pub(super) fn signs() -> &'static [Sign] {
    static S: OnceLock<Vec<Sign>> = OnceLock::new();
    S.get_or_init(|| serde_json::from_str(include_str!("knowledge/signs.json")).unwrap_or_default())
}

pub(super) fn natives() -> &'static [NativeLib] {
    static S: OnceLock<Vec<NativeLib>> = OnceLock::new();
    S.get_or_init(|| serde_json::from_str(include_str!("knowledge/natives.json")).unwrap_or_default())
}

pub(super) fn feuds() -> &'static [Feud] {
    static S: OnceLock<Vec<Feud>> = OnceLock::new();
    S.get_or_init(|| serde_json::from_str(include_str!("knowledge/conflicts.json")).unwrap_or_default())
}

impl Sign {
    fn seen(&self, lines: &[String]) -> bool {
        lines.iter().any(|l| self.any.iter().any(|a| l.contains(a.as_str())))
            && self.also.iter().all(|a| lines.iter().any(|l| l.contains(a.as_str())))
    }
}

pub(super) fn find_sign(lines: &[String], wanted: impl Fn(CrashKind) -> bool) -> Option<Finding> {
    signs().iter().filter(|s| wanted(s.kind)).find(|s| s.seen(lines)).map(|s| Finding::with(s.kind, s.sure))
}

pub(super) fn find_native(lines: &[String]) -> Option<Finding> {
    let at = lines.iter().position(|l| l.contains("Problematic frame"))?;
    let frame = lines[at..(at + 2).min(lines.len())].iter().rev().find(|l| l.contains('['))?;
    let lib = frame[frame.find('[')? + 1..].split(['+', ']']).next()?.trim().to_string();
    let known = natives().iter().find(|n| {
        let lower = lib.to_ascii_lowercase();
        lower.starts_with(&n.starts.to_ascii_lowercase()) && lower.ends_with(n.ends.as_str())
    })?;
    let mut f = Finding::with(known.kind, Sure::Likely);
    f.dep_id = Some(known.who.clone());
    f.dep_name = Some(known.who.clone());
    Some(f)
}

pub(super) fn find_feud(book: &JarBook, blamed: Option<&str>) -> Option<Finding> {
    feuds().iter().find_map(|feud| {
        let drop = book.named(&feud.drop)?;
        let with = book.named(&feud.with)?;
        if blamed.is_some_and(|file| file != drop.file && file != with.file) {
            return None;
        }
        let mut f = Finding::with(CrashKind::Conflict, if blamed.is_some() { Sure::Likely } else { Sure::Guess });
        f.mod_file = Some(drop.file.clone());
        f.mod_id = drop.id().map(str::to_string);
        f.mod_name = drop.name();
        f.dep_id = Some(feud.with.clone());
        f.dep_name = with.name();
        Some(f)
    })
}
