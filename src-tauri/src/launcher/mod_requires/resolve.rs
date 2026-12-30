use std::collections::HashSet;

use crate::launcher::content::{self, InstanceTarget};

use super::failure::Refusal;
use super::jar::info_of_bytes;
use super::model::{DepNeed, JarInfo};
use super::needs::{fabric_api_module, known_names, own_names};
use super::ranges::{maven_ok, semver_ok};
use super::source::{JarPrint, ModSource, Release};

const TRIES_PER_PROJECT: usize = 3;
const DOUBTS: usize = 2;
const LOOSE_LINKS: usize = 5;

pub(super) enum Asking {
    Tracked { project: String, version: String },
    File(JarPrint),
}

#[derive(Default)]
pub(super) struct Hints {
    pub(super) tracked: Option<String>,
    pub(super) asking: Vec<Asking>,
    pub(super) skip: HashSet<String>,
}

pub(super) struct Found {
    pub(super) release: Release,
    pub(super) bytes: Vec<u8>,
    pub(super) info: JarInfo,
}

impl Found {
    pub(super) fn jar_name(&self) -> Result<String, Refusal> {
        let name = content::safe_file_name(&self.release.file_name).map_err(Refusal::Broken)?;
        if !name.to_ascii_lowercase().ends_with(".jar") {
            return Err(Refusal::Broken("Странное имя файла у мода".into()));
        }
        Ok(name.to_string())
    }
}

#[derive(Debug, PartialEq, Eq)]
pub(super) enum Verdict {
    Good,
    OtherVersion,
    OtherMod,
}

enum Attempt {
    Took(Box<Found>),
    NothingFits { sure: bool },
    OtherMod,
}

pub(super) fn fits(n: &DepNeed, version: &str) -> bool {
    n.ranges.iter().all(|(r, maven)| if *maven { maven_ok(version, r) } else { r.split("||").any(|alt| semver_ok(version, alt)) })
}

fn number_fits(n: &DepNeed, number: &str, game: &str) -> bool {
    fits(n, number)
        || number
            .split(['-', '+', '_'])
            .map(|part| part.trim_start_matches(|c: char| !c.is_ascii_digit()))
            .filter(|part| !part.is_empty() && *part != game)
            .any(|part| fits(n, part))
}

fn plain(name: &str) -> String {
    name.chars().filter(char::is_ascii_alphanumeric).map(|c| c.to_ascii_lowercase()).collect()
}

fn same_mod(wanted: &str, id: &str) -> bool {
    let (wanted, id) = (wanted.to_ascii_lowercase(), id.to_ascii_lowercase());
    match wanted.as_str() {
        "fabric-api" => fabric_api_module(&id),
        "qsl" => id == "qsl" || id == "quilted_fabric_api" || fabric_api_module(&id),
        _ => wanted == id,
    }
}

pub(super) fn declares(info: &JarInfo, id: &str) -> bool {
    info.own.iter().chain(&info.nested).any(|p| same_mod(id, &p.id))
}

pub(super) fn judge(info: &JarInfo, need: &DepNeed, number: &str, game: &str) -> Verdict {
    if !declares(info, &need.id) {
        return Verdict::OtherMod;
    }
    let good = need.ranges.is_empty()
        || info.own.iter().chain(&info.nested).filter(|p| same_mod(&need.id, &p.id)).any(|p| match p.version.as_deref() {
            Some(v) => fits(need, v),
            None => number_fits(need, number, game),
        });
    if good {
        Verdict::Good
    } else {
        Verdict::OtherVersion
    }
}

pub(super) struct Resolver<'a, S> {
    net: &'a S,
    need: &'a DepNeed,
    target: &'a InstanceTarget,
    tried: HashSet<String>,
    doubts: Vec<String>,
    no_version: bool,
    broken_download: Option<String>,
    by_hand: Option<String>,
}

impl<'a, S: ModSource> Resolver<'a, S> {
    pub(super) fn new(net: &'a S, need: &'a DepNeed, target: &'a InstanceTarget) -> Self {
        Self { net, need, target, tried: HashSet::new(), doubts: Vec::new(), no_version: false, broken_download: None, by_hand: None }
    }

