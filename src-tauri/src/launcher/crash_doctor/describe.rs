use std::collections::HashMap;

use super::diagnosis::{CrashKind, Diagnosis, Finding};
use super::jar_book::JarBook;

fn meet_mod(f: &mut Finding, book: &JarBook) {
    let named = f.mod_file.as_deref().and_then(|file| book.by_file(file));
    let known = named.or_else(|| f.mod_id.as_deref().and_then(|id| book.by_id(id).or_else(|| book.by_label(id))));
    let known = known.or_else(|| f.mod_name.as_deref().and_then(|name| book.by_label(name)));
    let Some(card) = known else { return };
    let own = card.mods.iter().find(|(id, _)| f.mod_id.as_deref().is_some_and(|m| id.eq_ignore_ascii_case(m)));
    let own = own.or_else(|| card.mods.first());
    f.mod_file = Some(card.file.clone());
    if let Some((id, name)) = own {
        let nested = f.mod_id.as_deref().is_some_and(|m| book.by_label(m).is_none() && book.by_id(m).is_some());
        if !nested {
            f.mod_id = Some(id.clone());
        }
        f.mod_name = f.mod_name.take().or_else(|| name.clone());
    }
    if f.mod_name.is_none() {
        f.mod_name = card.name();
    }
}

fn meet_dependency(f: &mut Finding, book: &JarBook) {
    let Some(id) = f.dep_id.as_deref() else { return };
    let Some(card) = book.by_id(id).or_else(|| book.by_label(id)) else { return };
    let own = card.mods.iter().find(|(m, name)| m.eq_ignore_ascii_case(id) || name.as_deref() == Some(id));
    if let Some((id, name)) = own {
        f.dep_name = f.dep_name.take().or_else(|| name.clone());
        f.dep_id = Some(id.clone());
    }
}

pub(super) fn describe(row_id: &str, book: &JarBook, projects: &HashMap<String, String>, mut f: Finding) -> Diagnosis {
    meet_mod(&mut f, book);
    meet_dependency(&mut f, book);
    if f.kind == Some(CrashKind::OutdatedDependency) && f.have.is_none() {
        f.have = f.dep_id.as_deref().and_then(|id| book.version_of(id));
    }
    Diagnosis {
        row_id: row_id.to_string(),
        kind: f.kind.unwrap_or(CrashKind::Unknown),
        sure: f.sure,
        others: 0,
        locked: false,
        project_id: f.mod_file.as_deref().and_then(|file| projects.get(file).cloned()),
        mod_file: f.mod_file,
        mod_name: f.mod_name,
        dependency_id: f.dep_id,
        dependency_name: f.dep_name,
        mod_id: f.mod_id,
        need: f.need,
        have: f.have,
        path: f.path,
        world: f.world,
        flaw: f.flaw,
        java: f.java,
        java_source: None,
        java_path: None,
        needs: Vec::new(),
        steps: Vec::new(),
        tried: 0,
        refused: false,
        log: Vec::new(),
        mods_seen: Vec::new(),
    }
}
