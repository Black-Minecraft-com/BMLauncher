use std::collections::BTreeSet;

use serde::Serialize;

use super::diagnosis::Diagnosis;
use super::story::Story;

const KEEP: usize = 80;
const HEAD: usize = 10;
const AROUND: usize = 3;
const MOST_HITS: usize = 8;
const SHORTEST_MARK: usize = 4;
const LONGEST_LINE: usize = 400;
const GAP: &str = "…";

#[derive(Clone, Serialize, PartialEq, Eq, Debug)]
pub struct LogLine {
    pub text: String,
    pub hot: bool,
}

fn marks(d: &Diagnosis) -> Vec<String> {
    let path = d.path.as_deref().and_then(|p| p.rsplit(['/', '\\']).next()).map(str::to_string);
    [d.mod_id.clone(), d.mod_name.clone(), d.mod_file.clone(), d.dependency_id.clone(), d.dependency_name.clone(), path, d.world.clone()]
        .into_iter()
        .flatten()
        .filter(|m| m.chars().count() >= SHORTEST_MARK && m != "minecraft")
        .map(|m| m.to_lowercase())
        .collect()
}

fn is_headline(l: &str) -> bool {
    ["Exception", "Error", "Caused by:", "Description:", "Problematic frame", "isconnect", "ncompatible mod"].iter().any(|s| l.contains(s)) && !super::story::is_frame(l)
}

fn shorten(l: &str) -> String {
    l.trim_end().chars().take(LONGEST_LINE).collect()
}

fn pick(lines: &[String], marks: &[String]) -> Option<Vec<LogLine>> {
    let named = |l: &String| {
        let low = l.to_lowercase();
        marks.iter().any(|m| low.contains(m))
    };
    let hits: BTreeSet<usize> = (0..lines.len()).filter(|i| named(&lines[*i])).take(MOST_HITS).collect();
    let start = lines.iter().position(|l| is_headline(l));
    if hits.is_empty() && start.is_none() {
        return None;
    }
    let mut shown: BTreeSet<usize> = start.map(|s| (s.saturating_sub(1)..s + HEAD).collect()).unwrap_or_default();
    shown.extend(hits.iter().flat_map(|h| h.saturating_sub(AROUND)..=h + AROUND));
    let hot = |i: usize| if hits.is_empty() { is_headline(&lines[i]) } else { hits.contains(&i) };
    let mut out: Vec<LogLine> = Vec::new();
    let mut before = None;
    for i in shown.into_iter().filter(|i| *i < lines.len()) {
        if before.is_some_and(|b| b + 1 != i) {
            out.push(LogLine { text: GAP.into(), hot: false });
        }
        out.push(LogLine { text: shorten(&lines[i]), hot: hot(i) });
        before = Some(i);
    }
    out.truncate(KEEP);
    Some(out)
}

pub(super) fn excerpt(story: &Story, d: &Diagnosis) -> Vec<LogLine> {
    let marks = marks(d);
    let named = |lines: &[String]| lines.iter().any(|l| marks.iter().any(|m| l.to_lowercase().contains(m)));
    let zone = if !marks.is_empty() && !named(&story.fatal) && named(&story.lines) { &story.lines } else { &story.fatal };
    pick(zone, &marks).or_else(|| pick(&story.lines, &marks)).unwrap_or_else(|| {
        let from = story.lines.len().saturating_sub(HEAD * 2);
        story.lines[from..].iter().map(|l| LogLine { text: shorten(l), hot: false }).collect()
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::launcher::crash_doctor::diagnosis::{CrashKind, Finding, Sure};
    use crate::launcher::crash_doctor::exam::blank;

    fn story(lines: &[&str]) -> Story {
        Story::read(&lines.iter().map(|l| l.to_string()).collect::<Vec<_>>())
    }

    #[test]
    fn culprit_lines_are_marked() {
        let mut log = vec!["Exception in thread \"main\" java.lang.RuntimeException: boom"];
        log.extend(vec!["\tat java.base/java.lang.Thread.run(Thread.java:1)"; 40]);
        log.push("\tat net.lampworld.Glow.tick(Glow.java:7)");
        let d = blank("row", Finding::by_mod(CrashKind::ModError, Sure::Sure, "lampworld"));
        let out = excerpt(&story(&log), &d);
        assert!(out[0].text.contains("boom") && !out[0].hot);
        assert_eq!(out.iter().filter(|l| l.hot).count(), 1);
        assert!(out.iter().any(|l| l.hot && l.text.contains("lampworld")));
        assert!(out.iter().any(|l| l.text == GAP));
        assert!(out.len() <= KEEP);
    }

    #[test]
    fn without_culprit_the_error_itself_is_marked() {
        let d = blank("row", Finding::with(CrashKind::Unknown, Sure::Guess));
        let out = excerpt(&story(&["[main/INFO]: hi", "Exception in thread \"main\" java.lang.IllegalStateException"]), &d);
        assert!(out.iter().any(|l| l.hot && l.text.contains("IllegalState")));
        assert!(excerpt(&story(&[]), &d).is_empty());
    }
}
