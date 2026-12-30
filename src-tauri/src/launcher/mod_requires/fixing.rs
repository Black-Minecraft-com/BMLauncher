use std::collections::HashSet;

use tauri::AppHandle;

use crate::launcher::content;
use crate::launcher::curseforge;
use crate::launcher::instance_lock;
use crate::launcher::instances;
use crate::launcher::jobs;
use crate::launcher::launcher_log;

use super::cache::scan;
use super::failure::{Refusal, explain, label};
use super::jar::ModJar;
use super::model::DepNeed;
use super::needs::check;
use super::prelaunch::announce;
use super::repair::{Announce, Consent, Repair};
use super::source::ModSource;
use super::stores::Stores;

pub(super) fn attach_files(needs: &mut [DepNeed], jars: &[ModJar]) {
    for n in needs {
        for by in n.by.clone() {
            let owner = jars.iter().find(|j| {
                j.info.own.iter().any(|p| p.id.eq_ignore_ascii_case(&by) || p.name.as_deref().is_some_and(|name| name.eq_ignore_ascii_case(&by)))
            });
            if let Some(j) = owner.filter(|j| !n.by_files.contains(&j.file)) {
                n.by_files.push(j.file.clone());
            }
        }
        if n.outdated() && n.have_file.is_none() {
            n.have_file = jars.iter().find(|j| j.info.own.iter().any(|p| p.id.eq_ignore_ascii_case(&n.id))).map(|j| j.file.clone());
        }
    }
}

async fn update_from_curseforge(app: &AppHandle, row_id: &str, game_dir: &std::path::Path, n: &DepNeed) -> Option<Result<(), String>> {
    let file = n.have_file.as_deref()?;
    let manifest = content::load_manifest(game_dir);
    let key = manifest
        .projects
        .iter()
        .find(|(k, e)| curseforge::is_cf(k) && e.folder == "mods" && e.file_name.eq_ignore_ascii_case(file))
        .map(|(k, _)| k.clone())?;
    Some(curseforge::install_version(app, row_id, &key, "mod", None).await.map(|_| ()))
}

struct Supplied {
    done: Vec<String>,
    refused: Vec<(DepNeed, Refusal)>,
    fresh: HashSet<String>,
}

async fn supply<S: ModSource>(repair: &Repair<'_, S>, needs: &[DepNeed], tell: Announce<'_>) -> Supplied {
    let mut out = Supplied { done: Vec::new(), refused: Vec::new(), fresh: HashSet::new() };
    for n in needs {
        if jobs::cancelled() {
            break;
        }
        match repair.one(n, tell).await {
            Ok(files) => {
                out.fresh.extend(files);
                out.done.push(label(n));
            }
            Err(r) => out.refused.push((n.clone(), r)),
        }
    }
    out
}

#[cfg(test)]
pub(crate) async fn fix_in<S: ModSource>(net: &S, game_dir: &std::path::Path, target: &content::InstanceTarget, needs: &[DepNeed]) -> bool {
    let mut needs = needs.to_vec();
    attach_files(&mut needs, &scan(game_dir));
    let repair = Repair { net, game_dir, target, consent: Consent::MayReplace, locked: false };
    supply(&repair, &needs, &|_: &str| {}).await.refused.is_empty()
}

pub async fn fix(app: &AppHandle, row_id: &str, needs: &[DepNeed]) -> Result<Vec<String>, String> {
    instance_lock::guard(row_id)?;
    let (vid, game_dir) = instances::resolve_launch_target(row_id)?;
    let target = content::target_for_version(&vid);
    let mut needs = needs.to_vec();
    attach_files(&mut needs, &scan(&game_dir));
    let net = Stores::new()?;
    let repair = Repair { net: &net, game_dir: &game_dir, target: &target, consent: Consent::MayReplace, locked: false };
    let tell = |name: &str| announce(app, "content", name);
    let Supplied { mut done, refused, fresh } = supply(&repair, &needs, &tell).await;
    if jobs::cancelled() {
        return Err(jobs::CANCELLED.into());
    }
    let mut failed = Vec::new();
    for (n, r) in refused {
        let by_site = match &r {
            Refusal::ByHand(key) => Some(curseforge::install_version(app, row_id, key, "mod", None).await.map(|_| ())),
            _ => update_from_curseforge(app, row_id, &game_dir, &n).await,
        };
        match by_site {
            Some(Ok(())) => done.push(label(&n)),
            Some(Err(e)) => failed.push((n, Refusal::Broken(e))),
            None => failed.push((n, r)),
        }
    }
    let more = jobs::or_cancel(repair.settle(Some(fresh), true, &tell)).await?;
    done.extend(more.done);
    failed.extend(more.failed);
    report(&target, done, &failed)
}

fn report(target: &content::InstanceTarget, done: Vec<String>, failed: &[(DepNeed, Refusal)]) -> Result<Vec<String>, String> {
    if failed.is_empty() {
        return Ok(done);
    }
    let reasons: Vec<String> = failed
        .iter()
        .map(|(n, r)| {
            let reason = explain(n, target, r);
            launcher_log::append_line(&format!("Зависимости: {reason} ({r:?})"));
            reason
        })
        .collect();
    Err(reasons.join("; "))
}

pub(crate) async fn add_missing(app: &AppHandle, row_id: &str, needs: &[DepNeed]) -> Result<Vec<String>, String> {
    instance_lock::guard(row_id)?;
    let (vid, game_dir) = instances::resolve_launch_target(row_id)?;
    let target = content::target_for_version(&vid);
    let mut needs = needs.to_vec();
    attach_files(&mut needs, &scan(&game_dir));
    let net = Stores::new()?;
    let repair = Repair { net: &net, game_dir: &game_dir, target: &target, consent: Consent::AddOnly, locked: instance_lock::is_locked(row_id) };
    let tell = |name: &str| announce(app, "launch", name);
    let work = async {
        let mut done = Vec::new();
        let mut failed = Vec::new();
        for n in &needs {
            match repair.one(n, &tell).await {
                Ok(_) => done.push(label(n)),
                Err(r) => failed.push((n.clone(), r)),
            }
        }
        (done, failed)
    };
    let (done, failed) = jobs::or_cancel(work).await?;
    report(&target, done, &failed)
}

pub fn instance_needs(row_id: &str) -> Result<Vec<DepNeed>, String> {
    let (vid, game_dir) = instances::resolve_launch_target(row_id)?;
    Ok(check(&scan(&game_dir), content::target_for_version(&vid).loader.as_deref()))
}
