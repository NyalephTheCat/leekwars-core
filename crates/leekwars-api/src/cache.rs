use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use sha2::{Digest, Sha256};

use crate::error::ApiError;

/// How a GET request uses the response cache.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CachePolicy {
    /// Always fetch; do not read or write the cache.
    Bypass,
    /// Always fetch; store the response.
    Refresh,
    /// Use a cached response whatever its age; fetch and store otherwise.
    Prefer,
    /// Use a cached response younger than this; fetch and store otherwise.
    MaxAge(Duration),
}

/// On-disk cache: one file per request URL (sha256 of the URL), holding the raw body. The
/// file's modification time is the fetch time.
#[derive(Clone, Debug)]
pub(crate) struct Cache {
    dir: PathBuf,
}

impl Cache {
    pub(crate) fn new(dir: PathBuf) -> Self {
        Cache { dir }
    }

    fn file(&self, url: &str) -> PathBuf {
        let digest = Sha256::digest(url.as_bytes());
        let name: String = digest[..16].iter().map(|b| format!("{b:02x}")).collect();
        self.dir.join(format!("{name}.json"))
    }

    pub(crate) async fn read(
        &self,
        url: &str,
        policy: CachePolicy,
    ) -> Result<Option<Vec<u8>>, ApiError> {
        let max_age = match policy {
            CachePolicy::Bypass | CachePolicy::Refresh => return Ok(None),
            CachePolicy::Prefer => None,
            CachePolicy::MaxAge(age) => Some(age),
        };
        let path = self.file(url);
        let meta = match tokio::fs::metadata(&path).await {
            Ok(meta) => meta,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(source) => return Err(ApiError::Cache { path, source }),
        };
        if let Some(max_age) = max_age {
            let age = meta
                .modified()
                .ok()
                .and_then(|m| SystemTime::now().duration_since(m).ok())
                .unwrap_or(Duration::MAX);
            if age > max_age {
                return Ok(None);
            }
        }
        tokio::fs::read(&path)
            .await
            .map(Some)
            .map_err(|source| ApiError::Cache { path, source })
    }

    pub(crate) async fn write(
        &self,
        url: &str,
        policy: CachePolicy,
        body: &[u8],
    ) -> Result<(), ApiError> {
        if policy == CachePolicy::Bypass {
            return Ok(());
        }
        let path = self.file(url);
        let err = |path: &Path| {
            let path = path.to_owned();
            move |source| ApiError::Cache { path, source }
        };
        tokio::fs::create_dir_all(&self.dir)
            .await
            .map_err(err(&self.dir))?;
        let tmp = path.with_extension("tmp");
        tokio::fs::write(&tmp, body).await.map_err(err(&tmp))?;
        tokio::fs::rename(&tmp, &path).await.map_err(err(&path))
    }
}
