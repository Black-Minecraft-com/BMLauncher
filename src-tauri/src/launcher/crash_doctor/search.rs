use std::cell::OnceCell;
use std::path::Path;

use crate::launcher::mod_requires::{self, ModJar};

use super::blame::{find_in_trace, find_mixin, find_section, find_suspected, find_ticking};
use super::causes::{find_bad_java, find_corrupt, find_java, find_java_too_new, find_memory};
use super::configs::find_config;
use super::diagnosis::{CrashKind, Finding, Sure};
use super::jar_book::JarBook;
use super::loaders::{find_fabric, find_forge, finding_of_need};
use super::packs::{closed_world, find_closed_world, find_cycle, find_resource_pack};
use super::server_exit::find_disconnect;
use super::signs::{find_feud, find_native, find_sign};
use super::story::Story;
use super::words;

pub(super) struct Search<'a> {
    pub(super) game_dir: &'a Path,
    pub(super) loader: Option<&'a str>,
    pub(super) game: Option<&'a str>,
    pub(super) story: Story,
    pub(super) code: i32,
    pub(super) quick: bool,
    pub(super) own_java: bool,
    pub(super) jars: OnceCell<JarBook>,
}

fn order(kind: Option<CrashKind>) -> u8 {
    match kind {
        Some(CrashKind::CorruptFile) => 0,
        Some(CrashKind::DuplicateMod) => 1,
        Some(CrashKind::WrongLoader) => 2,
        Some(CrashKind::Java) => 3,
        Some(CrashKind::WrongVersion) => 4,
        Some(CrashKind::Conflict) => 5,
        _ => 6,
    }
}

fn is_need(f: &Finding) -> bool {
    matches!(f.kind, Some(CrashKind::MissingDependency | CrashKind::OutdatedDependency))
}

fn count_others(all: &[Finding]) -> usize {
    let mut separate: Vec<String> = Vec::new();
    for f in all {
        let key = if is_need(f) { "needs".into() } else { format!("{:?}{:?}{:?}", f.kind, f.mod_id, f.mod_file) };
        if !separate.contains(&key) {
            separate.push(key);
        }
    }
    separate.len().saturating_sub(1)
}

fn first_of(mut all: Vec<Finding>) -> Option<(Finding, usize)> {
    let others = count_others(&all);
    all.sort_by_key(|f| order(f.kind));
    all.into_iter().next().map(|f| (f, others))
}

pub(super) fn on_disk(game_dir: &Path, loader: Option<&str>, game: Option<&str>, book: &JarBook) -> Option<Finding> {
    loader?;
    let jars: Vec<ModJar> = mod_requires::scan(game_dir);
    if let Some(card) = book.cards.iter().find(|c| !c.readable) {
        return Some(Finding { mod_file: Some(card.file.clone()), ..Finding::with(CrashKind::CorruptFile, Sure::Likely) });
    }
    if let Some(c) = mod_requires::clashes(&jars, loader).into_iter().next() {
        let mut f = Finding::by_mod(CrashKind::Conflict, Sure::Likely, &c.id);
        f.mod_file = Some(c.file);
        f.dep_id = Some(c.with);
        return Some(f);
    }
    if let Some(m) = game.and_then(|g| mod_requires::misfits(&jars, loader, g).into_iter().next()) {
        let mut f = Finding::by_mod(CrashKind::WrongVersion, Sure::Likely, &m.id);
        f.mod_file = Some(m.file);
        f.dep_id = Some("minecraft".into());
        f.need = Some(m.need);
        f.have = game.map(str::to_string);
        return Some(f);
    }
    mod_requires::check(&jars, loader).first().map(|n| Finding { sure: Sure::Likely, ..finding_of_need(n) })
}

