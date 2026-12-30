use std::path::Path;

use crate::launcher::content::{self, InstanceTarget};
use crate::launcher::curseforge;
use crate::launcher::launcher_log;

use super::cache::scan;
use super::jar::info_of_bytes;
use super::repair::{Consent, Repair, first_id, tracked_key};
use super::resolve::Found;
use super::source::{JarPrint, ModSource, Release};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Wish {
    Newer,
    Fitting,
    Same,
}

pub(crate) struct Renewal<'a, S> {
    pub(crate) net: &'a S,
    pub(crate) game_dir: &'a Path,
    pub(crate) target: &'a InstanceTarget,
    pub(crate) file: &'a str,
    pub(crate) wish: Wish,
}

pub(crate) fn curseforge_key(game_dir: &Path, file: &str) -> Option<(String, String)> {
    let manifest = content::load_manifest(game_dir);
    let key = tracked_key(&manifest, file).filter(|k| curseforge::is_cf(k))?;
    let version = manifest.projects.get(&key).map(|e| e.version_id.clone()).unwrap_or_default();
    Some((key, version))
}

impl<S: ModSource> Renewal<'_, S> {
    async fn origin(&self) -> Result<Option<(String, String)>, String> {
        let manifest = content::load_manifest(self.game_dir);
        let tracked = tracked_key(&manifest, self.file).filter(|k| !curseforge::is_cf(k));
        if let Some(key) = tracked {
            let version = manifest.projects.get(&key).map(|e| e.version_id.clone()).unwrap_or_default();
            return Ok(Some((key, version)));
        }
        let Ok(bytes) = std::fs::read(self.game_dir.join("mods").join(self.file)) else { return Ok(None) };
        let known = self.net.releases_of_jar(&JarPrint::of(bytes)).await?;
        Ok(known.into_iter().next().map(|r| (r.project, r.id)))
    }

    async fn pick(&self) -> Result<Option<Release>, String> {
        let Some((project, version)) = self.origin().await? else { return Ok(None) };
        let mut list = self.net.releases(&project, Some(self.target)).await?;
        list.retain(|r| !r.url.is_empty());
        if let Some(at) = list.iter().position(|r| r.id == version) {
            if self.wish == Wish::Same {
                return Ok(Some(list.swap_remove(at)));
            }
            list.truncate(at);
        }
        let stable = list.iter().position(|r| r.stable).unwrap_or(0);
        Ok((!list.is_empty()).then(|| list.swap_remove(stable)))
    }

    pub(crate) async fn offer(&self) -> Option<String> {
        self.pick().await.ok().flatten().map(|r| r.number)
    }

    pub(crate) async fn run(&self) -> Result<String, String> {
        let Some(release) = self.pick().await? else {
            return Err("Подходящей версии этого мода сейчас нет".into());
        };
        let bytes = self.net.download(&release).await?;
        let info = info_of_bytes(&bytes);
        let jars = scan(self.game_dir);
        let was = jars.iter().find(|j| j.file == self.file).and_then(|j| first_id(&j.info));
        let now = first_id(&info);
        if now.is_none() || (was.is_some() && was != now) {
            return Err("Скачался не тот мод, оставил всё как было".into());
        }
        let number = release.number.clone();
        let repair = Repair { net: self.net, game_dir: self.game_dir, target: self.target, consent: Consent::MayReplace, locked: false };
        let name = repair.place(Some(self.file), &jars, &Found { release, bytes, info }).map_err(|e| format!("Не получилось заменить мод: {e:?}"))?;
        launcher_log::append_line(&format!("Пиксель-доктор: заменил «{}» на «{name}», версия {number}", self.file));
        Ok(name)
    }
}
