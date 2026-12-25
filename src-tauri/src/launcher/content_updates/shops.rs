use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use tauri::AppHandle;

use crate::launcher::content;
use crate::launcher::content_scan::{ContentFile, ContentKind};
use crate::launcher::curseforge::watch::{ByHand, CfFile, CfWatch, fetch_by_hand, fingerprint};
use crate::launcher::curseforge::is_cf;
use crate::launcher::launcher_log;

use super::context::InstanceContext;
use super::file_swap::DownloadCache;
use super::modrinth::{Modrinth, ProjectInfo, RemoteFile, RemoteVersion, health_since};
use super::planner::Candidate;

pub(super) struct Shops {
    modrinth: Modrinth,
    curseforge: Option<CfWatch>,
}

impl From<CfFile> for RemoteVersion {
    fn from(f: CfFile) -> Self {
        let file = (f.url.is_some() || f.page.is_some()).then(|| RemoteFile {
            url: f.url.unwrap_or_default(),
            sha1: f.sha1.clone(),
            file_name: f.file_name,
            size: f.size,
            page: f.page,
        });
        Self {
            id: f.id,
            project_id: f.project_id,
            number: f.name.clone(),
            name: f.name,
            published: f.published,
            channel: f.channel.to_string(),
            loaders: f.loaders,
            game_versions: f.game_versions,
            hashes: vec![f.sha1],
            file,
            look: None,
            changelog: String::new(),
        }
    }
}

fn prints_of(game_dir: PathBuf, files: Vec<(String, String)>) -> Vec<(u32, String)> {
    files.into_iter().filter_map(|(rel, sha1)| Some((fingerprint(&std::fs::read(game_dir.join(rel)).ok()?), sha1))).collect()
}

fn hand_path(dir: &Path, file: &RemoteFile) -> PathBuf {
    let name = if file.sha1.is_empty() { &file.file_name } else { &file.sha1 };
    dir.join(name)
}

impl Shops {
    pub(super) fn new() -> Result<Self, String> {
        Ok(Self { modrinth: Modrinth::new()?, curseforge: CfWatch::new().ok() })
    }

    pub(super) fn modrinth(&self) -> &Modrinth {
        &self.modrinth
    }

    fn cf(&self) -> Result<&CfWatch, String> {
        self.curseforge.as_ref().ok_or_else(|| "Не найдено на CurseForge".to_string())
    }

    pub(super) async fn recognise(&self, ctx: &InstanceContext, files: Vec<ContentFile>) -> (Vec<Candidate>, Vec<ContentFile>) {
        let Some(cf) = self.curseforge.as_ref().filter(|_| !files.is_empty()) else {
            return (Vec::new(), files);
        };
        match self.find(cf, ctx, &files).await {
            Ok(found) => {
                let seen: HashSet<String> = found.iter().map(|c| c.file.rel.clone()).collect();
                (found, files.into_iter().filter(|f| !seen.contains(&f.rel)).collect())
            }
            Err(e) => {
                launcher_log::append_line(&format!("Обновления: CurseForge не ответил, файлов без проверки {}: {e}", files.len()));
                (Vec::new(), files)
            }
        }
    }

    async fn find(&self, cf: &CfWatch, ctx: &InstanceContext, files: &[ContentFile]) -> Result<Vec<Candidate>, String> {
        let wanted = files.iter().map(|f| (f.rel.clone(), f.sha1.clone())).collect();
        let dir = ctx.game_dir.clone();
        let prints = tokio::task::spawn_blocking(move || prints_of(dir, wanted)).await.map_err(|e| e.to_string())?;
        let known = cf.known(&prints).await?;
        if known.is_empty() {
            return Ok(Vec::new());
        }
        let mut ids: Vec<String> = known.values().map(|f| f.project_id.clone()).collect();
        ids.sort();
        ids.dedup();
        let mods = cf.mods(&ids).await?;
        let mut found: Vec<(Candidate, Option<u64>)> = Vec::new();
        for file in files {
            let Some(current) = known.get(&file.sha1.to_lowercase()).cloned().map(RemoteVersion::from) else {
                continue;
            };
            let is_mod = file.kind == ContentKind::Mod;
            let filter = if is_mod { ctx.loader_filter(file.kind, &current.loaders) } else { Vec::new() };
            let next = mods.get(&current.project_id).filter(|_| !is_mod || !filter.is_empty()).and_then(|m| {
                m.newest(&ctx.target.game_version, &filter, !is_mod || current.loaders.is_empty(), |c| ctx.channel.allows(c))
            });
            found.push((Candidate { file: file.clone(), current, latest: None, filter }, next));
        }
        let mut next: Vec<u64> = found.iter().filter_map(|(_, id)| *id).collect();
        next.sort_unstable();
        next.dedup();
        let fresh: Vec<RemoteVersion> = cf.files(&next, &mods).await?.into_iter().map(RemoteVersion::from).collect();
        Ok(found
            .into_iter()
            .map(|(mut c, id)| {
                c.latest = id.and_then(|id| {
                    let key = format!("{}:{id}", c.current.project_id);
                    fresh.iter().find(|v| v.id == key).filter(|v| v.newer_than(&c.current) && !v.hashes.contains(&c.file.sha1)).cloned()
                });
                c
            })
            .collect())
    }

