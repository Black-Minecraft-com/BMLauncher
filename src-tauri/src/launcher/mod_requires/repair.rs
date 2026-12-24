use std::collections::HashSet;
use std::path::Path;

use sha1::{Digest, Sha1};

use crate::launcher::content::{self, ContentManifest, InstalledEntry, InstanceTarget, Staged, Staging};
use crate::launcher::curseforge;
use crate::launcher::jobs;
use crate::launcher::launcher_log;

use super::cache::{scan, scan_disabled};
use super::failure::{Refusal, known_as, label};
use super::jar::{ModJar, info_of_bytes};
use super::model::DepNeed;
use super::needs::check;
use super::resolve::{Asking, Found, Hints, Resolver, declares};
use super::source::ModSource;

const ROUNDS: usize = 4;
const ASKING_FILES: usize = 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Consent {
    AddOnly,
    MayReplace,
}

#[derive(Default)]
pub(super) struct Report {
    pub(super) done: Vec<String>,
    pub(super) failed: Vec<(DepNeed, Refusal)>,
}

pub(super) struct Repair<'a, S> {
    pub(super) net: &'a S,
    pub(super) game_dir: &'a Path,
    pub(super) target: &'a InstanceTarget,
    pub(super) consent: Consent,
    pub(super) locked: bool,
}

pub(super) type Announce<'a> = &'a (dyn Fn(&str) + Send + Sync);

pub(super) fn tracked_key(manifest: &ContentManifest, file: &str) -> Option<String> {
    manifest
        .projects
        .iter()
        .find(|(_, e)| e.folder == "mods" && e.file_name.eq_ignore_ascii_case(file))
        .map(|(k, _)| k.clone())
}

pub(super) fn first_id(jar: &super::model::JarInfo) -> Option<String> {
    jar.own.first().map(|p| p.id.to_ascii_lowercase())
}

pub(super) fn in_the_way(game_dir: &Path, have_file: Option<&str>, jars: &[ModJar], found: &Found) -> Vec<String> {
    let id = first_id(&found.info);
    let manifest = content::load_manifest(game_dir);
    let same_project = manifest.projects.get(&found.release.project).filter(|e| e.folder == "mods").map(|e| e.file_name.clone());
    let mut out: Vec<String> = jars
        .iter()
        .filter(|j| {
            have_file.is_some_and(|f| f.eq_ignore_ascii_case(&j.file))
                || same_project.as_deref().is_some_and(|f| f.eq_ignore_ascii_case(&j.file))
                || (id.is_some() && first_id(&j.info) == id)
        })
        .map(|j| j.file.clone())
        .collect();
    let name = &found.release.file_name;
    if game_dir.join("mods").join(name).exists() && !out.iter().any(|f| f.eq_ignore_ascii_case(name)) {
        out.push(name.clone());
    }
    out
}

