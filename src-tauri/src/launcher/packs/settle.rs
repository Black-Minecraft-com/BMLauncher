use std::path::Path;

use super::look::{PackLook, look};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum PackKind {
    Resource,
    Shader,
    Data,
}

impl PackKind {
    pub(crate) fn of_folder(folder: &str) -> Option<Self> {
        match folder {
            "resourcepacks" => Some(Self::Resource),
            "shaderpacks" => Some(Self::Shader),
            _ if folder.ends_with("/datapacks") => Some(Self::Data),
            _ => None,
        }
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub(crate) struct Settled {
    pub(crate) kind: PackKind,
    pub(crate) file_name: String,
    pub(crate) land: bool,
}

fn real_kind(asked: PackKind, seen: &PackLook) -> Result<PackKind, String> {
    let is_pack = seen.root.is_some();
    match asked {
        PackKind::Resource if is_pack && seen.assets => Ok(PackKind::Resource),
        PackKind::Resource if is_pack && seen.data => Err("Это датапак, а не ресурс-пак. Он ставится внутрь мира, поищи его во вкладке датапаков".into()),
        PackKind::Resource if !is_pack && seen.shaders => Ok(PackKind::Shader),
        PackKind::Resource if is_pack => Ok(PackKind::Resource),
        PackKind::Shader if seen.shaders => Ok(PackKind::Shader),
        PackKind::Shader if is_pack && seen.assets => Ok(PackKind::Resource),
        PackKind::Data if is_pack && seen.data => Ok(PackKind::Data),
        PackKind::Data if is_pack && seen.assets => Err("Это ресурс-пак, а не датапак. Поищи его во вкладке ресурс-паков".into()),
        PackKind::Data if is_pack => Ok(PackKind::Data),
        _ => Err("Внутри файла нет пака, игра его не увидит. Попробуй другую версию или другой пак".into()),
    }
}

fn lift(path: &Path, root: &str) -> Result<(), String> {
    let fail = |e: String| format!("Не получилось разобрать архив пака: {e}");
    let mut from = zip::ZipArchive::new(std::fs::File::open(path).map_err(|e| fail(e.to_string()))?).map_err(|e| fail(e.to_string()))?;
    let part = path.with_extension("lift");
    let mut to = zip::ZipWriter::new(std::fs::File::create(&part).map_err(|e| fail(e.to_string()))?);
    for i in 0..from.len() {
        let entry = from.by_index_raw(i).map_err(|e| fail(e.to_string()))?;
        let name = entry.name().map_err(|e| fail(e.to_string()))?.replace('\\', "/");
        let Some(inner) = name.strip_prefix(root).filter(|n| !n.is_empty() && !n.ends_with('/')).map(str::to_string) else { continue };
        to.raw_copy_file_rename(entry, inner).map_err(|e| fail(e.to_string()))?;
    }
    to.finish().map_err(|e| fail(e.to_string()))?;
    drop(from);
    std::fs::rename(&part, path).map_err(|e| fail(e.to_string()))
}

pub(crate) fn settle(asked: PackKind, path: &Path, file_name: &str) -> Result<Settled, String> {
    let seen = look(path).map_err(|_| "Архив пака повреждён, попробуй скачать ещё раз".to_string())?;
    let kind = real_kind(asked, &seen)?;
    if kind != PackKind::Shader && seen.nested() {
        lift(path, seen.root.as_deref().unwrap_or_default())?;
    }
    let is_zip = file_name.to_ascii_lowercase().ends_with(".zip");
    let file_name = if is_zip { file_name.to_string() } else { format!("{}.zip", file_name.strip_suffix(".jar").unwrap_or(file_name)) };
    Ok(Settled { kind, file_name, land: seen.land })
}

pub(crate) fn mend(path: &Path, spare: &Path) -> Result<(), String> {
    let seen = look(path).map_err(|_| "Архив пака повреждён, попробуй скачать ещё раз".to_string())?;
    if !seen.nested() {
        return Ok(());
    }
    std::fs::create_dir_all(spare).map_err(|e| e.to_string())?;
    std::fs::copy(path, spare.join(path.file_name().unwrap_or_default())).map_err(|e| format!("Не получилось сохранить старый файл пака: {e}"))?;
    lift(path, seen.root.as_deref().unwrap_or_default())
}

pub(crate) fn baked_into(world: &Path, pack: &Path) -> bool {
    let when = |p: &Path| p.metadata().and_then(|m| m.modified()).ok();
    let opened_since = match (when(&world.join("level.dat")), when(pack)) {
        (Some(level), Some(pack)) => level > pack,
        _ => true,
    };
    opened_since && look(pack).is_ok_and(|p| p.land)
}