    pub(super) async fn projects(&self, ids: &[String]) -> HashMap<String, ProjectInfo> {
        let (cf_ids, ids): (Vec<String>, Vec<String>) = ids.iter().cloned().partition(|id| is_cf(id));
        let mut out = self.modrinth.projects(&ids).await;
        let Some(cf) = self.curseforge.as_ref().filter(|_| !cf_ids.is_empty()) else {
            return out;
        };
        for (id, m) in cf.mods(&cf_ids).await.unwrap_or_default() {
            out.insert(
                id,
                ProjectInfo { title: m.title, slug: m.slug, icon_url: m.icon_url, project_type: m.project_type.to_string(), health: health_since(&m.updated) },
            );
        }
        out
    }

    pub(super) async fn project_versions(&self, project_id: &str, loaders: &[String], game_version: &str) -> Result<Vec<RemoteVersion>, String> {
        if !is_cf(project_id) {
            return self.modrinth.project_versions(project_id, loaders, game_version).await;
        }
        let fits = |v: &RemoteVersion| {
            v.game_versions.iter().any(|g| g == game_version) && (loaders.is_empty() || v.loaders.is_empty() || v.loaders.iter().any(|l| loaders.contains(l)))
        };
        Ok(self.all_versions(project_id).await?.into_iter().filter(fits).collect())
    }

    pub(super) async fn all_versions(&self, project_id: &str) -> Result<Vec<RemoteVersion>, String> {
        if !is_cf(project_id) {
            return self.modrinth.all_versions(project_id).await;
        }
        Ok(self.cf()?.all(project_id).await?.into_iter().map(RemoteVersion::from).collect())
    }

    pub(super) async fn changelogs(&self, ids: &[String]) -> HashMap<String, String> {
        let (cf_ids, ids): (Vec<String>, Vec<String>) = ids.iter().cloned().partition(|id| is_cf(id));
        let mut out = if ids.is_empty() { HashMap::new() } else { content::changelogs(&self.modrinth.client, &ids).await.unwrap_or_default() };
        if let Some(cf) = self.curseforge.as_ref().filter(|_| !cf_ids.is_empty()) {
            out.extend(cf.changelogs(&cf_ids).await);
        }
        out
    }

    pub(super) async fn fetch_by_hand(&self, app: &AppHandle, dir: &Path, files: &[(String, &RemoteFile)]) -> Result<(), String> {
        let list = files
            .iter()
            .filter_map(|(name, f)| {
                Some(ByHand {
                    name: name.clone(),
                    page: f.page.clone()?,
                    file_name: f.file_name.clone(),
                    sha1: f.sha1.clone(),
                    size: f.size,
                    dest: hand_path(dir, f),
                })
            })
            .collect();
        fetch_by_hand(app, list).await
    }

    pub(super) fn taken_by_hand(&self, dir: &Path, file: &RemoteFile) -> Option<Arc<Vec<u8>>> {
        let path = hand_path(dir, file);
        let bytes = std::fs::read(&path).ok()?;
        let _ = std::fs::remove_file(&path);
        Some(Arc::new(bytes))
    }

    pub(super) async fn download(&self, version: &RemoteVersion, file: &RemoteFile) -> Result<Arc<Vec<u8>>, String> {
        if let Some(hit) = DownloadCache::get(&file.sha1) {
            return Ok(hit);
        }
        let client = if is_cf(&version.id) { &self.cf()?.client } else { &self.modrinth.client };
        let bytes = Arc::new(content::fetch_verified(client, std::slice::from_ref(&file.url), &file.sha1).await?);
        DownloadCache::put(&file.sha1, bytes.clone());
        Ok(bytes)
    }
}
