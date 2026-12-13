//! Fight corpora on disk (feature `corpus`).
//!
//! A corpus is a directory of monthly files, their segments, and named id sets:
//!
//! ```text
//! <dir>/YYYY-MM.jsonl.zst          verbatim fight/get responses, one per line, sorted by id;
//!                                  the month is the UTC month of the record's `date`
//! <dir>/YYYY-MM.sNNNNNN.jsonl.zst  a segment: records appended to that month later (sorted)
//! <dir>/sets/<name>.ids            fight ids, one per line, sorted (provenance; may overlap)
//! ```
//!
//! A fight id appears in exactly one file. [`Corpus::add`] rewrites a month (folding its
//! segments in); [`Corpus::append`] only writes a new segment, so large corpora grow without
//! rewriting what they hold. Files are zstd with a long window (`zstd -d --long=27` to
//! decompress by hand).

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::{BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};

use serde_json::Value;
use thiserror::Error;

use crate::FightRecord;

const ZSTD_LEVEL: i32 = 19;
const ZSTD_WINDOW_LOG: u32 = 27;
const SUFFIX: &str = ".jsonl.zst";

/// Errors of corpus files.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum CorpusError {
    /// File system error.
    #[error("{path}: {source}")]
    Io {
        /// Path involved.
        path: PathBuf,
        /// Cause.
        source: std::io::Error,
    },
    /// A line is not valid JSON or not a fight record.
    #[error("{path}:{line}: {source}")]
    Json {
        /// File.
        path: PathBuf,
        /// Line number (from 1).
        line: usize,
        /// Cause.
        source: serde_json::Error,
    },
    /// A record has no usable `id` or `date`.
    #[error("record without a valid `{0}` field")]
    MissingField(&'static str),
}

fn io(path: &Path) -> impl FnOnce(std::io::Error) -> CorpusError + '_ {
    move |source| CorpusError::Io {
        path: path.to_owned(),
        source,
    }
}

/// A corpus directory.
#[derive(Clone, Debug)]
pub struct Corpus {
    dir: PathBuf,
}

/// Outcome of [`Corpus::add`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AddStats {
    /// Records with a new id.
    pub added: usize,
    /// Records replacing one with the same id.
    pub replaced: usize,
}

impl Corpus {
    /// A corpus rooted at `dir` (created on first write).
    pub fn new(dir: impl Into<PathBuf>) -> Self {
        Corpus { dir: dir.into() }
    }

    /// Root directory.
    pub fn dir(&self) -> &Path {
        &self.dir
    }

