use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use crate::launcher::content::{self, InstanceTarget};
use crate::launcher::curseforge;
use crate::launcher::curseforge::lookup::Named;
use crate::launcher::curseforge::watch::{CfFile, CfWatch};
use crate::launcher::launcher_log;

use super::source::{JarPrint, ModSource, Modrinth, Release};

const ANSWER_LIMIT: Duration = Duration::from_secs(20);
const PATIENCE: usize = 2;

impl From<CfFile> for Release {
    fn from(f: CfFile) -> Self {
        Self {
            number: f.name.trim_end_matches(".jar").to_string(),
            stable: f.channel == "release",
            url: f.url.unwrap_or_default(),
            id: f.id,
            project: f.project_id,
            file_name: f.file_name,
            sha1: f.sha1,
            requires: f.requires,
            loose: Vec::new(),
        }
    }
}

pub(crate) struct Stores {
    modrinth: Modrinth,
    curseforge: Option<CfWatch>,
    silent: AtomicUsize,
}

impl Stores {
    pub(crate) fn new() -> Result<Self, String> {
        Ok(Self { modrinth: Modrinth::new()?, curseforge: CfWatch::new().ok(), silent: AtomicUsize::new(0) })
    }

    async fn cf<T: Default>(&self, ask: impl AsyncFnOnce(&CfWatch) -> Result<T, String>) -> T {
        let Some(shop) = self.curseforge.as_ref().filter(|_| self.silent.load(Ordering::Relaxed) < PATIENCE) else {
            return T::default();
        };
        let answer = tokio::time::timeout(ANSWER_LIMIT, ask(shop)).await.unwrap_or_else(|_| Err("CurseForge долго не отвечает".into()));
        answer.unwrap_or_else(|e| {
            self.silent.fetch_add(1, Ordering::Relaxed);
            launcher_log::append_line(&format!("Зависимости: {e}"));
            T::default()
        })
    }
}

impl ModSource for Stores {
    async fn projects(&self, slug: &str) -> Result<Vec<String>, String> {
        let mut out = self.modrinth.projects(slug).await?;
        out.extend(self.cf(async |shop| shop.mods_by_slug(slug).await).await);
        Ok(out)
    }

    async fn release(&self, version_id: &str) -> Result<Option<Release>, String> {
        if curseforge::is_cf(version_id) {
            return Ok(self.cf(async |shop| shop.file(version_id).await).await.map(Release::from));
        }
        self.modrinth.release(version_id).await
    }

    async fn releases_of_jar(&self, jar: &JarPrint) -> Result<Vec<Release>, String> {
        let mut out = self.modrinth.releases_of_jar(jar).await?;
        out.extend(self.cf(async |shop| shop.file_of_jar(&jar.bytes, &jar.sha1).await).await.map(Release::from));
        Ok(out)
    }

    async fn releases(&self, project: &str, target: Option<&InstanceTarget>) -> Result<Vec<Release>, String> {
        if curseforge::is_cf(project) {
            return Ok(self.cf(async |shop| shop.fitting(project, target).await).await.into_iter().map(Release::from).collect());
        }
        self.modrinth.releases(project, target).await
    }

    async fn same_author(&self, project: &str) -> Result<Vec<Named>, String> {
        if curseforge::is_cf(project) {
            return Ok(self.cf(async |shop| shop.same_author(project).await).await);
        }
        self.modrinth.same_author(project).await
    }

    async fn download(&self, release: &Release) -> Result<Vec<u8>, String> {
        match &self.curseforge {
            Some(shop) if curseforge::is_cf(&release.project) => content::fetch_verified(&shop.client, &[release.url.clone()], &release.sha1).await,
            _ => self.modrinth.download(release).await,
        }
    }

    fn asked_everywhere(&self) -> bool {
        self.curseforge.is_some() && self.silent.load(Ordering::Relaxed) == 0
    }
}
