use crate::launcher::mod_requires;

use super::diagnosis::{CrashKind, Finding, Sure};
use super::jar_book::{JarBook, JarCard};
use super::story::Story;
use super::text::{mod_token, name_and_id};

const GAME: &[&str] = &["minecraft", "java", "fabricloader", "fabric-loader", "forge", "neoforge", "quilt_loader", "unknown", "mixinextras"];

fn is_base(id: &str) -> bool {
    GAME.contains(&id) || mod_requires::fabric_api_module(id)
}

fn of_card(card: &JarCard, sure: Sure) -> Finding {
    let mut f = Finding::with(CrashKind::ModError, sure);
    f.mod_id = card.id().map(str::to_string);
    f.mod_name = card.name();
    f.mod_file = Some(card.file.clone());
    f
}

fn told(book: &JarBook, id: &str, sure: Sure) -> Finding {
    match book.by_id(id) {
        Some(card) => of_card(card, sure),
        None => Finding::by_mod(CrashKind::ModError, sure, id),
    }
}

fn mixin_config(l: &str) -> Option<&str> {
    l.split(|c: char| c.is_whitespace() || matches!(c, '[' | ']' | '(' | ')' | '\'' | '"' | ',' | ':'))
        .find(|w| w.ends_with(".json") && w.contains("mixin"))
        .or_else(|| {
            let rest = &l[l.find("in config [")? + "in config [".len()..];
            rest.split(']').next()
        })
}

pub(super) fn find_mixin(story: &Story, book: &JarBook) -> Option<Finding> {
    const FAILED: &[&str] = &["FAILED during", "njection failure", "Injection validation failed", "Mixin apply for mod", "MixinApplyError", "InvalidInjectionException", "InvalidMixinException"];
    let lines: Vec<&String> = story.fatal.iter().filter(|l| l.contains("ixin") && FAILED.iter().any(|w| l.contains(w))).collect();
    for l in lines.iter().rev() {
        let direct = ["from mod ", "Mixin apply for mod "].iter().find_map(|k| l.find(k).and_then(|p| mod_token(&l[p + k.len()..])));
        if let Some(id) = direct.filter(|id| !is_base(id)) {
            return Some(told(book, &id, Sure::Likely));
        }
        if let Some(card) = mixin_config(l).and_then(|c| book.by_mixin(c)) {
            return Some(of_card(card, Sure::Likely));
        }
    }
    None
}

pub(super) fn find_suspected(story: &Story, book: &JarBook) -> Option<Finding> {
    for (i, l) in story.fatal.iter().enumerate() {
        let Some(p) = l.find("Suspected Mod") else { continue };
        let Some(colon) = l[p..].find(':') else { continue };
        let mut list = l[p + colon + 1..].trim();
        if list.is_empty() {
            list = story.fatal.get(i + 1).map(|x| x.trim()).unwrap_or_default();
        }
        let named = list.split(", ").filter_map(|one| name_and_id(one.trim())).find(|(_, id)| !is_base(id));
        if let Some((name, id)) = named {
            let mut f = told(book, &id, Sure::Likely);
            f.mod_id = Some(id);
            f.mod_name = Some(name).filter(|n| !n.is_empty()).or(f.mod_name);
            return Some(f);
        }
    }
    None
}

pub(super) fn find_section(story: &Story, book: &JarBook) -> Option<Finding> {
    story.fatal.iter().find_map(|l| {
        let id = l.trim().strip_prefix("-- MOD ")?.strip_suffix(" --")?;
        (!is_base(id)).then(|| told(book, id, Sure::Likely))
    })
}

fn module_of(place: &str) -> Option<&str> {
    let (head, _) = place.rsplit_once('/')?;
    let module = head.rsplit('/').next()?;
    module.split_once('@').map(|(id, _)| id)
}

fn owner<'a>(book: &'a JarBook, frame: &str) -> Option<&'a JarCard> {
    let place = frame.trim_start().strip_prefix("at ")?.split('(').next()?;
    if let Some(id) = module_of(place).filter(|id| !is_base(id)) {
        if let Some(card) = book.by_id(id) {
            return Some(card);
        }
    }
    let path = place.rsplit('/').next()?;
    let (class, method) = path.rsplit_once('.')?;
    if method.contains('$') {
        let inside = method.split('$').skip(2).find_map(|part| {
            book.cards.iter().find(|c| c.id().is_some_and(|id| !is_base(id) && id.replace('-', "_").eq_ignore_ascii_case(part)))
        });
        if inside.is_some() {
            return inside;
        }
    }
    book.by_class(class).filter(|c| c.id().is_none_or(|id| !is_base(id)))
}

pub(super) fn find_in_trace(story: &Story, book: &JarBook, helpers: &[String]) -> Option<Finding> {
    let mut helper: Option<&JarCard> = None;
    for chain in story.chains() {
        for (_, frames) in chain.iter().rev() {
            for card in frames.iter().filter_map(|f| owner(book, f)) {
                if !helpers.contains(&card.file) {
                    return Some(of_card(card, Sure::Likely));
                }
                helper.get_or_insert(card);
            }
        }
    }
    helper.map(|c| of_card(c, Sure::Guess))
}

pub(super) fn find_ticking(story: &Story, book: &JarBook) -> Option<Finding> {
    if !story.fatal.iter().any(|l| l.contains("Ticking entity") || l.contains("Ticking block entity")) {
        return None;
    }
    story.fatal.iter().find_map(|l| {
        let t = l.trim();
        let kind = t.strip_prefix("Entity Type:").or_else(|| t.strip_prefix("Name:"))?;
        let id = kind.trim().split(':').next()?;
        book.by_id(id).filter(|_| !is_base(id)).map(|c| of_card(c, Sure::Likely))
    })
}