    /// Monthly files and segments, oldest month first (a month's file before its segments).
    pub fn files(&self) -> Result<Vec<PathBuf>, CorpusError> {
        let mut files = Vec::new();
        let entries = match fs::read_dir(&self.dir) {
            Ok(entries) => entries,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(files),
            Err(e) => return Err(io(&self.dir)(e)),
        };
        for entry in entries {
            let path = entry.map_err(io(&self.dir))?.path();
            if path
                .file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.ends_with(SUFFIX))
            {
                files.push(path);
            }
        }
        files.sort();
        Ok(files)
    }

    /// Every record as raw JSON, file by file, in id order within a file. Streams: one
    /// record is in memory at a time.
    pub fn raw_records(
        &self,
    ) -> Result<impl Iterator<Item = Result<Value, CorpusError>>, CorpusError> {
        let files = self.files()?;
        Ok(files.into_iter().flat_map(|file| {
            let lines: Box<dyn Iterator<Item = Result<Value, CorpusError>>> =
                match stream_lines(&file) {
                    Ok(lines) => Box::new(lines),
                    Err(e) => Box::new(std::iter::once(Err(e))),
                };
            lines
        }))
    }

    /// Every record, typed.
    pub fn records(
        &self,
    ) -> Result<impl Iterator<Item = Result<FightRecord, CorpusError>>, CorpusError> {
        Ok(self.raw_records()?.map(|raw| {
            let raw = raw?;
            serde_json::from_value(raw).map_err(|source| CorpusError::Json {
                path: PathBuf::new(),
                line: 0,
                source,
            })
        }))
    }

    /// Ids of a named set (empty if the set does not exist).
    pub fn set(&self, name: &str) -> Result<BTreeSet<u64>, CorpusError> {
        let path = self.set_path(name);
        let text = match fs::read_to_string(&path) {
            Ok(text) => text,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(BTreeSet::new()),
            Err(e) => return Err(io(&path)(e)),
        };
        Ok(text.lines().filter_map(|l| l.trim().parse().ok()).collect())
    }

    /// Adds ids to a named set.
    pub fn add_to_set(
        &self,
        name: &str,
        ids: impl IntoIterator<Item = u64>,
    ) -> Result<(), CorpusError> {
        let mut set = self.set(name)?;
        set.extend(ids);
        let path = self.set_path(name);
        let text: String = set.iter().map(|id| format!("{id}\n")).collect();
        write_atomic(&path, text.as_bytes())
    }

    fn set_path(&self, name: &str) -> PathBuf {
        self.dir.join("sets").join(format!("{name}.ids"))
    }

    /// Adds raw `fight/get` responses; a record with an id already present replaces it.
    /// Monthly files are rewritten atomically, folding in their segments (the whole month is
    /// held in memory: for large corpora, use [`Corpus::append`]).
    pub fn add(&self, records: impl IntoIterator<Item = Value>) -> Result<AddStats, CorpusError> {
        let mut stats = AddStats::default();
        for (month, records) in by_month(records)? {
            let s = self.rewrite_month(&month, records)?;
            stats.added += s.added;
            stats.replaced += s.replaced;
        }
        Ok(stats)
    }

    /// Rewrites a month's file with its segments and `records` folded in, then removes the
    /// segments.
    fn rewrite_month(
        &self,
        month: &str,
        records: Vec<(u64, Value)>,
    ) -> Result<AddStats, CorpusError> {
        let mut stats = AddStats::default();
        let path = self.dir.join(format!("{month}{SUFFIX}"));
        let segments = self.segments(month)?;
        let mut merged: BTreeMap<u64, Value> = BTreeMap::new();
        for file in std::iter::once(&path).chain(&segments) {
            if !file.exists() {
                continue;
            }
            for raw in stream_lines(file)? {
                let raw = raw?;
                let id = raw
                    .get("id")
                    .and_then(Value::as_u64)
                    .ok_or(CorpusError::MissingField("id"))?;
                merged.insert(id, raw);
            }
        }
        for (id, record) in records {
            if merged.insert(id, record).is_some() {
                stats.replaced += 1;
            } else {
                stats.added += 1;
            }
        }
        let mut body = Vec::new();
        for record in merged.values() {
            serde_json::to_writer(&mut body, record).map_err(|source| CorpusError::Json {
                path: path.clone(),
                line: 0,
                source,
            })?;
            body.push(b'\n');
        }
        write_atomic(&path, &compress(&body).map_err(io(&path))?)?;
        // The month file now holds the segments' records: a crash before this point leaves
        // duplicates (readers see a record twice), never a loss.
        for segment in segments {
            fs::remove_file(&segment).map_err(io(&segment))?;
        }
        Ok(stats)
    }

    /// Appends raw `fight/get` responses whose ids are **not** in the corpus yet (check with
    /// the sets: an id already present would be held twice), as one new segment per month.
    /// Writes only the new records, atomically; returns how many were written.
    pub fn append(&self, records: impl IntoIterator<Item = Value>) -> Result<usize, CorpusError> {
        let mut written = 0;
        for (month, mut records) in by_month(records)? {
            records.sort_by_key(|(id, _)| *id);
            let next = self
                .segments(&month)?
                .iter()
                .filter_map(|p| segment_number(p))
                .max()
                .map_or(1, |n| n + 1);
            let path = self.dir.join(format!("{month}.s{next:06}{SUFFIX}"));
            let mut body = Vec::new();
            for (_, record) in &records {
                serde_json::to_writer(&mut body, record).map_err(|source| CorpusError::Json {
                    path: path.clone(),
                    line: 0,
                    source,
                })?;
                body.push(b'\n');
            }
            write_atomic(&path, &compress(&body).map_err(io(&path))?)?;
            written += records.len();
        }
        Ok(written)
    }

    /// Folds every month's segments into its monthly file ([`Corpus::add`] with nothing new).
    pub fn compact(&self) -> Result<(), CorpusError> {
        let months: BTreeSet<String> = self
            .files()?
            .iter()
            .filter(|p| segment_number(p).is_some())
            .filter_map(|p| {
                p.file_name()?
                    .to_str()?
                    .split('.')
                    .next()
                    .map(str::to_owned)
            })
            .collect();
        for month in months {
            self.rewrite_month(&month, Vec::new())?;
        }
        Ok(())
    }

    /// The month's segment files, in order.
    fn segments(&self, month: &str) -> Result<Vec<PathBuf>, CorpusError> {
        let prefix = format!("{month}.s");
        let mut out: Vec<PathBuf> = self
            .files()?
            .into_iter()
            .filter(|p| {
                p.file_name()
                    .and_then(|n| n.to_str())
                    .is_some_and(|n| n.starts_with(&prefix))
                    && segment_number(p).is_some()
            })
            .collect();
        out.sort();
        Ok(out)
    }
}

