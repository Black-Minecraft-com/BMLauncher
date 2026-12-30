use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use serde_json::Value;
use tauri::AppHandle;
use tokio::sync::Semaphore;
use tokio::task::JoinSet;

use crate::launcher::console_bus;
use crate::launcher::haul;
use crate::launcher::install_control;
use crate::launcher::jobs;
use crate::launcher::whole_file;

const ASSET_FETCH_CONCURRENCY: usize = crate::launcher::haul::gate::DOWNLOADS_MOST as usize;

const EMIT_EVERY: std::time::Duration = std::time::Duration::from_millis(100);

struct AssetsProgress {
    files: u32,
    files_total: u32,
    bytes: u64,
    bytes_total: u64,
    last: Option<std::time::Instant>,
}

impl AssetsProgress {
    fn add(&mut self, app: &AppHandle, size: u64) {
        self.files += 1;
        self.bytes += size;
        if self.last.is_some_and(|t| t.elapsed() < EMIT_EVERY) {
            return;
        }
        self.emit(app);
    }

    fn emit(&mut self, app: &AppHandle) {
        self.last = Some(std::time::Instant::now());
        let kb = |b: u64| (b / 1024).min(u32::MAX as u64) as u32;
        let mb = |b: u64| format!("{:.0}", b as f64 / 1_048_576.0);
        console_bus::emit_progress(
            app,
            "assets",
            kb(self.bytes),
            kb(self.bytes_total).max(1),
            console_bus::tr(
                "progress.assetsBytes",
                serde_json::json!({
                    "done": self.files,
                    "total": self.files_total,
                    "got": mb(self.bytes),
                    "all": mb(self.bytes_total),
                }),
            ),
        );
    }
}

fn object_path(assets_dir: &Path, hash: &str) -> PathBuf {
    assets_dir.join("objects").join(&hash[..2.min(hash.len())]).join(hash)
}

fn lacking(assets_dir: &Path, index_id: &str) -> bool {
    let index = assets_dir.join("indexes").join(format!("{index_id}.json"));
    let root = std::fs::read(index).ok().and_then(|raw| serde_json::from_slice::<Value>(&raw).ok());
    let Some(objects) = root.as_ref().and_then(|r| r["objects"].as_object()) else { return true };
    objects.values().any(|o| {
        let hash = o["hash"].as_str().unwrap_or_default();
        !std::fs::metadata(object_path(assets_dir, hash)).is_ok_and(|m| m.len() == o["size"].as_u64().unwrap_or(0))
    })
}

