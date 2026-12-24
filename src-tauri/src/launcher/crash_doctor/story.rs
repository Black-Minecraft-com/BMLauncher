const REPORT_START: &str = "---- Minecraft Crash Report ----";
const FATAL: &[&str] = &[
    "Exception in thread",
    "Incompatible mods found",
    "Minecraft has crashed",
    "A mod crashed on startup",
    "Reported exception thrown",
    "Loading errors encountered",
    "/FATAL]",
    "Could not execute entrypoint",
    "Mod discovery failed",
    "Error occurred during initialization of VM",
    "Quilt Loader has failed",
    "Game crashed",
];
const CALM: &[&str] = &["/INFO]", "/WARN]", "/DEBUG]", "/TRACE]", "[CHAT]"];
const TAIL: usize = 400;

pub(super) struct Story {
    pub(super) lines: Vec<String>,
    pub(super) fatal: Vec<String>,
    pub(super) in_menu: bool,
    pub(super) stopped_calmly: bool,
    pub(super) load_failed: bool,
}

fn without_colors(l: &str) -> String {
    let mut out = String::with_capacity(l.len());
    let mut chars = l.chars();
    while let Some(c) = chars.next() {
        if c == '§' {
            chars.next();
        } else {
            out.push(c);
        }
    }
    out
}

pub(super) fn reached_menu(lines: &[String]) -> bool {
    lines.iter().any(|l| !l.contains("[CHAT]") && (l.contains("Sound engine started") || l.contains("Connecting to ")))
}

pub(super) fn is_frame(l: &str) -> bool {
    let t = l.trim_start();
    t.starts_with("at ") || t.starts_with("... ")
}

fn without_calm(lines: &[String]) -> Vec<String> {
    let mut out = Vec::new();
    let mut skipping = false;
    for l in lines {
        if CALM.iter().any(|c| l.contains(c)) {
            skipping = l.contains("/WARN]");
            continue;
        }
        let new_record = l.starts_with('[') || l.starts_with('#') || l.contains("Exception in thread") || FATAL.iter().any(|f| l.contains(f));
        if new_record || !(skipping && (is_frame(l) || l.starts_with("Caused by:") || l.contains("Exception") || l.contains("Error"))) {
            skipping = false;
            out.push(l.clone());
        }
    }
    out
}

fn fatal_part(lines: &[String]) -> Vec<String> {
    if let Some(at) = lines.iter().rposition(|l| l.contains(REPORT_START)) {
        return lines[at..].to_vec();
    }
    if let Some(at) = lines.iter().position(|l| l.contains("Problematic frame") || l.contains("insufficient memory for the Java")) {
        return lines[at.saturating_sub(6)..].to_vec();
    }
    if let Some(at) = lines.iter().position(|l| !l.contains("[CHAT]") && FATAL.iter().any(|f| l.contains(f))) {
        return without_calm(&lines[at..]);
    }
    without_calm(&lines[lines.len().saturating_sub(TAIL)..])
}

impl Story {
    pub(super) fn read(raw: &[String]) -> Self {
        let lines: Vec<String> = raw.iter().map(|l| without_colors(l)).collect();
        let has = |s: &str| lines.iter().any(|l| l.contains(s) && !l.contains("[CHAT]"));
        Self {
            fatal: fatal_part(&lines),
            in_menu: reached_menu(&lines),
            stopped_calmly: has("Stopping!"),
            load_failed: has("Loading errors encountered") || has("Missing or unsupported mandatory dependencies") || has("Incompatible mods found"),
            lines,
        }
    }

    pub(super) fn chains(&self) -> Vec<Vec<(String, Vec<String>)>> {
        let mut out: Vec<Vec<(String, Vec<String>)>> = Vec::new();
        for l in &self.fatal {
            if l.starts_with("-- ") || l.starts_with("A detailed walkthrough") {
                break;
            }
            let t = l.trim();
            if is_frame(l) {
                if let Some((_, frames)) = out.last_mut().and_then(|c| c.last_mut()) {
                    frames.push(t.to_string());
                }
            } else if t.starts_with("Caused by:") && !out.is_empty() {
                out.last_mut().unwrap().push((t.to_string(), Vec::new()));
            } else if t.contains("Exception") || t.contains("Error") || t.contains("Throwable") {
                out.push(vec![(t.to_string(), Vec::new())]);
            }
        }
        out.retain(|c| c.iter().any(|(_, f)| !f.is_empty()));
        out
    }
}
