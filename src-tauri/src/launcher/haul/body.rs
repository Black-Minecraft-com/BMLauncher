use std::future::Future;
use std::time::Duration;

use reqwest::StatusCode;
use reqwest::header::{CONTENT_RANGE, ETAG, HeaderMap, IF_RANGE, RANGE};

use super::fight::Fight;
use super::gate;
use super::part::Part;
use super::{SILENCE, Sum, asked_to_wait, host_of, shaky};
use crate::launcher::content::describe_error;
use crate::launcher::jobs::{self, Trouble};

const WHOLE_FILE: Duration = Duration::from_secs(24 * 3600);
const SPOILED_MAX: u32 = 2;
const SPOILED: &str = "Файл скачался с ошибкой (не совпала контрольная сумма)";

enum Miss {
    Cancelled(String),
    Paused,
    Spoiled,
    Dead(String),
    Shaky(Trouble, String, Option<Duration>),
}

type Watch<'a> = &'a (dyn Fn(u64, Option<u64>) + Sync);

struct Pull<'a> {
    client: &'a reqwest::Client,
    sum: &'a Sum,
    watch: Watch<'a>,
    buf: Vec<u8>,
    part: Option<Part>,
    total: Option<u64>,
    from: Option<(String, String)>,
    farthest: usize,
}

fn starts_at(headers: &HeaderMap) -> Option<(u64, Option<u64>)> {
    let range = headers.get(CONTENT_RANGE)?.to_str().ok()?.strip_prefix("bytes ")?;
    let (span, all) = range.split_once('/')?;
    Some((span.split_once('-')?.0.trim().parse().ok()?, all.trim().parse().ok()))
}

fn strong_tag(headers: &HeaderMap) -> Option<String> {
    headers.get(ETAG)?.to_str().ok().filter(|t| t.starts_with('"')).map(str::to_string)
}

async fn unless_stopped<F: Future>(work: F) -> Result<F::Output, Miss> {
    tokio::select! {
        biased;
        out = jobs::or_cancel(jobs::until_paused()) => Err(out.map_or_else(Miss::Cancelled, |()| Miss::Paused)),
        got = tokio::time::timeout(SILENCE, work) => {
            got.map_err(|_| Miss::Shaky(Trouble::Network, "сервер замолчал посреди загрузки".into(), None))
        }
    }
}

