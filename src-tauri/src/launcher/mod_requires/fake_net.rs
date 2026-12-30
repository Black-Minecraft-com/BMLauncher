use std::collections::HashMap;
use std::sync::Mutex;

use crate::launcher::content::InstanceTarget;
use crate::launcher::curseforge::lookup::Named;

use super::source::{JarPrint, ModSource, Release};

pub(crate) fn release(project: &str, id: &str, number: &str, requires: &[&str]) -> Release {
    Release {
        id: id.into(),
        project: project.into(),
        number: number.into(),
        stable: true,
        file_name: format!("{project}-{number}.jar"),
        url: format!("https://files.example/{id}.jar"),
        requires: requires.iter().map(|s| s.to_string()).collect(),
        ..Release::default()
    }
}

#[derive(Default)]
pub(crate) struct FakeNet {
    slugs: HashMap<String, String>,
    siblings: HashMap<String, Vec<(String, String)>>,
    fitting: HashMap<String, Vec<Release>>,
    other: HashMap<String, Vec<Release>>,
    jars: HashMap<String, Vec<u8>>,
    pub(super) offline: bool,
    downloads: Mutex<Vec<String>>,
}

impl FakeNet {
    pub(crate) fn slug(mut self, slug: &str, project: &str) -> Self {
        self.slugs.insert(slug.into(), project.into());
        self
    }

    pub(crate) fn sibling(mut self, of: &str, project: &str, name: &str) -> Self {
        self.siblings.entry(of.into()).or_default().push((project.into(), name.into()));
        self
    }

    pub(crate) fn fits(mut self, r: Release, bytes: Vec<u8>) -> Self {
        self.jars.insert(r.id.clone(), bytes);
        self.fitting.entry(r.project.clone()).or_default().push(r);
        self
    }

    pub(crate) fn elsewhere(mut self, r: Release, bytes: Vec<u8>) -> Self {
        self.jars.insert(r.id.clone(), bytes);
        self.other.entry(r.project.clone()).or_default().push(r);
        self
    }

    fn reach(&self) -> Result<(), String> {
        if self.offline { Err("Modrinth недоступен: нет сети".into()) } else { Ok(()) }
    }

    pub(crate) fn downloaded(&self) -> Vec<String> {
        self.downloads.lock().unwrap().clone()
    }
}

impl ModSource for FakeNet {
    async fn projects(&self, slug: &str) -> Result<Vec<String>, String> {
        self.reach()?;
        Ok(self.slugs.get(slug).cloned().into_iter().collect())
    }

    async fn release(&self, version_id: &str) -> Result<Option<Release>, String> {
        self.reach()?;
        Ok(self.fitting.values().chain(self.other.values()).flatten().find(|r| r.id == version_id).cloned())
    }

    async fn releases_of_jar(&self, _jar: &JarPrint) -> Result<Vec<Release>, String> {
        self.reach()?;
        Ok(Vec::new())
    }

    async fn same_author(&self, project: &str) -> Result<Vec<Named>, String> {
        self.reach()?;
        let list = self.siblings.get(project).into_iter().flatten();
        Ok(list.map(|(project, name)| Named { project: project.clone(), names: vec![name.clone()] }).collect())
    }

    async fn releases(&self, project: &str, target: Option<&InstanceTarget>) -> Result<Vec<Release>, String> {
        self.reach()?;
        let mut list = self.fitting.get(project).cloned().unwrap_or_default();
        if target.is_none() {
            list.extend(self.other.get(project).cloned().unwrap_or_default());
        }
        Ok(list)
    }

    async fn download(&self, release: &Release) -> Result<Vec<u8>, String> {
        self.reach()?;
        self.downloads.lock().unwrap().push(release.id.clone());
        self.jars.get(&release.id).cloned().ok_or_else(|| "Сервер ответил 404".into())
    }
}

impl Release {
    pub(crate) fn named(mut self, file_name: &str) -> Self {
        self.file_name = file_name.into();
        self
    }
}