    pub(super) async fn find(mut self, hints: Hints) -> Result<Found, Refusal> {
        self.tried = hints.skip;
        if let Some(found) = self.first_of(hints.tracked.into_iter().collect()).await? {
            return Ok(found);
        }
        let mut projects = Vec::new();
        for asking in &hints.asking {
            let releases = match asking {
                Asking::Tracked { project, version } => {
                    projects.push(project.clone());
                    self.net.release(version).await.map_err(Refusal::Offline)?.into_iter().collect()
                }
                Asking::File(jar) => self.net.releases_of_jar(jar).await.map_err(Refusal::Offline)?,
            };
            for release in &releases {
                if !projects.contains(&release.project) {
                    projects.push(release.project.clone());
                }
            }
            let links = self.links(releases).await?;
            if let Some(found) = self.first_of(links).await? {
                return Ok(found);
            }
        }
        for project in &projects {
            let all = self.net.releases(project, None).await.map_err(Refusal::Offline)?;
            let links = self.links(all).await?;
            if let Some(found) = self.first_of(links).await? {
                return Ok(found);
            }
        }
        let quilt = self.target.loader.as_deref() == Some("quilt");
        for slug in known_names(&self.need.id, quilt).into_iter().chain(own_names(&self.need.id)) {
            let named = self.net.projects(&slug).await.map_err(Refusal::Offline)?;
            if let Some(found) = self.first_of(named).await? {
                return Ok(found);
            }
        }
        let wanted = plain(&self.need.id);
        for project in &projects {
            let family = self.net.same_author(project).await.map_err(Refusal::Offline)?;
            let alike = family.into_iter().filter(|m| m.names.iter().any(|name| plain(name) == wanted)).map(|m| m.project).collect();
            if let Some(found) = self.first_of(alike).await? {
                return Ok(found);
            }
        }
        Err(self.refusal().await)
    }

    async fn links(&self, releases: Vec<Release>) -> Result<Vec<String>, Refusal> {
        let mut out: Vec<String> = Vec::new();
        let mut loose: Vec<String> = Vec::new();
        for r in releases {
            for id in r.requires {
                if !out.contains(&id) {
                    out.push(id);
                }
            }
            for id in r.loose {
                if !loose.contains(&id) {
                    loose.push(id);
                }
            }
        }
        for version in loose.iter().take(LOOSE_LINKS) {
            if let Some(r) = self.net.release(version).await.map_err(Refusal::Offline)? {
                if !out.contains(&r.project) {
                    out.push(r.project);
                }
            }
        }
        Ok(out)
    }

    async fn first_of(&mut self, projects: Vec<String>) -> Result<Option<Found>, Refusal> {
        for project in projects {
            if !self.tried.insert(project.clone()) {
                continue;
            }
            match self.attempt(&project).await? {
                Attempt::Took(found) => return Ok(Some(*found)),
                Attempt::NothingFits { sure: true } => self.no_version = true,
                Attempt::NothingFits { sure: false } => self.doubts.push(project),
                Attempt::OtherMod => {}
            }
        }
        Ok(None)
    }

    async fn attempt(&mut self, project: &str) -> Result<Attempt, Refusal> {
        let mut list = self.net.releases(project, Some(self.target)).await.map_err(Refusal::Offline)?;
        list.sort_by_key(|r| (!number_fits(self.need, &r.number, &self.target.game_version), !r.stable));
        let mut sure = false;
        for release in list.into_iter().take(TRIES_PER_PROJECT) {
            if release.url.is_empty() {
                if plain(&release.file_name).contains(&plain(&self.need.id)) {
                    self.by_hand = Some(release.project);
                }
                continue;
            }
            let bytes = match self.net.download(&release).await {
                Ok(b) => b,
                Err(e) => {
                    self.broken_download = Some(e);
                    continue;
                }
            };
            let info = info_of_bytes(&bytes);
            match judge(&info, self.need, &release.number, &self.target.game_version) {
                Verdict::Good => return Ok(Attempt::Took(Box::new(Found { release, bytes, info }))),
                Verdict::OtherVersion => sure = true,
                Verdict::OtherMod => return Ok(Attempt::OtherMod),
            }
        }
        Ok(Attempt::NothingFits { sure })
    }

    async fn refusal(&self) -> Refusal {
        if let Some(e) = &self.broken_download {
            return Refusal::Offline(e.clone());
        }
        if let Some(project) = &self.by_hand {
            return Refusal::ByHand(project.clone());
        }
        if self.no_version {
            return Refusal::NoVersion;
        }
        for project in self.doubts.iter().take(DOUBTS) {
            let newest = self.net.releases(project, None).await.ok().and_then(|l| l.into_iter().next());
            let Some(newest) = newest else { continue };
            if let Ok(bytes) = self.net.download(&newest).await {
                if declares(&info_of_bytes(&bytes), &self.need.id) {
                    return Refusal::NoVersion;
                }
            }
        }
        if self.net.asked_everywhere() { Refusal::Nowhere } else { Refusal::NotFound }
    }
}
