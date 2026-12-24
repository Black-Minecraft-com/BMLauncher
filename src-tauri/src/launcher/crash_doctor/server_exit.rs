use super::diagnosis::{CrashKind, Finding, Sure};

const REASON: &str = "Client disconnected with reason: ";

fn version_in(text: &str) -> Option<String> {
    text.split(|c: char| c.is_whitespace() || c == ',')
        .map(|w| w.trim_matches(|c: char| !c.is_ascii_alphanumeric()))
        .find(|w| w.contains('.') && w.starts_with(|c: char| c.is_ascii_digit()))
        .map(str::to_string)
}

pub(super) fn find_disconnect(lines: &[String]) -> Option<Finding> {
    let at = lines.iter().rposition(|l| l.contains(REASON) && !l.contains("[CHAT]"))?;
    if lines[at..].iter().any(|l| l.contains("Connecting to ") || l.contains("Starting integrated")) {
        return None;
    }
    let reason = &lines[at][lines[at].find(REASON)? + REASON.len()..];
    let has = |words: &[&str]| words.iter().any(|w| reason.contains(w));
    if has(&["Outdated client", "Outdated server", "Incompatible client! Please use"]) {
        let mut f = Finding::of(CrashKind::ServerVersion);
        f.need = version_in(reason);
        return Some(f);
    }
    if has(&["install the following mods", "Mod rejections", "mismatched mod channel", "missing mods", "channels were rejected", "unknown to this client"]) {
        return Some(Finding::with(CrashKind::ServerMods, Sure::Likely));
    }
    if has(&["Invalid session", "Failed to verify username", "Not authenticated with Minecraft.net"]) {
        return Some(Finding::with(CrashKind::LoginStale, Sure::Likely));
    }
    None
}