pub async fn ensure_assets(
    app: &AppHandle,
    client: &reqwest::Client,
    assets_dir: &Path,
    index_id: &str,
    index_url: &str,
    index_sha1: &str,
) -> Result<(), String> {
    if install_control::cancel_requested() {
        return Err("Отменено".into());
    }

    let _shared = match lacking(assets_dir, index_id) {
        true => Some(jobs::hold(format!("assets:{}", assets_dir.display())).await?),
        false => None,
    };

    let indexes = assets_dir.join("indexes");
    tokio::fs::create_dir_all(&indexes)
        .await
        .map_err(|e| e.to_string())?;
    let idx_file = indexes.join(format!("{}.json", index_id));

    if !idx_file.exists() {
        console_bus::push(app, format!("GET {}", index_url));
        console_bus::push(app, format!("Ассеты: скачиваю индекс {}", index_id));
        let bytes = haul::bytes(client, &[index_url.to_string()], &haul::Sum::sha1(index_sha1)).await?;
        whole_file::save(&idx_file, &bytes).await?;
        console_bus::push(
            app,
            format!("Ассеты: индекс {} записан ({} байт)", index_id, bytes.len()),
        );
    }

    if install_control::cancel_requested() {
        return Err("Отменено".into());
    }

    let raw = tokio::fs::read_to_string(&idx_file)
        .await
        .map_err(|e| e.to_string())?;
    let root: Value = serde_json::from_str(&raw).map_err(|e| e.to_string())?;
    let objects = root
        .get("objects")
        .and_then(|o| o.as_object())
        .ok_or_else(|| "asset index: нет objects".to_string())?;

    struct Job {
        path_key: String,
        hash: String,
        size: u64,
        url: String,
        target: PathBuf,
    }

    let mut jobs: Vec<Job> = Vec::new();
    for (path_key, meta) in objects {
        if install_control::cancel_requested() {
            return Err("Отменено".into());
        }
        let obj = match meta.as_object() {
            Some(o) => o,
            None => continue,
        };
        let hash = match obj.get("hash").and_then(|h| h.as_str()) {
            Some(h) => h,
            None => continue,
        };
        let size = obj.get("size").and_then(|s| s.as_u64()).unwrap_or(0);
        let target = object_path(assets_dir, hash);
        let url = format!(
            "https://resources.download.minecraft.net/{}/{}",
            &hash[..2.min(hash.len())],
            hash
        );
        jobs.push(Job {
            path_key: path_key.clone(),
            hash: hash.to_string(),
            size,
            url,
            target,
        });
    }

    let total = jobs.len() as u32;
    let mut done_existing = 0u32;
    let mut pending: Vec<Job> = Vec::new();
    let mut taken: HashSet<PathBuf> = HashSet::new();
    let mut progress = AssetsProgress {
        files: 0,
        files_total: total,
        bytes: 0,
        bytes_total: jobs.iter().map(|j| j.size).sum(),
        last: None,
    };

    for j in jobs {
        if install_control::cancel_requested() {
            return Err("Отменено".into());
        }
        let ok = j.target.exists()
            && tokio::fs::metadata(&j.target)
                .await
                .map(|m| m.len() == j.size)
                .unwrap_or(false);
        if ok {
            done_existing += 1;
            progress.files += 1;
            progress.bytes += j.size;
            console_bus::push(
                app,
                format!(
                    "Ассет уже есть: {} ({})",
                    j.path_key,
                    j.hash.chars().take(12).collect::<String>()
                ),
            );
        } else if taken.insert(j.target.clone()) {
            pending.push(j);
        } else {
            done_existing += 1;
            progress.files += 1;
            progress.bytes += j.size;
        }
    }

    progress.emit(app);

    console_bus::push(
        app,
        format!(
            "Ассеты: к загрузке {} файлов ({} уже на диске), потоков {}",
            pending.len(),
            done_existing,
            ASSET_FETCH_CONCURRENCY
        ),
    );

    let sem = Arc::new(Semaphore::new(ASSET_FETCH_CONCURRENCY));
    let mut set = JoinSet::new();
    let app_h = app.clone();
    let client = client.clone();

    for j in pending {
        if install_control::cancel_requested() {
            set.abort_all();
            return Err("Отменено".into());
        }
        let sem = Arc::clone(&sem);
        let app_t = app_h.clone();
        let cli = client.clone();
        set.spawn(jobs::carry(async move {
            let _permit = sem
                .acquire()
                .await
                .map_err(|_| "семафор закрыт".to_string())?;
            if install_control::cancel_requested() {
                return Err("Отменено".into());
            }
            console_bus::push(&app_t, format!("GET {}", j.url));
            console_bus::push(
                &app_t,
                format!("Ассет: начало {} ({})", j.path_key, j.hash),
            );
            let size = j.size;
            match haul::bytes(&cli, std::slice::from_ref(&j.url), &haul::Sum::sha1(&j.hash)).await {
                Ok(bytes) => {
                    whole_file::save(&j.target, &bytes).await?;
                    console_bus::push(
                        &app_t,
                        format!(
                            "Ассет: готово {} ({} байт)",
                            j.path_key,
                            bytes.len()
                        ),
                    );
                    Ok(size)
                }
                Err(e) => {
                    console_bus::push(
                        &app_t,
                        format!("Ассет пропущен {} — {}", j.path_key, e),
                    );
                    Ok(size)
                }
            }
        }));
    }

    let mut finished = done_existing;
    while let Some(joined) = set.join_next().await {
        if install_control::cancel_requested() {
            set.abort_all();
            return Err("Отменено".into());
        }
        match joined {
            Ok(Ok(size)) => {
                finished += 1;
                progress.add(app, size);
            }
            Ok(Err(e)) => {
                set.abort_all();
                return Err(e);
            }
            Err(e) => {
                set.abort_all();
                return Err(format!("задача ассета: {}", e));
            }
        }
    }

    console_bus::push(app, format!("Ассеты: готово ({}/{})", finished, total));
    progress.files = total;
    progress.bytes = progress.bytes_total;
    progress.emit(app);
    Ok(())
}
