use std::collections::HashSet;
use std::path::Path;

use sha1::{Digest, Sha1};
use tauri::AppHandle;

use crate::launcher::content::{self, ContentManifest, InstalledEntry, InstanceTarget, Staged, Staging};
use crate::launcher::curseforge;
use crate::launcher::jobs;
use crate::launcher::launcher_log;

use super::cache::{scan, scan_disabled};
use super::failure::{Refusal, explain, known_as, label};
use super::jar::{ModJar, jar_info};
use super::model::DepNeed;
use super::needs::check;
use super::prelaunch::announce;
use super::repair::{Announce, in_the_way};
use super::resolve::{Asking, Hints, Resolver, declares};
use super::source::{ModSource, Modrinth};

const ROUNDS: usize = 4;
const MODS: &str = "mods";

pub(crate) async fn complete(app: &AppHandle, game_dir: &Path, target: &InstanceTarget, staging: &mut Staging) -> Result<Vec<String>, String> {
    let net = Modrinth::new()?;
    let tell = |name: &str| announce(app, "content", name);
    let failed = Completion { net: &net, game_dir, target }.run(staging, &tell).await?;
    Ok(failed
        .iter()
        .map(|(n, r)| {
            let reason = explain(n, target, r);
            launcher_log::append_line(&format!("Зависимости: {reason} ({r:?})"));
            reason
        })
        .collect())
}

pub(super) struct Completion<'a, N> {
    pub(super) net: &'a N,
    pub(super) game_dir: &'a Path,
    pub(super) target: &'a InstanceTarget,
}

impl<N: ModSource> Completion<'_, N> {
    pub(super) async fn run(&self, staging: &mut Staging, announce: Announce<'_>) -> Result<Vec<(DepNeed, Refusal)>, String> {
        let manifest = content::load_manifest(self.game_dir);
        let mut tried: HashSet<String> = HashSet::new();
        let mut failed = Vec::new();
        for _ in 0..ROUNDS {
            let fresh: HashSet<String> = staging.items.iter().filter(|i| i.entry.folder == MODS).map(|i| i.entry.file_name.clone()).collect();
            let needs: Vec<DepNeed> = check(&self.future_mods(staging, &manifest), self.target.loader.as_deref())
                .into_iter()
                .filter(|n| n.by_files.iter().any(|f| fresh.contains(f)) && !tried.contains(&n.id))
                .collect();
            if needs.is_empty() {
                break;
            }
            for n in needs {
                tried.insert(n.id.clone());
                match self.add(&n, staging, &manifest, announce).await {
                    Ok(()) => {}
                    Err(r @ Refusal::Offline(_)) => return Err(explain(&n, self.target, &r)),
                    Err(r) => failed.push((n, r)),
                }
            }
        }
        Ok(failed)
    }

    fn future_mods(&self, staging: &Staging, manifest: &ContentManifest) -> Vec<ModJar> {
        let leaving: Vec<String> = staging
            .items
            .iter()
            .filter(|i| i.entry.folder == MODS)
            .flat_map(|i| {
                let old = manifest.projects.get(&i.key).filter(|e| e.folder == MODS).map(|e| e.file_name.clone());
                old.into_iter().chain([i.entry.file_name.clone()])
            })
            .collect();
        let mut jars = scan(self.game_dir);
        jars.retain(|j| !leaving.iter().any(|f| f.eq_ignore_ascii_case(&j.file)));
        let waking = self.waking(staging, manifest);
        jars.extend(scan_disabled(self.game_dir).into_iter().filter(|j| waking.contains(&j.file)));
        jars.extend(
            staging
                .items
                .iter()
                .filter(|i| i.entry.folder == MODS)
                .map(|i| ModJar { file: i.entry.file_name.clone(), info: jar_info(&i.path) }),
        );
        jars
    }

    fn waking(&self, staging: &Staging, manifest: &ContentManifest) -> HashSet<String> {
        let mut out: HashSet<String> = staging.twins.iter().map(|(_, f)| format!("{f}.disabled")).collect();
        out.extend(
            staging
                .enable
                .iter()
                .filter_map(|k| manifest.dependency_file(k, self.game_dir))
                .filter_map(|p| p.file_name()?.to_str().map(str::to_string)),
        );
        out
    }

    async fn add(&self, n: &DepNeed, staging: &mut Staging, manifest: &ContentManifest, announce: Announce<'_>) -> Result<(), Refusal> {
        let ours = n.have_file.as_deref().and_then(|f| staging.items.iter().position(|i| i.entry.folder == MODS && i.entry.file_name == f));
        if n.outdated() && !ours.is_some_and(|at| staging.items[at].entry.dependency) {
            return Err(Refusal::Outdated);
        }
        let waking = self.waking(staging, manifest);
        if scan_disabled(self.game_dir).iter().any(|j| !waking.contains(&j.file) && declares(&j.info, &n.id)) {
            return Err(Refusal::Disabled);
        }
        announce(&label(n));
        let tracked = ours.map(|at| staging.items[at].key.clone()).filter(|k| !curseforge::is_cf(k));
        let mods = self.game_dir.join(MODS);
        let asking = staging
            .items
            .iter()
            .filter(|i| n.by_files.contains(&i.entry.file_name))
            .filter_map(|i| {
                if curseforge::is_cf(&i.key) {
                    let bytes = std::fs::read(&i.path).ok()?;
                    return Some(Asking::File { sha1: content::hex(&Sha1::digest(&bytes)) });
                }
                Some(Asking::Tracked { project: i.key.clone(), version: i.entry.version_id.clone() })
            })
            .collect();
        let skip = manifest
            .projects
            .iter()
            .filter(|(_, e)| e.folder == MODS && mods.join(&e.file_name).is_file())
            .map(|(k, _)| k.clone())
            .chain(staging.items.iter().map(|i| i.key.clone()))
            .filter(|k| Some(k) != tracked.as_ref())
            .collect();
        let found = Resolver::new(self.net, n, self.target).find(Hints { tracked, asking, skip }).await?;
        let name = found.jar_name()?;
        let known = known_as(n, &found.info);
        if let Some(file) = in_the_way(self.game_dir, None, &scan(self.game_dir), &found).first() {
            return Err(Refusal::Replace(file.clone()));
        }
        let path = staging.slot(&name).map_err(Refusal::Broken)?;
        std::fs::write(&path, &found.bytes).map_err(|e| Refusal::Broken(e.to_string()))?;
        if let Some(at) = ours {
            staging.items.remove(at);
        }
        launcher_log::append_line(&format!("Зависимости: добавил в установку «{}» — {name} ({})", label(n), found.release.project));
        staging.items.push(Staged {
            key: found.release.project.clone(),
            path,
            entry: InstalledEntry {
                version_id: found.release.id.clone(),
                file_name: name,
                folder: MODS.into(),
                dependency: true,
                requires: Some(found.release.requires.clone()),
                game_version: Some(self.target.game_version.clone()),
                loader: self.target.loader.clone(),
            },
            replaces: Vec::new(),
        });
        jobs::also(&known);
        Ok(())
    }
}