/// Records grouped by month, with their ids.
fn by_month(
    records: impl IntoIterator<Item = Value>,
) -> Result<BTreeMap<String, Vec<(u64, Value)>>, CorpusError> {
    let mut by_month: BTreeMap<String, Vec<(u64, Value)>> = BTreeMap::new();
    for record in records {
        let id = record
            .get("id")
            .and_then(Value::as_u64)
            .ok_or(CorpusError::MissingField("id"))?;
        let month = month_of(&record)?;
        by_month.entry(month).or_default().push((id, record));
    }
    Ok(by_month)
}

/// The number of a segment file (`YYYY-MM.sNNNNNN.jsonl.zst`), `None` for a month file.
fn segment_number(path: &Path) -> Option<u32> {
    let name = path.file_name()?.to_str()?.strip_suffix(SUFFIX)?;
    let (_, segment) = name.split_once('.')?;
    segment.strip_prefix('s')?.parse().ok()
}

/// UTC month (`YYYY-MM`) of a record's `date`.
fn month_of(record: &Value) -> Result<String, CorpusError> {
    let seconds = record
        .get("date")
        .and_then(Value::as_i64)
        .ok_or(CorpusError::MissingField("date"))?;
    let ts =
        jiff::Timestamp::from_second(seconds).map_err(|_| CorpusError::MissingField("date"))?;
    Ok(ts.strftime("%Y-%m").to_string())
}

/// The records of one file, read as they are consumed.
fn stream_lines(
    path: &Path,
) -> Result<impl Iterator<Item = Result<Value, CorpusError>> + use<>, CorpusError> {
    let file = fs::File::open(path).map_err(io(path))?;
    let mut decoder = zstd::Decoder::new(file).map_err(io(path))?;
    decoder.window_log_max(ZSTD_WINDOW_LOG).map_err(io(path))?;
    let path = path.to_owned();
    Ok(BufReader::new(decoder)
        .lines()
        .enumerate()
        .filter_map(move |(index, line)| match line {
            Ok(line) if line.is_empty() => None,
            Ok(line) => Some(
                serde_json::from_str(&line).map_err(|source| CorpusError::Json {
                    path: path.clone(),
                    line: index + 1,
                    source,
                }),
            ),
            Err(e) => Some(Err(io(&path)(e))),
        }))
}

fn compress(bytes: &[u8]) -> std::io::Result<Vec<u8>> {
    let mut encoder = zstd::Encoder::new(Vec::new(), ZSTD_LEVEL)?;
    encoder.long_distance_matching(true)?;
    encoder.window_log(ZSTD_WINDOW_LOG)?;
    encoder.write_all(bytes)?;
    encoder.finish()
}

/// Writes through a temporary file in the same directory, then renames over the target.
fn write_atomic(path: &Path, bytes: &[u8]) -> Result<(), CorpusError> {
    let dir = path.parent().unwrap_or(Path::new("."));
    fs::create_dir_all(dir).map_err(io(dir))?;
    let tmp = path.with_extension("tmp");
    fs::write(&tmp, bytes).map_err(io(&tmp))?;
    fs::rename(&tmp, path).map_err(io(path))
}

