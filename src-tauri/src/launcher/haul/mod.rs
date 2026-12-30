mod body;
mod fight;
pub mod gate;
mod online;
mod part;
mod reply;
#[cfg(test)]
mod tests;

use std::time::Duration;

use sha1::Sha1;
use sha2::{Digest, Sha256};

pub(crate) use body::{bytes, bytes_with, plain};
pub(crate) use part::{sweep, sweep_dir};
pub(crate) use reply::send;

const UNIT: Duration = if cfg!(test) { Duration::from_millis(3) } else { Duration::from_secs(1) };
const SILENCE: Duration = if cfg!(test) { Duration::from_millis(400) } else { Duration::from_secs(30) };

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Sum {
    Unknown,
    Sha1(String),
    Sha256(String),
}

impl Sum {
    pub(crate) fn sha1(hash: &str) -> Self {
        let hash = hash.trim().to_ascii_lowercase();
        if hash.len() == 40 && hash.bytes().all(|b| b.is_ascii_hexdigit()) { Sum::Sha1(hash) } else { Sum::Unknown }
    }

    fn known(&self) -> Option<&str> {
        match self {
            Sum::Unknown => None,
            Sum::Sha1(h) | Sum::Sha256(h) => Some(h),
        }
    }

    pub(crate) fn fits(&self, bytes: &[u8]) -> bool {
        match self {
            Sum::Unknown => true,
            Sum::Sha1(h) => format!("{:x}", Sha1::digest(bytes)) == *h,
            Sum::Sha256(h) => format!("{:x}", Sha256::digest(bytes)) == *h,
        }
    }
}

fn host_of(url: &str) -> String {
    reqwest::Url::parse(url).ok().and_then(|u| u.host_str().map(str::to_string)).unwrap_or_default()
}

fn shaky(status: u16) -> bool {
    matches!(status, 408 | 425 | 429 | 500..=599)
}

fn asked_to_wait(headers: &reqwest::header::HeaderMap) -> Option<Duration> {
    let secs = |name: &str| headers.get(name)?.to_str().ok()?.trim().parse::<u32>().ok();
    secs("retry-after").or_else(|| secs("x-ratelimit-reset")).map(|n| UNIT * n)
}
