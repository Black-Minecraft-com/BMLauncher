use std::path::{Path, PathBuf};

use serde_json::{Value, json};
use tauri::AppHandle;

use crate::launcher::content::{self, InstanceTarget, Link, Miss, Pick, Shop};
use crate::launcher::instances;
use crate::launcher::mod_requires::Wish;

use super::api::{http, opt_url, text};
use super::download::{get_file, manual_page};
use super::files::{best_file, file_info, file_sha1, find_file, required_mods};
use super::ids::{file_game_versions, file_loaders, project_key, project_num, version_key, version_nums};
use super::project::mod_info;

pub async fn install_version(
    app: &AppHandle,
    row_id: &str,
    project_id: &str,
    project_type: &str,
    version_id: Option<&str>,
) -> Result<Vec<String>, String> {
    crate::launcher::instance_lock::guard(row_id)?;
    let folder = content::folder_for(project_type)?;
    let (vid, game_dir) = instances::resolve_launch_target(row_id)?;
    let target = content::target_for_version(&vid);
    let shop = CurseForgeShop { app, client: http()?, target: &target, project_type };
    let project = project_key(project_num(project_id)?);
    let order = content::Order { game_dir: &game_dir, target: &target, folder, project: &project, version: version_id };
    content::install_bundle(app, row_id, &shop, &order).await
}

pub(crate) async fn fresh_version(target: &InstanceTarget, project_id: &str, version_id: &str, wish: Wish) -> Option<String> {
    let project = project_num(project_id).ok()?;
    let file = find_file(&http().ok()?, project, target, "mod").await.ok()??;
    let id = file["id"].as_u64()?;
    let current = version_nums(version_id).map(|(_, f)| f).unwrap_or(0);
    let good = match wish {
        Wish::Newer => id > current,
        Wish::Fitting => id != current,
        Wish::Same => true,
    };
    good.then(|| file["displayName"].as_str().unwrap_or_default().to_string())
}

struct CurseForgeShop<'a> {
    app: &'a AppHandle,
    client: reqwest::Client,
    target: &'a InstanceTarget,
    project_type: &'a str,
}

fn miss(e: String) -> Miss {
    if e == "Не найдено на CurseForge" { Miss::NotFound } else { Miss::Failed(e) }
}

impl CurseForgeShop<'_> {
    async fn pick(&self, mod_id: u64, file: Value) -> Result<Pick, Miss> {
        let m = mod_info(&self.client, mod_id).await.map_err(miss)?;
        Ok(read_pick(mod_id, m, file, self.target, self.project_type))
    }
}

fn read_pick(mod_id: u64, m: Value, file: Value, target: &InstanceTarget, project_type: &str) -> Pick {
    let mods = project_type == "mod";
    let loaders = file_loaders(&file);
    let loader_ok = !mods || loaders.is_empty() || content::compatible_loaders(target.loader.as_deref()).iter().any(|l| loaders.iter().any(|x| x == l));
    let links = required_mods(&file).into_iter().map(|id| Link { project: Some(project_key(id)), version: None });
    Pick {
        project: project_key(mod_id),
        version: version_key(mod_id, file["id"].as_u64().unwrap_or(0)),
        number: text(&file["displayName"]),
        title: text(&m["name"]),
        file_name: text(&file["fileName"]),
        size: file["fileLength"].as_u64().unwrap_or(0),
        fits: loader_ok && file_game_versions(&file).contains(&target.game_version),
        links: if mods { links.collect() } else { Vec::new() },
        source: json!({ "mod": m, "file": file }),
    }
}