impl<S: ModSource> Repair<'_, S> {
    pub(super) async fn settle(&self, mut watch: Option<HashSet<String>>, include_outdated: bool, announce: Announce<'_>) -> Report {
        let mut report = Report::default();
        let mut tried: HashSet<String> = HashSet::new();
        for _ in 0..ROUNDS {
            let needs: Vec<DepNeed> = check(&scan(self.game_dir), self.target.loader.as_deref())
                .into_iter()
                .filter(|n| include_outdated || !n.outdated())
                .filter(|n| watch.as_ref().is_none_or(|w| n.by_files.iter().any(|f| w.contains(f))))
                .filter(|n| !tried.contains(&n.id))
                .collect();
            if needs.is_empty() {
                break;
            }
            for n in needs {
                tried.insert(n.id.clone());
                match self.one(&n, announce).await {
                    Ok(files) => {
                        if let Some(w) = watch.as_mut() {
                            w.extend(files);
                        }
                        report.done.push(label(&n));
                    }
                    Err(r) => report.failed.push((n, r)),
                }
            }
        }
        report
    }

    pub(super) async fn look(&self, n: &DepNeed, announce: Announce<'_>) -> Result<(String, Vec<String>, Found), Refusal> {
        if self.locked {
            return Err(Refusal::Locked);
        }
        if self.consent == Consent::AddOnly && n.outdated() {
            return Err(Refusal::Outdated);
        }
        let jars = scan(self.game_dir);
        if self.consent == Consent::AddOnly && scan_disabled(self.game_dir).iter().any(|j| declares(&j.info, &n.id)) {
            return Err(Refusal::Disabled);
        }
        announce(&label(n));
        let manifest = content::load_manifest(self.game_dir);
        let found = Resolver::new(self.net, n, self.target).find(self.hints(n, &manifest)).await?;
        let (name, old) = self.may_place(n.have_file.as_deref(), &jars, &found)?;
        Ok((name, old, found))
    }

    pub(super) async fn one(&self, n: &DepNeed, announce: Announce<'_>) -> Result<Vec<String>, Refusal> {
        let (name, old, found) = self.look(n, announce).await?;
        self.put(&name, old, &found).map_err(Refusal::Broken)?;
        let mut files = vec![name];
        let known = known_as(n, &found.info);
        announce(&known);
        jobs::also(&known);
        launcher_log::append_line(&format!(
            "Зависимости: {} «{}» — {} ({}, версия {})",
            if n.outdated() { "обновил" } else { "поставил" },
            label(n),
            found.release.file_name,
            found.release.project,
            found.release.number
        ));
        for project in &found.release.requires {
            match self.follow(project).await {
                Ok(Some(file)) => files.push(file),
                Ok(None) => {}
                Err(e) => launcher_log::append_line(&format!("Зависимости: связанный проект {project} не поставил — {e:?}")),
            }
        }
        Ok(files)
    }

    fn hints(&self, n: &DepNeed, manifest: &ContentManifest) -> Hints {
        let tracked = n.have_file.as_deref().and_then(|f| tracked_key(manifest, f)).filter(|k| !curseforge::is_cf(k));
        let mods = self.game_dir.join("mods");
        let asking = n
            .by_files
            .iter()
            .take(ASKING_FILES)
            .filter_map(|f| {
                let known = tracked_key(manifest, f).filter(|k| !curseforge::is_cf(k));
                if let Some((project, entry)) = known.and_then(|k| manifest.projects.get_key_value(&k)) {
                    return Some(Asking::Tracked { project: project.clone(), version: entry.version_id.clone() });
                }
                let bytes = std::fs::read(mods.join(f)).ok()?;
                Some(Asking::File { sha1: content::hex(&Sha1::digest(&bytes)) })
            })
            .collect();
        let skip = manifest
            .projects
            .iter()
            .filter(|(k, e)| {
                self.consent == Consent::AddOnly && Some(*k) != tracked.as_ref() && e.folder == "mods" && mods.join(&e.file_name).is_file()
            })
            .map(|(k, _)| k.clone())
            .collect();
        Hints { tracked, asking, skip }
    }

    fn may_place(&self, have_file: Option<&str>, jars: &[ModJar], found: &Found) -> Result<(String, Vec<String>), Refusal> {
        let name = found.jar_name()?;
        let old = in_the_way(self.game_dir, have_file, jars, found);
        if self.consent == Consent::AddOnly {
            if let Some(file) = old.first() {
                return Err(Refusal::Replace(file.clone()));
            }
        }
        Ok((name, old))
    }

    pub(super) fn place(&self, have_file: Option<&str>, jars: &[ModJar], found: &Found) -> Result<String, Refusal> {
        let (name, old) = self.may_place(have_file, jars, found)?;
        self.put(&name, old, found).map_err(Refusal::Broken)?;
        Ok(name)
    }

    fn put(&self, name: &str, old: Vec<String>, found: &Found) -> Result<(), String> {
        let manifest = content::load_manifest(self.game_dir);
        let project = &found.release.project;
        let was_main = manifest.projects.get(project).is_some_and(|e| !e.dependency)
            || old.iter().filter_map(|f| tracked_key(&manifest, f)).any(|k| manifest.projects.get(&k).is_some_and(|e| !e.dependency));
        let mut staging = Staging::open(self.game_dir)?;
        let path = staging.slot(name)?;
        std::fs::write(&path, &found.bytes).map_err(|e| e.to_string())?;
        staging.items.push(Staged {
            key: project.clone(),
            path,
            entry: InstalledEntry {
                version_id: found.release.id.clone(),
                file_name: name.to_string(),
                folder: "mods".into(),
                dependency: !was_main,
                requires: Some(found.release.requires.clone()),
                game_version: Some(self.target.game_version.clone()),
                loader: self.target.loader.clone(),
            },
            replaces: old,
        });
        staging.commit().map(|_| ())
    }

    async fn follow(&self, project: &str) -> Result<Option<String>, Refusal> {
        let manifest = content::load_manifest(self.game_dir);
        if manifest.projects.get(project).is_some_and(|e| e.file_on_disk(self.game_dir).is_some()) || manifest.aliases.contains_key(project) {
            return Ok(None);
        }
        let list = self.net.releases(project, Some(self.target)).await.map_err(Refusal::Offline)?;
        let Some(release) = list.iter().find(|r| r.stable).or_else(|| list.first()).cloned() else {
            return Err(Refusal::NoVersion);
        };
        let bytes = self.net.download(&release).await.map_err(Refusal::Offline)?;
        let info = info_of_bytes(&bytes);
        let Some(id) = first_id(&info) else {
            return Err(Refusal::NotFound);
        };
        let jars = scan(self.game_dir);
        if jars.iter().chain(&scan_disabled(self.game_dir)).any(|j| declares(&j.info, &id)) {
            return Ok(None);
        }
        let added = Repair { net: self.net, game_dir: self.game_dir, target: self.target, consent: Consent::AddOnly, locked: self.locked };
        added.place(None, &jars, &Found { release, bytes, info }).map(Some)
    }
}
