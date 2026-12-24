pub(super) fn quoted_after<'a>(s: &'a str, key: &str) -> Option<&'a str> {
    let rest = s[s.find(key)? + key.len()..].trim_start();
    let q = rest.chars().next()?;
    if !matches!(q, '\'' | '"' | '`') {
        return None;
    }
    let body = &rest[1..];
    Some(&body[..body.find(q)?])
}

pub(super) fn number_after(s: &str, key: &str) -> Option<u32> {
    let rest = &s[s.find(key)? + key.len()..];
    let digits: String = rest.trim_start().chars().take_while(|c| c.is_ascii_digit()).collect();
    digits.parse().ok()
}

pub(super) fn jar_name(s: &str) -> Option<String> {
    let end = s.find(".jar")? + 4;
    let head = &s[..end];
    let start = head
        .rfind(|c: char| matches!(c, '/' | '\\' | '[' | '(' | '\'' | '"' | ' ' | '\t' | '`'))
        .map(|i| i + 1)
        .unwrap_or(0);
    let name = head[start..].trim();
    (name.len() > 4).then(|| name.to_string())
}

pub(super) fn mod_token(s: &str) -> Option<String> {
    let id: String = s
        .trim_start()
        .chars()
        .take_while(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.'))
        .collect();
    let id = id.trim_end_matches('.').to_string();
    (!id.is_empty() && !matches!(id.as_str(), "minecraft" | "unknown" | "java")).then_some(id)
}

pub(super) fn name_and_id(s: &str) -> Option<(String, String)> {
    let s = s.trim();
    let open = s.rfind('(')?;
    let close = s[open..].find(')')? + open;
    let name = s[..open].trim().to_string();
    let id = s[open + 1..close].trim().to_string();
    (!id.is_empty()).then_some((name, id))
}
