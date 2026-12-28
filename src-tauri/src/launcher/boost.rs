use std::collections::BTreeSet;
use std::path::Path;

use futures_util::future::join_all;
use serde::Serialize;
use tauri::AppHandle;

use crate::launcher::content::{self, ContentManifest, InstanceTarget};
use crate::launcher::content_deps;
use crate::launcher::instances;
use crate::launcher::launcher_log;
use crate::launcher::mod_dupes::jar_mods;

#[cfg(test)]
mod tests;

const MODS: &str = "mods";
const DISABLED: &str = ".disabled";

struct Choice {
    project: &'static str,
    title: &'static str,
}

struct Slot {
    id: &'static str,
    choices: &'static [Choice],
    taken_by: &'static [&'static str],
    clashes: &'static [&'static str],
}

const OTHER_RENDERERS: &[&str] = &["optifine", "optifabric", "vulkanmod"];

const SLOTS: &[Slot] = &[
    Slot {
        id: "render",
        choices: &[
            Choice { project: "AANobbMI", title: "Sodium" },
            Choice { project: "sk9rgfiA", title: "Embeddium" },
            Choice { project: "4ZqxOvjD", title: "Rubidium" },
        ],
        taken_by: &["sodium", "embeddium", "rubidium", "magnesium", "xenon", "canvas", "optifine", "optifabric", "vulkanmod"],
        clashes: &[],
    },
    Slot {
        id: "logic",
        choices: &[Choice { project: "gvQqBUqZ", title: "Lithium" }, Choice { project: "qa2H4BS9", title: "Canary" }],
        taken_by: &["lithium", "canary", "radium"],
        clashes: &[],
    },
    Slot {
        id: "memory",
        choices: &[Choice { project: "uXXizFIs", title: "FerriteCore" }],
        taken_by: &["ferritecore"],
        clashes: &[],
    },
    Slot {
        id: "loading",
        choices: &[Choice { project: "nmDcB62a", title: "ModernFix" }],
        taken_by: &["modernfix"],
        clashes: &[],
    },
    Slot {
        id: "hidden",
        choices: &[Choice { project: "NNAgCjsB", title: "Entity Culling" }],
        taken_by: &["entityculling"],
        clashes: &[],
    },
    Slot {
        id: "screen",
        choices: &[Choice { project: "5ZwdcRci", title: "ImmediatelyFast" }],
        taken_by: &["immediatelyfast"],
        clashes: OTHER_RENDERERS,
    },
    Slot {
        id: "small",
        choices: &[Choice { project: "g96Z4WVZ", title: "BadOptimizations" }],
        taken_by: &["badoptimizations"],
        clashes: OTHER_RENDERERS,
    },
    Slot {
        id: "background",
        choices: &[Choice { project: "LQ3K71Q1", title: "Dynamic FPS" }],
        taken_by: &["dynamic_fps"],
        clashes: &[],
    },
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum State {
    Free,
    On,
    Off,
    Yours,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BoostItem {
    slot: &'static str,
    title: String,
    state: State,
    file: Option<String>,
    needed_by: Vec<String>,
}

#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BoostView {
    items: Vec<BoostItem>,
    offline: bool,
}

struct Jar {
    file: String,
    on_disk: String,
    ids: Vec<String>,
    name: String,
}

impl Jar {
    fn enabled(&self) -> bool {
        self.file == self.on_disk
    }

    fn is_any(&self, ids: &[&str]) -> bool {
        self.ids.iter().any(|id| ids.contains(&id.as_str()))
    }
}

struct Shelf {
    jars: Vec<Jar>,
    manifest: ContentManifest,
}

impl Shelf {
    fn read(game_dir: &Path) -> Self {
        let mut jars = Vec::new();
        for entry in std::fs::read_dir(game_dir.join(MODS)).into_iter().flatten().flatten() {
            let Some(on_disk) = entry.file_name().to_str().map(str::to_string) else { continue };
            let file = on_disk.strip_suffix(DISABLED).unwrap_or(&on_disk).to_string();
            if !file.to_ascii_lowercase().ends_with(".jar") || !entry.path().is_file() {
                continue;
            }
            let found = jar_mods(&entry.path());
            let mut ids: Vec<String> = found.iter().map(|m| m.id.replace('-', "_").to_ascii_lowercase()).collect();
            if file.to_ascii_lowercase().contains("optifine") {
                ids.push("optifine".into());
            }
            let name = found.into_iter().find_map(|m| m.name).unwrap_or_else(|| file.trim_end_matches(".jar").to_string());
            jars.push(Jar { file, on_disk, ids, name });
        }
        jars.sort_by(|a, b| a.file.cmp(&b.file));
        Self { jars, manifest: content::load_manifest(game_dir) }
    }

    fn project_of(&self, jar: &Jar) -> Option<&str> {
        self.manifest.projects.iter().find(|(_, e)| e.folder == MODS && e.file_name == jar.file).map(|(k, _)| k.as_str())
    }

    fn ours(&self, jar: &Jar) -> bool {
        self.project_of(jar).is_some_and(|p| self.manifest.boosted.contains(p))
    }

    fn occupant(&self, slot: &Slot) -> Option<&Jar> {
        self.jars.iter().filter(|j| j.is_any(slot.taken_by)).max_by_key(|j| (j.enabled(), !self.ours(j)))
    }

    fn clashes(&self, slot: &Slot) -> bool {
        self.jars.iter().any(|j| j.enabled() && j.is_any(slot.clashes))
    }

    fn needs(&self, jar: &Jar, project: &str) -> bool {
        self.project_of(jar).and_then(|p| self.manifest.projects.get(p)).is_some_and(|e| {
            e.requires.iter().flatten().any(|id| self.manifest.resolve(id).as_deref() == Some(project))
        })
    }

    fn needed_by(&self, project: &str) -> Vec<String> {
        self.jars.iter().filter(|j| !self.ours(j) && self.needs(j, project)).map(|j| j.name.clone()).collect()
    }

    fn taken(&self, slot: &Slot) -> Option<BoostItem> {
        let jar = self.occupant(slot)?;
        let ours = self.ours(jar);
        let title = slot.choices.iter().find(|c| self.project_of(jar) == Some(c.project)).map_or_else(|| jar.name.clone(), |c| c.title.to_string());
        Some(BoostItem {
            slot: slot.id,
            title,
            state: match (ours, jar.enabled()) {
                (false, _) => State::Yours,
                (true, true) => State::On,
                (true, false) => State::Off,
            },
            file: ours.then(|| jar.on_disk.clone()),
            needed_by: self.project_of(jar).filter(|_| ours).map(|p| self.needed_by(p)).unwrap_or_default(),
        })
    }

    fn leaving(&self) -> Vec<String> {
        let mut gone: BTreeSet<&str> = BTreeSet::new();
        let known = self.jars.iter().all(|j| {
            self.project_of(j).and_then(|p| self.manifest.projects.get(p)).is_some_and(|e| e.requires.is_some())
        });
        loop {
            let next = self.jars.iter().find(|j| {
                let Some(project) = self.project_of(j) else { return false };
                let dependency = self.manifest.projects.get(project).is_some_and(|e| e.dependency);
                self.ours(j)
                    && !gone.contains(j.on_disk.as_str())
                    && (!dependency || known)
                    && !self.jars.iter().any(|other| {
                        !gone.contains(other.on_disk.as_str()) && (dependency || !self.ours(other)) && self.needs(other, project)
                    })
            });
            match next {
                Some(jar) => gone.insert(&jar.on_disk),
                None => break,
            };
        }
        gone.into_iter().map(str::to_string).collect()
    }
}

async fn offer(client: &reqwest::Client, slot: &'static Slot, target: &InstanceTarget) -> Result<Option<&'static Choice>, String> {
    for choice in slot.choices {
        match content::has_release(client, choice.project, target).await {
            Ok(true) => return Ok(Some(choice)),
            Ok(false) => {}
            Err(e) => return Err(e),
        }
    }
    Ok(None)
}

async fn read(row_id: &str) -> Result<(Shelf, InstanceTarget), String> {
    let (version, game_dir) = instances::resolve_launch_target(row_id)?;
    let shelf = tokio::task::spawn_blocking(move || Shelf::read(&game_dir)).await.map_err(|e| e.to_string())?;
    Ok((shelf, content::target_for_version(&version)))
}

pub async fn view(row_id: &str) -> Result<BoostView, String> {
    let (shelf, target) = read(row_id).await?;
    if target.loader.is_none() {
        return Ok(BoostView::default());
    }
    let client = content::http()?;
    let found = join_all(SLOTS.iter().map(|slot| async {
        if let Some(item) = shelf.taken(slot) {
            return Ok(Some(item));
        }
        if shelf.clashes(slot) {
            return Ok(None);
        }
        let choice = offer(&client, slot, &target).await?;
        Ok::<_, String>(choice.map(|c| BoostItem { slot: slot.id, title: c.title.into(), state: State::Free, file: None, needed_by: Vec::new() }))
    }))
    .await;
    let offline = found.iter().any(Result::is_err);
    if let Some(e) = found.iter().find_map(|f| f.as_ref().err()) {
        launcher_log::append_line(&format!("Ускорить «{row_id}»: не узнал, какие моды есть: {e}"));
    }
    Ok(BoostView { items: found.into_iter().flatten().flatten().collect(), offline })
}

pub async fn install(app: &AppHandle, row_id: &str, slots: &[String]) -> Result<Vec<String>, String> {
    let (shelf, target) = read(row_id).await?;
    let client = content::http()?;
    let mut projects: Vec<String> = Vec::new();
    for slot in SLOTS.iter().filter(|s| slots.iter().any(|id| id == s.id)) {
        if shelf.occupant(slot).is_some() || shelf.clashes(slot) {
            continue;
        }
        if let Some(choice) = offer(&client, slot, &target).await? {
            projects.push(choice.project.into());
        }
    }
    if projects.is_empty() {
        return Ok(Vec::new());
    }
    let (installed, refused) = content::install_set(app, row_id, &projects).await?;
    launcher_log::append_line(&format!("Ускорить «{row_id}»: поставлено {}, пропущено {}", installed.len(), refused.len()));
    Ok(refused.into_iter().filter_map(|r| title_of(&r.project)).collect())
}

fn title_of(project: &str) -> Option<String> {
    SLOTS.iter().flat_map(|s| s.choices).find(|c| c.project == project).map(|c| c.title.to_string())
}

pub fn remove(row_id: &str) -> Result<usize, String> {
    let (_, game_dir) = instances::resolve_launch_target(row_id)?;
    let files = Shelf::read(&game_dir).leaving();
    content_deps::remove_mods(row_id, &files)?;
    let mut manifest = content::load_manifest(&game_dir);
    let ContentManifest { projects, boosted, .. } = &mut manifest;
    boosted.retain(|p| projects.contains_key(p));
    content::save_manifest(&game_dir, &manifest)?;
    launcher_log::append_line(&format!("Ускорить «{row_id}»: убрано {}", files.len()));
    Ok(files.len())
}
