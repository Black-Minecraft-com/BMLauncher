use std::collections::HashMap;
use std::future::Future;
use std::path::Path;

use serde_json::Value;

use super::manifest::ContentManifest;
use super::target::InstanceTarget;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Link {
    pub(crate) project: Option<String>,
    pub(crate) version: Option<String>,
}

#[derive(Clone, Debug, Default)]
pub(crate) struct Pick {
    pub(crate) project: String,
    pub(crate) version: String,
    pub(crate) number: String,
    pub(crate) title: String,
    pub(crate) file_name: String,
    pub(crate) size: u64,
    pub(crate) fits: bool,
    pub(crate) links: Vec<Link>,
    pub(crate) source: Value,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Miss {
    NotFound,
    NoVersion,
    Failed(String),
}

pub(crate) trait Shop: Sync {
    const PLACE: &'static str;

    fn best(&self, project: &str) -> impl Future<Output = Result<Pick, Miss>> + Send;
    fn exact(&self, version: &str) -> impl Future<Output = Result<Pick, Miss>> + Send;
    fn title(&self, project: &str) -> impl Future<Output = Option<String>> + Send;
    fn fetch(&self, pick: &Pick, dest: &Path) -> impl Future<Output = Result<(), String>> + Send;
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Skip {
    NoVersion,
    NotFound,
    AlreadyInstalled,
    Conflict { kept: String },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Skipped {
    pub(crate) project: String,
    pub(crate) name: String,
    pub(crate) by: String,
    pub(crate) why: Skip,
}

impl Skipped {
    pub(crate) fn explain(&self, target: &InstanceTarget, place: &str) -> String {
        let name = &self.name;
        let why = match &self.why {
            Skip::NoVersion => format!("У мода «{name}» нет версии под Minecraft {}", target.label()),
            Skip::NotFound => format!("Не нашёл мод «{name}» на {place}"),
            Skip::AlreadyInstalled => format!("Мод «{name}» уже стоит"),
            Skip::Conflict { kept } => format!("Мод «{name}» просят сразу в двух версиях, взял {kept}"),
        };
        format!("{why} — нужен для «{}»", self.by)
    }
}

#[derive(Debug)]
pub(crate) struct Planned {
    pub(crate) pick: Pick,
    pub(crate) requires: Vec<String>,
}

#[derive(Debug, Default)]
pub(crate) struct Plan {
    pub(crate) items: Vec<Planned>,
    pub(crate) skipped: Vec<Skipped>,
}

impl Plan {
    pub(crate) fn item(&self, project: &str) -> Option<&Planned> {
        self.items.iter().find(|i| i.pick.project == project)
    }

    pub(crate) fn is_ready(&self, project: &str) -> bool {
        self.skipped.iter().any(|s| s.project == project && s.why == Skip::AlreadyInstalled)
    }
}

pub(crate) struct Planner<'a, S> {
    pub(crate) shop: &'a S,
    pub(crate) game_dir: &'a Path,
    pub(crate) target: &'a InstanceTarget,
    pub(crate) manifest: &'a ContentManifest,
}

impl<S: Shop> Planner<'_, S> {
    pub(crate) async fn build(&self, project: &str, version: Option<&str>) -> Result<Plan, String> {
        let (root, real) = self.root(project, version).await?;
        let mut same: HashMap<String, String> = HashMap::from([(real, project.to_string())]);
        let mut plan = Plan { items: vec![Planned { pick: root, requires: Vec::new() }], skipped: Vec::new() };
        let mut at = 0;
        while at < plan.items.len() {
            for link in plan.items[at].pick.links.clone() {
                self.follow(&mut plan, at, &link, &mut same).await?;
            }
            at += 1;
        }
        Ok(plan)
    }

