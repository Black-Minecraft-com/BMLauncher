use std::collections::HashMap;

use crate::launcher::content_scan::ContentFile;

use super::context::InstanceContext;
use super::modrinth::{RemoteVersion, timestamp};
use super::shops::Shops;

pub(super) const ABANDONED_AFTER_DAYS: i64 = 730;

pub(super) struct Candidate {
    pub(super) file: ContentFile,
    pub(super) current: RemoteVersion,
    pub(super) latest: Option<RemoteVersion>,
    pub(super) filter: Vec<String>,
}

pub(super) struct Planner<'a> {
    pub(super) ctx: &'a InstanceContext,
    pub(super) api: &'a Shops,
}

impl Planner<'_> {
    pub(super) async fn plan(&self, files: Vec<ContentFile>) -> Result<(Vec<Candidate>, Vec<ContentFile>), String> {
        let mut hashes: Vec<String> = files.iter().map(|f| f.sha1.clone()).collect();
        hashes.sort();
        hashes.dedup();
        if hashes.is_empty() {
            return Ok((Vec::new(), Vec::new()));
        }
        let current = self.api.modrinth().current_versions(&hashes).await?;
        let mut unknown = Vec::new();
        let mut candidates: Vec<Candidate> = Vec::new();
        for file in files {
            let Some(version) = current.get(&file.sha1) else {
                unknown.push(file);
                continue;
            };
            let filter = self.ctx.loader_filter(file.kind, &version.loaders);
            candidates.push(Candidate {
                current: version.clone(),
                file,
                latest: None,
                filter,
            });
        }
        let mut groups: HashMap<Vec<String>, Vec<String>> = HashMap::new();
        for c in candidates.iter().filter(|c| !c.filter.is_empty()) {
            let mut key = c.filter.clone();
            key.sort();
            groups.entry(key).or_default().push(c.file.sha1.clone());
        }
        let mut latest: HashMap<(Vec<String>, String), RemoteVersion> = HashMap::new();
        for (loaders, mut list) in groups {
            list.sort();
            list.dedup();
            let found = self.api.modrinth().latest_versions(&list, &loaders, &self.ctx.target.game_version).await?;
            for (hash, v) in found {
                latest.insert((loaders.clone(), hash), v);
            }
        }
        for c in candidates.iter_mut() {
            let mut key = c.filter.clone();
            key.sort();
            c.latest = latest
                .get(&(key, c.file.sha1.clone()))
                .filter(|v| v.newer_than(&c.current) && !v.hashes.contains(&c.file.sha1))
                .cloned();
            if c.latest.as_ref().is_some_and(|v| !self.ctx.channel.allows(&v.channel)) {
                c.latest = self.in_channel(c).await;
            }
            if c.current.is_look(&c.file.sha1) {
                c.latest = c.latest.take().and_then(RemoteVersion::only_look);
            }
        }
        let (more, unknown) = self.api.recognise(self.ctx, unknown).await;
        candidates.extend(more);
        Ok((candidates, unknown))
    }

    async fn in_channel(&self, c: &Candidate) -> Option<RemoteVersion> {
        let list = self
            .api
            .project_versions(&c.current.project_id, &c.filter, &self.ctx.target.game_version)
            .await
            .ok()?;
        list.into_iter()
            .filter(|v| self.ctx.channel.allows(&v.channel) && v.newer_than(&c.current) && !v.hashes.contains(&c.file.sha1))
            .max_by_key(|v| timestamp(&v.published))
    }
}
