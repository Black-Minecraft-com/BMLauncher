use std::path::Path;

use crate::launcher::java_resolve::JavaSource;
use crate::launcher::launcher_log;
use crate::launcher::mod_requires;

use super::describe::describe;
use super::diagnosis::{CrashKind, Diagnosis, Finding, Sure};
#[cfg(test)]
use super::jar_book::JarBook;
use super::loaders::log_needs;
use super::excerpt::excerpt;
use super::mods::{listing, manifest_projects};
use super::search::Search;
use super::steps::{Memory, Room};
use super::story::Story;
use super::worlds;

pub(super) struct Scene<'a> {
    pub(super) row_id: &'a str,
    pub(super) game_dir: &'a Path,
    pub(super) loader: Option<&'a str>,
    pub(super) game: Option<&'a str>,
    pub(super) lines: &'a [String],
    pub(super) has_report: bool,
    pub(super) code: i32,
    pub(super) quick: bool,
    pub(super) tweaked: bool,
    pub(super) locked: bool,
    pub(super) boxed: bool,
    pub(super) memory: Memory,
    pub(super) java_source: JavaSource,
    pub(super) java_path: &'a Path,
}

fn blames_args(s: &Scene, story: &Story, found: Option<&Finding>) -> bool {
    if !s.tweaked || s.code == 0 || !s.quick {
        return false;
    }
    match found.and_then(|f| f.kind) {
        None => !story.in_menu && !story.stopped_calmly,
        Some(CrashKind::BadJava | CrashKind::Unknown) => true,
        _ => false,
    }
}

const DENIED: &[&str] = &["Отказано в доступе", "Access is denied", "AccessDeniedException"];

fn door_was_shut(s: &Scene, story: &Story) -> bool {
    s.boxed && s.code != 0 && story.fatal.iter().any(|l| DENIED.iter().any(|d| l.contains(d)))
}

pub(super) fn examine(s: &Scene) -> Option<Diagnosis> {
    let search = Search {
        game_dir: s.game_dir,
        loader: s.loader,
        game: s.game,
        story: Story::read(s.lines),
        code: s.code,
        quick: s.quick,
        own_java: s.java_source == JavaSource::Chosen,
        jars: Default::default(),
    };
    let mut found = search.run(s.has_report);
    if blames_args(s, &search.story, found.as_ref().map(|(f, _)| f)) {
        found = Some((Finding::with(CrashKind::LaunchArgs, Sure::Likely), 0));
    }
    if found.is_some() && door_was_shut(s, &search.story) {
        found = Some((Finding::with(CrashKind::Sandbox, Sure::Likely), 0));
    }
    let (finding, others) = found?;
    let book = search.book();
    let mut diag = describe(s.row_id, book, &manifest_projects(s.game_dir), finding);
    diag.others = others;
    diag.locked = s.locked;
    let jars = mod_requires::scan(s.game_dir);
    match diag.kind {
        CrashKind::MissingDependency | CrashKind::OutdatedDependency => {
            diag.needs = log_needs(&search.story.lines, s.loader == Some("quilt"));
            for n in diag.needs.iter_mut().filter(|n| n.have.is_none()) {
                n.have = book.version_of(&n.id);
            }
            mod_requires::merge(&mut diag.needs, mod_requires::check(&jars, s.loader));
        }
        CrashKind::Shaders => diag.path = crate::launcher::packs::active_shader(s.game_dir),
        CrashKind::BrokenWorld => diag.world = worlds::which(s.game_dir, &search.story.lines),
        CrashKind::Java | CrashKind::JavaTooNew | CrashKind::BadJava => {
            diag.java_source = Some(s.java_source);
            diag.java_path = Some(s.java_path.display().to_string());
            launcher_log::append_line(&format!("Пиксель-доктор: похоже, дело в Java ({:?}, {})", s.java_source, s.java_path.display()));
        }
        _ => {}
    }
    let room = Room { game_dir: s.game_dir, loader: s.loader, jars: &jars, memory: s.memory, tweaked: s.tweaked, locked: s.locked };
    diag.steps = room.plan(&diag);
    diag.log = excerpt(&search.story, &diag);
    diag.mods_seen = listing(s.game_dir);
    Some(diag)
}

#[cfg(test)]
pub(super) fn blank(row_id: &str, f: Finding) -> Diagnosis {
    describe(row_id, &JarBook { cards: Vec::new() }, &Default::default(), f)
}
