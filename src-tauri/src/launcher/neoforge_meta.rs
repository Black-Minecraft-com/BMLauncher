use std::cmp::Ordering;
use std::collections::HashSet;

const METADATA_URL: &str =
    "https://maven.neoforged.net/releases/net/neoforged/neoforge/maven-metadata.xml";

pub async fn fetch_neoforge_versions(client: &reqwest::Client) -> Result<Vec<String>, String> {
    let xml = crate::launcher::haul::send(client.get(METADATA_URL))
        .await?
        .map_err(|e| e.to_string())?
        .error_for_status()
        .map_err(|e| e.to_string())?
        .text()
        .await
        .map_err(|e| e.to_string())?;
    let out = parse_versions(&xml);
    if out.is_empty() {
        return Err("в maven-metadata.xml нет версий".into());
    }
    Ok(out)
}

pub async fn fetch_neoforge_game_version_ids(
    client: &reqwest::Client,
) -> Result<HashSet<String>, String> {
    let all = fetch_neoforge_versions(client).await?;
    Ok(all
        .iter()
        .filter_map(|v| minecraft_id_for_neoforge(v))
        .collect())
}

pub(crate) fn parse_versions(xml: &str) -> Vec<String> {
    const OPEN: &str = "<version>";
    const CLOSE: &str = "</version>";
    let mut out = Vec::new();
    let mut rest = xml;
    while let Some(i) = rest.find(OPEN) {
        let after = &rest[i + OPEN.len()..];
        let Some(j) = after.find(CLOSE) else {
            break;
        };
        let v = after[..j].trim();
        if !v.is_empty() {
            out.push(v.to_string());
        }
        rest = &after[j + CLOSE.len()..];
    }
    out
}

fn numeric_core(v: &str) -> Option<Vec<u32>> {
    let core = v.split(['-', '+']).next()?;
    core.split('.').map(|s| s.parse::<u32>().ok()).collect()
}

pub(crate) fn is_stable(v: &str) -> bool {
    !v.contains('-') && !v.contains('+')
}

pub fn minecraft_id_for_neoforge(v: &str) -> Option<String> {
    if v.contains('+') {
        return None;
    }
    let seg = numeric_core(v)?;
    match seg.as_slice() {
        [major, minor, patch, _] if *major >= 26 => Some(if *patch == 0 {
            format!("{major}.{minor}")
        } else {
            format!("{major}.{minor}.{patch}")
        }),
        [major, minor, _] if (20..26).contains(major) => Some(if *minor == 0 {
            format!("1.{major}")
        } else {
            format!("1.{major}.{minor}")
        }),
        _ => None,
    }
}

fn preference(a: &str, b: &str) -> Ordering {
    is_stable(a)
        .cmp(&is_stable(b))
        .then_with(|| numeric_core(a).cmp(&numeric_core(b)))
        .then_with(|| a.cmp(b))
}

pub fn pick_neoforge_version(versions: &[String], minecraft_id: &str) -> Option<String> {
    versions
        .iter()
        .filter(|v| minecraft_id_for_neoforge(v).as_deref() == Some(minecraft_id))
        .max_by(|a, b| preference(a, b))
        .cloned()
}