/// Reads a whole zstd file (long window). Convenience for tools.
pub fn read_zstd(path: &Path) -> Result<Vec<u8>, CorpusError> {
    let file = fs::File::open(path).map_err(io(path))?;
    let mut decoder = zstd::Decoder::new(file).map_err(io(path))?;
    decoder.window_log_max(ZSTD_WINDOW_LOG).map_err(io(path))?;
    let mut bytes = Vec::new();
    decoder.read_to_end(&mut bytes).map_err(io(path))?;
    Ok(bytes)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn add_merge_and_sets() {
        let dir = std::env::temp_dir().join(format!("leekwars-corpus-test-{}", std::process::id()));
        let corpus = Corpus::new(&dir);
        // 2026-12-01 and 2026-11-30 (UTC).
        let a = json!({"id": 2, "date": 1796083200, "x": 1});
        let b = json!({"id": 1, "date": 1796083199, "x": 1});
        let stats = corpus.add([a.clone(), b]).unwrap();
        assert_eq!(
            stats,
            AddStats {
                added: 2,
                replaced: 0
            }
        );
        let a2 = json!({"id": 2, "date": 1796083200, "x": 2});
        let c = json!({"id": 3, "date": 1796083300});
        let stats = corpus.add([a2.clone(), c]).unwrap();
        assert_eq!(
            stats,
            AddStats {
                added: 1,
                replaced: 1
            }
        );
        let names: Vec<String> = corpus
            .files()
            .unwrap()
            .iter()
            .map(|p| p.file_name().unwrap().to_string_lossy().into_owned())
            .collect();
        assert_eq!(names, ["2026-11.jsonl.zst", "2026-12.jsonl.zst"]);
        let all: Vec<Value> = corpus.raw_records().unwrap().map(Result::unwrap).collect();
        assert_eq!(all.len(), 3);
        assert_eq!(all[1], a2);
        corpus.add_to_set("mine", [3, 1]).unwrap();
        corpus.add_to_set("mine", [2]).unwrap();
        assert_eq!(corpus.set("mine").unwrap(), BTreeSet::from([1, 2, 3]));
        assert!(corpus.set("none").unwrap().is_empty());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn append_segments_then_fold() {
        let dir = std::env::temp_dir().join(format!("leekwars-corpus-seg-{}", std::process::id()));
        let corpus = Corpus::new(&dir);
        let rec = |id: u64, date: i64| json!({"id": id, "date": date});
        corpus.add([rec(5, 1796083200)]).unwrap();
        assert_eq!(
            corpus
                .append([rec(9, 1796083300), rec(7, 1796083300)])
                .unwrap(),
            2
        );
        assert_eq!(
            corpus
                .append([rec(8, 1796083400), rec(1, 1796083199)])
                .unwrap(),
            2
        );
        let names = |c: &Corpus| -> Vec<String> {
            c.files()
                .unwrap()
                .iter()
                .map(|p| p.file_name().unwrap().to_string_lossy().into_owned())
                .collect()
        };
        assert_eq!(
            names(&corpus),
            [
                "2026-11.s000001.jsonl.zst",
                "2026-12.jsonl.zst",
                "2026-12.s000001.jsonl.zst",
                "2026-12.s000002.jsonl.zst"
            ]
        );
        let ids = |c: &Corpus| -> Vec<u64> {
            c.raw_records()
                .unwrap()
                .map(|r| r.unwrap()["id"].as_u64().unwrap())
                .collect()
        };
        assert_eq!(ids(&corpus), [1, 5, 7, 9, 8]);
        // `add` folds the month's segments in; `compact` the rest.
        let stats = corpus.add([rec(6, 1796083500)]).unwrap();
        assert_eq!(
            stats,
            AddStats {
                added: 1,
                replaced: 0
            }
        );
        assert_eq!(
            names(&corpus),
            ["2026-11.s000001.jsonl.zst", "2026-12.jsonl.zst"]
        );
        assert_eq!(ids(&corpus), [1, 5, 6, 7, 8, 9]);
        corpus.compact().unwrap();
        assert_eq!(names(&corpus), ["2026-11.jsonl.zst", "2026-12.jsonl.zst"]);
        assert_eq!(ids(&corpus), [1, 5, 6, 7, 8, 9]);
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