impl Search<'_> {
    pub(super) fn book(&self) -> &JarBook {
        self.jars.get_or_init(|| JarBook::open(self.game_dir))
    }

    fn closed_world(&self) -> Option<Finding> {
        closed_world(&self.story.lines).map(|zone| find_closed_world(self.game_dir, self.game, zone, self.book()))
    }

    fn loading(&self) -> Vec<Finding> {
        let lines = &self.story.lines;
        let mut all = find_fabric(lines);
        all.extend(find_forge(lines));
        all.extend(words::missing(lines));
        all.extend(words::find_files(lines));
        all.extend(find_corrupt(&self.story.fatal));
        all
    }

    fn machine(&self) -> Option<Finding> {
        let zone = &self.story.fatal;
        let environment = |k| !matches!(k, CrashKind::Shaders | CrashKind::BrokenWorld);
        find_sign(zone, environment)
            .or_else(|| find_bad_java(zone))
            .or_else(|| find_java(zone))
            .or_else(|| find_java_too_new(zone).filter(|_| self.own_java))
            .or_else(|| find_memory(zone))
            .or_else(|| find_native(zone))
    }

    fn inside_game(&self, book: &JarBook) -> Option<Finding> {
        let zone = &self.story.fatal;
        let named = words::find_named(zone);
        if let Some(f) = self.closed_world().or_else(|| find_cycle(zone, book)).or_else(|| find_resource_pack(self.game_dir, zone)) {
            return Some(f);
        }
        if let Some(f) = find_config(self.game_dir, zone, named.as_ref()) {
            return Some(f);
        }
        let helpers = mod_requires::needed_files(&mod_requires::scan(self.game_dir), self.loader);
        named
            .or_else(|| find_sign(zone, |k| k == CrashKind::Shaders))
            .or_else(|| find_mixin(&self.story, book))
            .or_else(|| find_sign(zone, |k| k == CrashKind::BrokenWorld))
            .or_else(|| find_in_trace(&self.story, book, &helpers))
            .or_else(|| find_ticking(&self.story, book))
            .or_else(|| find_suspected(&self.story, book))
            .or_else(|| find_section(&self.story, book))
            .or_else(|| self.odd_creature())
    }

    fn odd_creature(&self) -> Option<Finding> {
        let odd = |l: &String| l.contains("Description: Ticking entity") || l.contains("Description: Ticking block entity");
        self.story.fatal.iter().any(odd).then(|| Finding::with(CrashKind::BrokenWorld, Sure::Guess))
    }

    fn vanished(&self) -> bool {
        !self.story.stopped_calmly && !(self.story.in_menu && self.code == 1)
    }

    pub(super) fn run(&self, has_report: bool) -> Option<(Finding, usize)> {
        if self.code == 0 {
            if let Some(f) = find_disconnect(&self.story.lines) {
                return Some((f, 0));
            }
            if let Some(f) = self.closed_world() {
                return Some((f, 0));
            }
            if self.story.in_menu && !self.story.load_failed {
                return None;
            }
            return first_of(self.loading()).filter(|(f, _)| f.stops_loading() || f.is_about_server());
        }
        if let Some(found) = first_of(self.loading()) {
            if found.0.kind != Some(CrashKind::CorruptFile) || find_sign(&self.story.fatal, |k| k == CrashKind::Antivirus).is_none() {
                return Some(found);
            }
        }
        if let Some(mut f) = self.machine() {
            if f.kind == Some(CrashKind::Antivirus) {
                f.mod_file = self.story.fatal.iter().find_map(|l| super::text::jar_name(l));
            }
            return Some((f, 0));
        }
        let book = self.book();
        let found = self.inside_game(book);
        if let Some(f) = found {
            let feud = (f.kind == Some(CrashKind::ModError)).then(|| find_feud(book, f.mod_file.as_deref())).flatten().filter(|_| f.sure != Sure::Sure);
            return Some((feud.unwrap_or(f), 0));
        }
        if self.quick {
            if let Some(f) = on_disk(self.game_dir, self.loader, self.game, book) {
                return Some((f, 0));
            }
        }
        let crashed = super::output::looks_crashed(&self.story.lines, has_report);
        if !crashed && !self.vanished() {
            return None;
        }
        Some((find_feud(book, None).unwrap_or_else(|| Finding::with(CrashKind::Unknown, Sure::Guess)), 0))
    }
}
