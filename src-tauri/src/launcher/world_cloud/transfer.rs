use std::future::Future;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use futures_util::stream::Stream;
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};

use super::remote::Fault;
use crate::launcher::file_copy::CancelToken;

const CHUNK: usize = 128 * 1024;
const STALL_SECS: u64 = 120;

pub type OnStep = Arc<dyn Fn(u64) + Send + Sync>;

#[derive(Debug, Clone)]
pub struct LocalFile {
    pub path: PathBuf,
    pub size: u64,
    pub sha256: String,
    pub md5: String,
    pub dropbox: String,
}

#[derive(Clone)]
pub struct Meter {
    cancel: CancelToken,
    step: OnStep,
    limit: u64,
    started: Instant,
    moved: Arc<AtomicU64>,
    touched: Arc<AtomicU64>,
}

impl Meter {
    pub fn new(cancel: CancelToken, limit_kb: u32, step: OnStep) -> Self {
        Self {
            cancel,
            step,
            limit: u64::from(limit_kb) * 1024,
            started: Instant::now(),
            moved: Arc::default(),
            touched: Arc::default(),
        }
    }

    fn touch(&self) {
        self.touched.store(self.started.elapsed().as_secs(), Ordering::SeqCst);
    }

    pub async fn tick(&self, n: usize) -> Result<(), String> {
        self.cancel.check()?;
        let total = self.moved.fetch_add(n as u64, Ordering::SeqCst) + n as u64;
        self.touch();
        (self.step)(total);
        self.cancel.check()?;
        if self.limit > 0 {
            let want = Duration::from_secs_f64(total as f64 / self.limit as f64);
            while let Some(left) = want.checked_sub(self.started.elapsed()).filter(|d| !d.is_zero()) {
                self.cancel.check()?;
                tokio::time::sleep(left.min(Duration::from_millis(500))).await;
                self.touch();
            }
        }
        Ok(())
    }

    pub async fn watch<T>(&self, work: impl Future<Output = Result<T, Fault>>) -> Result<T, Fault> {
        tokio::pin!(work);
        self.touch();
        loop {
            tokio::select! {
                out = &mut work => {
                    if out.is_err() {
                        self.cancel.check()?;
                    }
                    return out;
                }
                _ = tokio::time::sleep(Duration::from_millis(500)) => {
                    self.cancel.check()?;
                    if self.started.elapsed().as_secs().saturating_sub(self.touched.load(Ordering::SeqCst)) > STALL_SECS {
                        return Err("Хранилище перестало отвечать во время передачи".into());
                    }
                }
            }
        }
    }

    pub async fn pump<R: AsyncRead + Unpin, W: AsyncWrite + Unpin>(&self, from: &mut R, to: &mut W) -> Result<(), Fault> {
        let mut buf = vec![0u8; CHUNK];
        loop {
            let n = from.read(&mut buf).await.map_err(|e| Fault::net(&e))?;
            if n == 0 {
                to.flush().await.map_err(|e| Fault::net(&e))?;
                return Ok(());
            }
            to.write_all(&buf[..n]).await.map_err(|e| Fault::net(&e))?;
            self.tick(n).await?;
        }
    }

    pub async fn stream(&self, path: &Path) -> Result<impl Stream<Item = Result<Vec<u8>, std::io::Error>> + Send + 'static, Fault> {
        let file = tokio::fs::File::open(path).await.map_err(|e| e.to_string())?;
        Ok(futures_util::stream::try_unfold((file, self.clone()), |(mut file, meter)| async move {
            let mut buf = vec![0u8; CHUNK];
            let n = file.read(&mut buf).await?;
            if n == 0 {
                return Ok(None);
            }
            buf.truncate(n);
            meter.tick(n).await.map_err(std::io::Error::other)?;
            Ok(Some((buf, (file, meter))))
        }))
    }

    pub async fn save(&self, mut resp: reqwest::Response, dest: &Path) -> Result<(), Fault> {
        let mut out = tokio::fs::File::create(dest).await.map_err(|e| e.to_string())?;
        while let Some(chunk) = resp.chunk().await.map_err(Fault::http)? {
            out.write_all(&chunk).await.map_err(|e| e.to_string())?;
            self.tick(chunk.len()).await?;
        }
        out.flush().await.map_err(|e| e.to_string())?;
        Ok(())
    }
}
