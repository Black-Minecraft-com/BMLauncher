use std::path::Path;

use serde_json::Value;
use tauri::AppHandle;

use crate::launcher::instances;
use crate::launcher::packs;

use super::api::{api_get, http, urlencode};
use super::bundle::{self, Order};
use super::download::{download_file, find_version};
use super::manifest::{load_manifest, save_manifest};
use super::plan::{Link, Miss, Pick, Shop};
use super::target::{InstanceTarget, compatible_loaders, folder_for, target_for_version};

pub fn enable_resource_pack(row_id: &str, project_id: &str) -> Result<bool, String> {
    crate::launcher::instance_lock::guard(row_id)?;
    let (vid, game_dir) = instances::resolve_launch_target(row_id)?;
    let manifest = load_manifest(&game_dir);
    let entry = manifest.projects.get(project_id).ok_or("Пак не найден в сборке — сначала поставь его")?;
    packs::enable(&game_dir, &target_for_version(&vid).game_version, &entry.file_name)
}

pub async fn install(app: &AppHandle, row_id: &str, project_id: &str, project_type: &str) -> Result<Vec<String>, String> {
    install_version(app, row_id, project_id, project_type, None).await
}

pub async fn install_version(
    app: &AppHandle,
    row_id: &str,
    project_id: &str,
    project_type: &str,
    version_id: Option<&str>,
) -> Result<Vec<String>, String> {
    crate::launcher::instance_lock::guard(row_id)?;
    let folder = folder_for(project_type)?;
    let (vid, game_dir) = instances::resolve_launch_target(row_id)?;
    let target = target_for_version(&vid);
    let shop = ModrinthShop { client: http()?, target: &target, project_type };
    let order = Order { game_dir: &game_dir, target: &target, folder, project: project_id, version: version_id };
    bundle::install(app, row_id, &shop, &order).await
}

pub(crate) async fn install_set(app: &AppHandle, row_id: &str, projects: &[String]) -> Result<(Vec<String>, Vec<bundle::Refused>), String> {
    crate::launcher::instance_lock::guard(row_id)?;
    let (vid, game_dir) = instances::resolve_launch_target(row_id)?;
    let target = target_for_version(&vid);
    let shop = ModrinthShop { client: http()?, target: &target, project_type: "mod" };
    bundle::install_many(app, row_id, &shop, &game_dir, &target, projects).await
}

pub(crate) async fn has_release(client: &reqwest::Client, project: &str, target: &InstanceTarget) -> Result<bool, String> {
    let found = find_version(client, project, target, "mod").await?;
    Ok(found.is_some_and(|v| v["version_type"].as_str() == Some("release")))
}

struct ModrinthShop<'a> {
    client: reqwest::Client,
    target: &'a InstanceTarget,
    project_type: &'a str,
}

fn miss(e: String) -> Miss {
    if e == "Не найдено на Modrinth" { Miss::NotFound } else { Miss::Failed(e) }
}

fn main_file(version: &Value) -> Option<&Value> {
    let files = version["files"].as_array()?;
    files.iter().find(|f| f["primary"].as_bool() == Some(true)).or_else(|| files.first())
}

pub(super) fn read_pick(version: Value, target: &InstanceTarget, project_type: &str) -> Result<Pick, Miss> {
    let text = |v: &Value| v.as_str().unwrap_or_default().to_string();
    let file = main_file(&version).ok_or_else(|| Miss::Failed("У версии нет файлов".into()))?;
    let (file_name, size) = (text(&file["filename"]), file["size"].as_u64().unwrap_or(0));
    let has = |list: &Value, want: &str| list.as_array().into_iter().flatten().any(|v| v.as_str() == Some(want));
    let mods = project_type == "mod";
    let loader_ok = !mods || compatible_loaders(target.loader.as_deref()).iter().any(|l| has(&version["loaders"], l));
    Ok(Pick {
        project: text(&version["project_id"]),
        version: text(&version["id"]),
        number: text(&version["version_number"]),
        title: version["name"].as_str().filter(|n| !n.is_empty()).unwrap_or(&file_name).to_string(),
        fits: loader_ok && has(&version["game_versions"], &target.game_version),
        links: if mods { required_links(&version) } else { Vec::new() },
        file_name,
        size,
        source: version,
    })
}

impl Shop for ModrinthShop<'_> {
    const PLACE: &'static str = "Modrinth";

    async fn best(&self, project: &str) -> Result<Pick, Miss> {
        let found = find_version(&self.client, project, self.target, self.project_type).await.map_err(miss)?;
        read_pick(found.ok_or(Miss::NoVersion)?, self.target, self.project_type)
    }

    async fn exact(&self, version: &str) -> Result<Pick, Miss> {
        let found = api_get(&self.client, &format!("/version/{}", urlencode(version))).await.map_err(miss)?;
        read_pick(found, self.target, self.project_type)
    }

    async fn title(&self, project: &str) -> Option<String> {
        let found = api_get(&self.client, &format!("/project/{}", urlencode(project))).await.ok()?;
        found["title"].as_str().filter(|t| !t.is_empty()).map(str::to_string)
    }

    async fn fetch(&self, pick: &Pick, dest: &Path) -> Result<(), String> {
        let file = main_file(&pick.source).ok_or("У версии нет файлов")?;
        download_file(&self.client, file, dest).await
    }
}

pub(crate) fn required_links(version: &Value) -> Vec<Link> {
    let id = |v: &Value| v.as_str().filter(|s| !s.is_empty()).map(str::to_string);
    let mut out: Vec<Link> = Vec::new();
    for dep in version["dependencies"].as_array().into_iter().flatten() {
        let link = Link { project: id(&dep["project_id"]), version: id(&dep["version_id"]) };
        let empty = link.project.is_none() && link.version.is_none();
        if dep["dependency_type"].as_str() == Some("required") && !empty && !out.contains(&link) {
            out.push(link);
        }
    }
    out
}

pub(crate) fn required_projects(version: &Value) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for id in required_links(version).into_iter().filter_map(|l| l.project) {
        if !out.contains(&id) {
            out.push(id);
        }
    }
    out
}

#[cfg(not(test))]
pub(crate) fn to_trash(path: &Path) -> Result<(), String> {
    trash::delete(path).map_err(|e| format!("Не получилось убрать {} в корзину: {e}", path.display()))
}

#[cfg(test)]
pub(crate) fn to_trash(path: &Path) -> Result<(), String> {
    std::fs::remove_file(path).map_err(|e| e.to_string())
}

fn guard_world(game_dir: &Path, folder: &str, pack: &Path) -> Result<(), String> {
    let Some(world) = folder.strip_suffix("/datapacks") else { return Ok(()) };
    if !packs::baked_into(&game_dir.join(world), pack) {
        return Ok(());
    }
    let name = world.trim_start_matches("saves/");
    Err(format!("Из этого датапака уже сделаны земли мира «{name}». Без него мир не откроется, поэтому я его не убираю"))
}

pub fn remove(row_id: &str, project_id: &str) -> Result<(), String> {
    let (_, game_dir) = instances::resolve_launch_target(row_id)?;
    let mut manifest = load_manifest(&game_dir);
    if let Some(entry) = manifest.projects.remove(project_id) {
        if let Some(path) = entry.file_on_disk(&game_dir) {
            guard_world(&game_dir, &entry.folder, &path)?;
            to_trash(&path)?;
        }
        manifest.forget_file(&entry.folder, &entry.file_name, None);
        save_manifest(&game_dir, &manifest)?;
    }
    Ok(())
}
