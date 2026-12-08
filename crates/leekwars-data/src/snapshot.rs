//! Versioned snapshot directories on disk (feature `fs`).
//!
//! A snapshot directory holds the verbatim responses of one fetch, zstd-compressed, and a
//! manifest:
//!
//! ```text
//! <root>/<YYYY-MM-DD>_<master_version>/
//!   data-get-all.json.zst      data/get-all
//!   service-get-all.json.zst   service/get-all
//!   snapshot.toml              master_version, fetched_at, endpoint + sha256 of each file
//! ```
//!
//! The sha256 is computed on the decompressed JSON and checked on every read.

use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use thiserror::Error;

use crate::{DataError, GameData};

/// Manifest file name.
pub const MANIFEST: &str = "snapshot.toml";
/// File holding the `data/get-all` response.
pub const DATA_FILE: &str = "data-get-all.json.zst";
/// File holding the `service/get-all` response.
pub const SERVICE_FILE: &str = "service-get-all.json.zst";

const ZSTD_LEVEL: i32 = 19;
const ZSTD_WINDOW_LOG: u32 = 27;

/// Errors of snapshot directories.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum SnapshotError {
    /// File system error.
    #[error("{path}: {source}")]
    Io {
        /// Path involved.
        path: PathBuf,
        /// Cause.
        source: std::io::Error,
    },
    /// Invalid manifest.
    #[error("{path}: invalid manifest: {message}")]
    Manifest {
        /// Manifest path.
        path: PathBuf,
        /// Cause.
        message: String,
    },
    /// A file does not match the hash recorded in the manifest.
    #[error("{path}: sha256 mismatch (manifest {expected}, file {actual})")]
    Hash {
        /// File path.
        path: PathBuf,
        /// Recorded hash.
        expected: String,
        /// Actual hash.
        actual: String,
    },
    /// The file is not listed in the manifest.
    #[error("{0}: not listed in the snapshot manifest")]
    NotListed(PathBuf),
    /// The `data/get-all` response could not be parsed.
    #[error("invalid data/get-all response: {0}")]
    Data(#[from] DataError),
}

fn io(path: &Path) -> impl FnOnce(std::io::Error) -> SnapshotError + '_ {
    move |source| SnapshotError::Io {
        path: path.to_owned(),
        source,
    }
}

/// The `snapshot.toml` manifest.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Manifest {
    /// The API's `master_version` of `data/get-all`.
    pub master_version: String,
    /// When the responses were fetched (RFC 3339, UTC).
    pub fetched_at: String,
    /// Free-form origin note.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    /// Files of the snapshot.
    pub files: Vec<ManifestFile>,
}

/// One file of a snapshot.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ManifestFile {
    /// File name in the directory.
    pub name: String,
    /// API endpoint the response came from.
    pub endpoint: String,
    /// sha256 of the decompressed content, lowercase hex.
    pub sha256: String,
}

/// A response to store in a new snapshot.
#[derive(Clone, Copy, Debug)]
pub struct Response<'a> {
    /// File name (`*.json.zst`).
    pub name: &'a str,
    /// API endpoint.
    pub endpoint: &'a str,
    /// Verbatim response body.
    pub body: &'a [u8],
}

/// A snapshot directory.
#[derive(Clone, Debug)]
pub struct SnapshotDir {
    path: PathBuf,
    manifest: Manifest,
}

impl SnapshotDir {
    /// Opens a snapshot directory (reads its manifest).
    pub fn open(path: impl Into<PathBuf>) -> Result<Self, SnapshotError> {
        let path = path.into();
        let manifest_path = path.join(MANIFEST);
        let text = fs::read_to_string(&manifest_path).map_err(io(&manifest_path))?;
        let manifest = toml::from_str(&text).map_err(|e| SnapshotError::Manifest {
            path: manifest_path.clone(),
            message: e.to_string(),
        })?;
        Ok(SnapshotDir { path, manifest })
    }

    /// Every snapshot directory directly under `root`, oldest first.
    pub fn list(root: &Path) -> Result<Vec<Self>, SnapshotError> {
        let mut snapshots = Vec::new();
        for entry in fs::read_dir(root).map_err(io(root))? {
            let entry = entry.map_err(io(root))?;
            if entry.path().join(MANIFEST).is_file() {
                snapshots.push(SnapshotDir::open(entry.path())?);
            }
        }
        snapshots.sort_by(|a, b| a.manifest.fetched_at.cmp(&b.manifest.fetched_at));
        Ok(snapshots)
    }

    /// The most recently fetched snapshot under `root`.
    pub fn latest(root: &Path) -> Result<Option<Self>, SnapshotError> {
        Ok(Self::list(root)?.pop())
    }

