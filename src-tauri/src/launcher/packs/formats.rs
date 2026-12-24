use std::io::Read;
use std::path::Path;
use std::sync::OnceLock;

use serde_json::Value;

use crate::launcher::home;
use crate::launcher::paths;

pub(crate) type Format = (u32, u32);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Side {
    Resource,
    Data,
}

type Row = (String, Format, Format);

fn table() -> &'static [Row] {
    static T: OnceLock<Vec<Row>> = OnceLock::new();
    T.get_or_init(|| serde_json::from_str(include_str!("formats.json")).unwrap_or_default())
}

pub(super) fn from_table(game: &str, side: Side) -> Option<Format> {
    let (_, resource, data) = table().iter().find(|(id, _, _)| id == game)?;
    Some(if side == Side::Resource { *resource } else { *data })
}

pub(super) fn from_version_json(v: &Value, side: Side) -> Option<Format> {
    let number = |v: &Value| v.as_u64().and_then(|n| u32::try_from(n).ok());
    let pack = &v["pack_version"];
    if let Some(n) = number(pack) {
        return Some((n, 0));
    }
    let name = if side == Side::Resource { "resource" } else { "data" };
    if let Some(n) = number(&pack[name]) {
        return Some((n, 0));
    }
    Some((number(&pack[format!("{name}_major")])?, number(&pack[format!("{name}_minor")]).unwrap_or(0)))
}

fn from_jar(jar: &Path, side: Side) -> Option<Format> {
    let mut zip = zip::ZipArchive::new(std::fs::File::open(jar).ok()?).ok()?;
    let mut text = String::new();
    zip.by_name("version.json").ok()?.take(64 * 1024).read_to_string(&mut text).ok()?;
    from_version_json(&serde_json::from_str(&text).ok()?, side)
}

pub(crate) fn wanted(game: &str, side: Side) -> Option<Format> {
    from_table(game, side).or_else(|| {
        let home = home::load_home().ok()?;
        from_jar(&paths::version_jar_path(game, home.minecraft_directory.as_deref()).ok()?, side)
    })
}