impl Pull<'_> {
    fn restart(&mut self) {
        if let Some(j) = jobs::current() {
            j.lost(self.buf.len() as u64);
        }
        self.buf.clear();
        self.from = None;
        if let Some(p) = &mut self.part {
            p.forget();
        }
    }

    fn recall(&mut self) {
        let Some(part) = &self.part else { return };
        self.buf = part.saved();
        if self.buf.is_empty() {
            return;
        }
        self.farthest = self.buf.len();
        if let Some(j) = jobs::current() {
            j.leaves(part.path());
            j.had(self.buf.len() as u64);
        }
    }

    fn tag_for(&self, url: &str) -> Option<String> {
        self.from.as_ref().filter(|(u, _)| u == url).map(|(_, tag)| tag.clone())
    }

    async fn attempt(&mut self, url: &str) -> Result<(), Miss> {
        jobs::unpaused().await.map_err(Miss::Cancelled)?;
        let _pass = tokio::select! {
            biased;
            out = jobs::or_cancel(jobs::until_paused()) => return Err(out.map_or_else(Miss::Cancelled, |()| Miss::Paused)),
            pass = gate::DOWNLOAD.enter() => pass,
        };
        let tag = self.tag_for(url);
        if !self.buf.is_empty() && self.sum.known().is_none() && tag.is_none() {
            self.restart();
        }
        let mut req = self.client.get(url).timeout(WHOLE_FILE);
        if !self.buf.is_empty() {
            req = req.header(RANGE, format!("bytes={}-", self.buf.len()));
            if let Some(tag) = tag.filter(|_| self.sum.known().is_none()) {
                req = req.header(IF_RANGE, tag);
            }
        }
        let sent = unless_stopped(req.send()).await?;
        let mut resp = sent.map_err(|e| Miss::Shaky(Trouble::Network, describe_error(&e), None))?;
        if self.meet(url, &resp)? {
            return Ok(());
        }
        loop {
            let chunk = unless_stopped(resp.chunk()).await?;
            let chunk = chunk.map_err(|e| Miss::Shaky(Trouble::Network, format!("{} ({url})", describe_error(&e)), None))?;
            let Some(chunk) = chunk else { break };
            self.buf.extend_from_slice(&chunk);
            if let Some(j) = jobs::current() {
                j.count(chunk.len() as u64);
            }
            jobs::or_cancel(gate::pace(chunk.len() as u64)).await.map_err(Miss::Cancelled)?;
            if let Some(p) = &mut self.part {
                p.add(&self.buf, chunk.len(), self.total);
            }
            (self.watch)(self.buf.len() as u64, self.total);
        }
        self.check(url)
    }

    fn meet(&mut self, url: &str, resp: &reqwest::Response) -> Result<bool, Miss> {
        let status = resp.status();
        if status == StatusCode::RANGE_NOT_SATISFIABLE && !self.buf.is_empty() {
            if self.sum.known().is_some() && self.sum.fits(&self.buf) {
                self.total = Some(self.buf.len() as u64);
                return Ok(true);
            }
            self.restart();
            return Err(Miss::Shaky(Trouble::Server, "сервер не продолжил загрузку, начинаю файл заново".into(), None));
        }
        if !status.is_success() {
            let text = format!("Сервер ответил {}", status.as_u16());
            return Err(if shaky(status.as_u16()) { Miss::Shaky(Trouble::Server, text, asked_to_wait(resp.headers())) } else { Miss::Dead(text) });
        }
        let len = resp.content_length();
        if status == StatusCode::PARTIAL_CONTENT {
            let Some((_, all)) = starts_at(resp.headers()).filter(|(at, _)| *at == self.buf.len() as u64) else {
                self.restart();
                return Err(Miss::Shaky(Trouble::Server, "сервер продолжил не с того места".into(), None));
            };
            self.total = all.or(len.map(|n| n + self.buf.len() as u64));
        } else {
            if !self.buf.is_empty() {
                self.restart();
            }
            self.total = len;
        }
        self.from = strong_tag(resp.headers()).map(|tag| (url.to_string(), tag));
        (self.watch)(self.buf.len() as u64, self.total);
        Ok(false)
    }

    fn check(&mut self, url: &str) -> Result<(), Miss> {
        let got = self.buf.len() as u64;
        if self.total.is_some_and(|t| got < t) {
            return Err(Miss::Shaky(Trouble::Network, format!("связь оборвалась на {got} байт ({url})"), None));
        }
        if self.total.is_some_and(|t| got > t) || !self.sum.fits(&self.buf) {
            self.restart();
            return Err(Miss::Spoiled);
        }
        Ok(())
    }

    fn went_farther(&mut self) -> bool {
        let farther = self.buf.len() > self.farthest;
        self.farthest = self.farthest.max(self.buf.len());
        farther
    }
}

pub(crate) async fn bytes(client: &reqwest::Client, urls: &[String], sum: &Sum) -> Result<Vec<u8>, String> {
    bytes_with(client, urls, sum, &|_, _| {}).await
}

pub(crate) async fn plain(client: &reqwest::Client, url: &str) -> Result<Vec<u8>, String> {
    bytes(client, &[url.to_string()], &Sum::Unknown).await
}

pub(crate) async fn bytes_with(client: &reqwest::Client, urls: &[String], sum: &Sum, watch: Watch<'_>) -> Result<Vec<u8>, String> {
    let _net = jobs::loading();
    let mut fight = Fight::over(host_of(urls.first().map_or("", String::as_str)));
    let mut pull = Pull { client, sum, watch, buf: Vec::new(), part: Part::of(sum), total: None, from: None, farthest: 0 };
    pull.recall();
    let mut doors: Vec<(&String, u32)> = urls.iter().map(|u| (u, 0)).collect();
    let mut last = String::from("Не удалось скачать файл");
    loop {
        let mut weak = None;
        let mut at = 0;
        while at < doors.len() {
            match pull.attempt(doors[at].0).await {
                Ok(()) => {
                    if let Some(p) = &mut pull.part {
                        p.forget();
                    }
                    return Ok(std::mem::take(&mut pull.buf));
                }
                Err(Miss::Cancelled(e)) => return Err(e),
                Err(Miss::Paused) => continue,
                Err(Miss::Dead(text)) => {
                    last = text;
                    doors.remove(at);
                    continue;
                }
                Err(Miss::Spoiled) => {
                    last = SPOILED.into();
                    doors[at].1 += 1;
                    if doors[at].1 >= SPOILED_MAX {
                        doors.remove(at);
                        continue;
                    }
                    weak = Some((Trouble::Server, None));
                }
                Err(Miss::Shaky(trouble, text, asked)) => {
                    last = text;
                    weak = Some((trouble, asked));
                }
            }
            if pull.went_farther() {
                fight.moved();
            }
            at += 1;
        }
        let Some((trouble, asked)) = weak.filter(|_| !doors.is_empty()) else { return Err(last) };
        if !fight.wait(trouble, asked, &last).await? {
            return Err(last);
        }
    }
}