    /// Writes a new snapshot directory under `root`, named `<date>_<master_version>`.
    ///
    /// Fails if that directory already exists (same day, same master version): nothing new to
    /// store.
    pub fn create(
        root: &Path,
        master_version: &str,
        fetched_at: Timestamp,
        source: Option<&str>,
        responses: &[Response<'_>],
    ) -> Result<Self, SnapshotError> {
        let name = format!("{}_{master_version}", fetched_at.strftime("%Y-%m-%d"));
        let path = root.join(name);
        fs::create_dir_all(root).map_err(io(root))?;
        fs::create_dir(&path).map_err(io(&path))?;
        let mut files = Vec::with_capacity(responses.len());
        for response in responses {
            let file = path.join(response.name);
            write_zstd(&file, response.body)?;
            files.push(ManifestFile {
                name: response.name.to_owned(),
                endpoint: response.endpoint.to_owned(),
                sha256: sha256_hex(response.body),
            });
        }
        let manifest = Manifest {
            master_version: master_version.to_owned(),
            fetched_at: fetched_at.strftime("%Y-%m-%dT%H:%M:%SZ").to_string(),
            source: source.map(str::to_owned),
            files,
        };
        let manifest_path = path.join(MANIFEST);
        let text = toml::to_string(&manifest).map_err(|e| SnapshotError::Manifest {
            path: manifest_path.clone(),
            message: e.to_string(),
        })?;
        fs::write(&manifest_path, text).map_err(io(&manifest_path))?;
        Ok(SnapshotDir { path, manifest })
    }

    /// Directory path.
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// The manifest.
    pub fn manifest(&self) -> &Manifest {
        &self.manifest
    }

    /// Reads, decompresses and hash-checks a file of the snapshot.
    pub fn read(&self, name: &str) -> Result<Vec<u8>, SnapshotError> {
        let path = self.path.join(name);
        let entry = self
            .manifest
            .files
            .iter()
            .find(|f| f.name == name)
            .ok_or_else(|| SnapshotError::NotListed(path.clone()))?;
        let bytes = read_zstd(&path)?;
        let actual = sha256_hex(&bytes);
        if actual != entry.sha256 {
            return Err(SnapshotError::Hash {
                path,
                expected: entry.sha256.clone(),
                actual,
            });
        }
        Ok(bytes)
    }

    /// Parses the snapshot's `data/get-all` response.
    pub fn game_data(&self) -> Result<GameData, SnapshotError> {
        Ok(GameData::from_json(&self.read(DATA_FILE)?)?)
    }
}

fn write_zstd(path: &Path, bytes: &[u8]) -> Result<(), SnapshotError> {
    let file = fs::File::create(path).map_err(io(path))?;
    let mut encoder = zstd::Encoder::new(file, ZSTD_LEVEL).map_err(io(path))?;
    encoder.long_distance_matching(true).map_err(io(path))?;
    encoder.window_log(ZSTD_WINDOW_LOG).map_err(io(path))?;
    encoder.write_all(bytes).map_err(io(path))?;
    encoder.finish().map_err(io(path))?;
    Ok(())
}

/// Decompresses a zstd file written with a long window (`--long=27`).
pub fn read_zstd(path: &Path) -> Result<Vec<u8>, SnapshotError> {
    let file = fs::File::open(path).map_err(io(path))?;
    let mut decoder = zstd::Decoder::new(file).map_err(io(path))?;
    decoder.window_log_max(ZSTD_WINDOW_LOG).map_err(io(path))?;
    let mut bytes = Vec::new();
    decoder.read_to_end(&mut bytes).map_err(io(path))?;
    Ok(bytes)
}

fn sha256_hex(bytes: &[u8]) -> String {
    use std::fmt::Write as _;
    Sha256::digest(bytes)
        .iter()
        .fold(String::with_capacity(64), |mut hex, byte| {
            let _ = write!(hex, "{byte:02x}");
            hex
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn create_then_read() {
        let root = std::env::temp_dir().join(format!(
            "leekwars-data-snapshot-test-{}",
            std::process::id()
        ));
        let body = br#"{"hello":"world"}"#;
        let at: Timestamp = "2026-12-08T10:00:00Z".parse().unwrap();
        let snap = SnapshotDir::create(
            &root,
            "abc",
            at,
            Some("test"),
            &[Response {
                name: "x.json.zst",
                endpoint: "x/get",
                body,
            }],
        )
        .unwrap();
        assert_eq!(snap.path().file_name().unwrap(), "2026-12-08_abc");
        let reopened = SnapshotDir::open(snap.path()).unwrap();
        assert_eq!(reopened.manifest(), snap.manifest());
        assert_eq!(reopened.read("x.json.zst").unwrap(), body);
        assert!(matches!(
            reopened.read("missing.json.zst"),
            Err(SnapshotError::NotListed(_))
        ));
        assert!(SnapshotDir::create(&root, "abc", at, None, &[]).is_err());
        assert_eq!(
            SnapshotDir::latest(&root)
                .unwrap()
                .unwrap()
                .manifest()
                .master_version,
            "abc"
        );
        // Leave the temp dir: the test only writes under a per-process name in the temp dir.
    }
}
