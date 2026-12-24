use chrono::{DateTime, NaiveDateTime, Utc};
use sha2::{Digest, Sha256};

const MARK: &str = "bm1";
const STAMP: &str = "%Y%m%dT%H%M%SZ";
const SLUG_MAX: usize = 40;
const CYRILLIC: &[(char, &str)] = &[
    ('а', "a"), ('б', "b"), ('в', "v"), ('г', "g"), ('д', "d"), ('е', "e"), ('ё', "e"), ('ж', "zh"), ('з', "z"), ('и', "i"),
    ('й', "y"), ('к', "k"), ('л', "l"), ('м', "m"), ('н', "n"), ('о', "o"), ('п', "p"), ('р', "r"), ('с', "s"), ('т', "t"),
    ('у', "u"), ('ф', "f"), ('х', "h"), ('ц', "ts"), ('ч', "ch"), ('ш', "sh"), ('щ', "sch"), ('ъ', ""), ('ы', "y"), ('ь', ""),
    ('э', "e"), ('ю', "yu"), ('я', "ya"), ('і', "i"), ('ї', "yi"), ('є', "ye"), ('ґ', "g"), ('ў', "u"),
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CopyName {
    pub row_slug: String,
    pub world_slug: String,
    pub at: i64,
    pub device: String,
    pub row_key: String,
    pub world_key: String,
    pub sha: String,
}

pub fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

pub fn key(s: &str) -> String {
    hex(&Sha256::digest(s.as_bytes())[..4])
}

pub fn slug(s: &str) -> String {
    let mut out = String::new();
    for c in s.chars() {
        if out.len() >= SLUG_MAX {
            break;
        }
        let low = c.to_lowercase().next().unwrap_or(c);
        if c.is_ascii_alphanumeric() || c == '.' {
            out.push(c);
        } else if let Some((_, latin)) = CYRILLIC.iter().find(|(from, _)| *from == low) {
            out.push_str(latin);
        } else if !out.is_empty() && !out.ends_with('-') {
            out.push('-');
        }
    }
    let out = out.trim_matches(['-', '.']);
    if out.is_empty() { "world".into() } else { out.to_string() }
}

impl CopyName {
    pub fn new(device: &str, row_id: &str, label: &str, world: &str, at: i64, sha256: &str) -> Self {
        Self {
            row_slug: slug(label),
            world_slug: slug(world),
            at,
            device: device.to_string(),
            row_key: key(row_id),
            world_key: key(world),
            sha: sha256.chars().take(16).collect(),
        }
    }

    pub fn file(&self) -> String {
        let stamp = DateTime::<Utc>::from_timestamp(self.at, 0).unwrap_or_default().format(STAMP);
        format!(
            "{}__{}__{stamp}__{MARK}-{}-{}-{}-{}.zip",
            self.row_slug, self.world_slug, self.device, self.row_key, self.world_key, self.sha
        )
    }

    pub fn parse(file: &str) -> Option<Self> {
        let parts: Vec<&str> = file.strip_suffix(".zip")?.split("__").collect();
        let [row_slug, world_slug, stamp, tail] = parts[..] else { return None };
        let tail: Vec<&str> = tail.split('-').collect();
        let [mark, device, row_key, world_key, sha] = tail[..] else { return None };
        let is_hex = |s: &str, n: usize| s.len() == n && s.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b));
        let plain = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'.');
        let keys = is_hex(device, 8) && is_hex(row_key, 8) && is_hex(world_key, 8) && is_hex(sha, 16);
        if mark != MARK || !keys || !plain(row_slug) || !plain(world_slug) {
            return None;
        }
        Some(Self {
            row_slug: row_slug.into(),
            world_slug: world_slug.into(),
            at: NaiveDateTime::parse_from_str(stamp, STAMP).ok()?.and_utc().timestamp(),
            device: device.into(),
            row_key: row_key.into(),
            world_key: world_key.into(),
            sha: sha.into(),
        })
    }

    pub fn same_source(&self, other: &Self) -> bool {
        self.device == other.device && self.row_key == other.row_key && self.world_key == other.world_key
    }
}