    async fn root(&self, project: &str, version: Option<&str>) -> Result<(Pick, String), String> {
        let found = match version.filter(|v| !v.is_empty()) {
            Some(v) => {
                let pick = self.shop.exact(v).await;
                if pick.as_ref().is_ok_and(|p| p.project != project) {
                    return Err("Эта версия от другого проекта".into());
                }
                pick
            }
            None => self.shop.best(project).await,
        };
        let mut pick = found.map_err(|m| match m {
            Miss::NotFound => format!("Не найдено на {}", S::PLACE),
            Miss::NoVersion => format!("Нет подходящей версии для Minecraft {}", self.target.game_version),
            Miss::Failed(e) => e,
        })?;
        let real = std::mem::replace(&mut pick.project, project.to_string());
        Ok((pick, real))
    }

    async fn follow(&self, plan: &mut Plan, at: usize, link: &Link, same: &mut HashMap<String, String>) -> Result<(), String> {
        let mut pinned: Option<Pick> = None;
        let project = match (&link.project, &link.version) {
            (Some(p), _) => p.clone(),
            (None, Some(v)) => match self.shop.exact(v).await {
                Ok(p) => {
                    let id = p.project.clone();
                    pinned = Some(p);
                    id
                }
                Err(Miss::Failed(e)) => return Err(e),
                Err(_) => return Err(self.skipped(plan, at, v, v.clone(), Skip::NotFound).await.explain(self.target, S::PLACE)),
            },
            (None, None) => return Ok(()),
        };
        let project = same.get(&project).cloned().unwrap_or(project);
        if !plan.items[at].requires.contains(&project) {
            plan.items[at].requires.push(project.clone());
        }
        if plan.is_ready(&project) {
            return Ok(());
        }
        let planned = plan.item(&project).map(|i| (i.pick.version.clone(), i.pick.number.clone()));
        if planned.as_ref().is_some_and(|(v, _)| link.version.as_ref().is_none_or(|want| want == v)) {
            return Ok(());
        }
        if planned.is_none() && self.manifest.dependency_file(&project, self.game_dir).is_some() {
            let name = project.clone();
            let ready = self.skipped(plan, at, &project, name, Skip::AlreadyInstalled).await;
            plan.skipped.push(ready);
            return Ok(());
        }
        if let (None, Some(v)) = (&pinned, &link.version) {
            pinned = match self.shop.exact(v).await {
                Ok(p) => Some(p),
                Err(Miss::Failed(e)) => return Err(e),
                Err(_) => None,
            };
        }
        let pinned = pinned.filter(|p| p.fits && (p.project == project || same.get(&p.project) == Some(&project)));
        if let Some((_, kept)) = planned {
            let known = plan.skipped.iter().any(|s| s.project == project && matches!(s.why, Skip::Conflict { .. }));
            if pinned.is_some() && !known {
                let name = self.name_of(&project).await;
                let clash = self.skipped(plan, at, &project, name, Skip::Conflict { kept }).await;
                plan.skipped.push(clash);
            }
            return Ok(());
        }
        let found = match pinned {
            Some(p) => Ok(p),
            None => self.shop.best(&project).await,
        };
        let why = match found {
            Ok(mut pick) => {
                let real = std::mem::replace(&mut pick.project, project.clone());
                same.insert(real, project);
                plan.items.push(Planned { pick, requires: Vec::new() });
                return Ok(());
            }
            Err(Miss::Failed(e)) => return Err(e),
            Err(Miss::NotFound) => Skip::NotFound,
            Err(Miss::NoVersion) => Skip::NoVersion,
        };
        let name = self.name_of(&project).await;
        Err(self.skipped(plan, at, &project, name, why).await.explain(self.target, S::PLACE))
    }

    async fn name_of(&self, project: &str) -> String {
        self.shop.title(project).await.unwrap_or_else(|| project.to_string())
    }

    async fn skipped(&self, plan: &Plan, at: usize, project: &str, name: String, why: Skip) -> Skipped {
        let parent = &plan.items[at].pick;
        let by = if why == Skip::AlreadyInstalled { parent.title.clone() } else { self.name_of(&parent.project).await };
        Skipped { project: project.to_string(), name, by, why }
    }
}