impl Shop for CurseForgeShop<'_> {
    const PLACE: &'static str = "CurseForge";

    async fn best(&self, project: &str) -> Result<Pick, Miss> {
        let mod_id = project_num(project).map_err(Miss::Failed)?;
        let file = find_file(&self.client, mod_id, self.target, self.project_type).await.map_err(miss)?;
        self.pick(mod_id, file.ok_or(Miss::NoVersion)?).await
    }

    async fn exact(&self, version: &str) -> Result<Pick, Miss> {
        let (mod_id, file_id) = version_nums(version).map_err(Miss::Failed)?;
        let file = file_info(&self.client, mod_id, file_id).await.map_err(miss)?;
        self.pick(mod_id, file).await
    }

    async fn title(&self, project: &str) -> Option<String> {
        let m = mod_info(&self.client, project_num(project).ok()?).await.ok()?;
        m["name"].as_str().filter(|n| !n.is_empty()).map(str::to_string)
    }

    async fn fetch(&self, pick: &Pick, dest: &Path) -> Result<(), String> {
        get_file(self.app, &self.client, &pick.source["mod"], &pick.source["file"], dest, "content").await
    }
}

pub async fn datapack_plan(row_id: &str, project_id: &str) -> Result<content::DatapackPlan, String> {
    let (vid, game_dir) = instances::resolve_launch_target(row_id)?;
    let target = content::target_for_version(&vid);
    let client = http()?;
    let mod_id = project_num(project_id)?;
    if target.loader.is_some() && best_file(&client, mod_id, &target, "mod").await.is_ok() {
        return Ok(content::DatapackPlan::Mod);
    }
    if let Err(e) = best_file(&client, mod_id, &target, "datapack").await {
        return Ok(content::DatapackPlan::Unavailable { reason: e });
    }
    Ok(content::DatapackPlan::World { worlds: content::list_worlds(&game_dir) })
}

pub async fn install_datapack(app: &AppHandle, row_id: &str, project_id: &str, world: Option<&str>) -> Result<Vec<String>, String> {
    crate::launcher::instance_lock::guard(row_id)?;
    let Some(world) = world.filter(|w| !w.is_empty()) else {
        return install_version(app, row_id, project_id, "mod", None).await;
    };
    let (vid, game_dir) = instances::resolve_launch_target(row_id)?;
    if !content::list_worlds(&game_dir).iter().any(|w| w == world) {
        return Err("Такого мира нет в этой сборке".into());
    }
    let target = content::target_for_version(&vid);
    let client = http()?;
    let mod_id = project_num(project_id)?;
    let m = mod_info(&client, mod_id).await?;
    let file = best_file(&client, mod_id, &target, "datapack").await?;
    let file_name = content::safe_file_name(file["fileName"].as_str().unwrap_or_default())?.to_string();
    content::say(app, world, false);
    let mut staging = content::Staging::open(&game_dir)?;
    let path = staging.slot(&file_name)?;
    get_file(app, &client, &m, &file, &path, "content").await?;
    crate::launcher::jobs::seal()?;
    let project = project_key(mod_id);
    let version = version_key(mod_id, file["id"].as_u64().unwrap_or(0));
    content::lay(&game_dir, &target, world, staging, &path, content::Parcel { project: &project, version, file_name })?;
    content::say(app, world, true);
    Ok(vec![project])
}

pub async fn save_version_file(version_id: &str) -> Result<PathBuf, String> {
    let (mod_id, file_id) = version_nums(version_id)?;
    let client = http()?;
    let file = file_info(&client, mod_id, file_id).await?;
    let name = content::safe_file_name(file["fileName"].as_str().unwrap_or_default())?.to_string();
    let Some(url) = opt_url(&file["downloadUrl"]) else {
        let m = mod_info(&client, mod_id).await?;
        let _ = crate::launcher::shell_open::open_url(&manual_page(&m, file_id));
        return Err("Автор запретил скачивание из лаунчеров — открыл страницу файла на CurseForge, скачай его там".into());
    };
    let dir = dirs::download_dir().or_else(dirs::desktop_dir).or_else(dirs::home_dir).ok_or("Не нашёл папку «Загрузки»")?;
    let dest = content::free_path(&dir, &name);
    content::download_verified(&client, &[url], &file_sha1(&file), &dest).await?;
    Ok(dest)
}
