//! `cargo xtask <command>`: automation for leekwars-core.
//!
//! Commands that read or write private data find it through `--private <dir>` or the
//! `LEEKWARS_PRIVATE` environment variable (a checkout of the private data repo).

mod fixtures;
mod gen_codes;

use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use clap::{Parser, Subcommand};
use leekwars_api::{CachePolicy, Client};
use leekwars_data::diff::diff;
use leekwars_data::snapshot::{self, Response, SnapshotDir};

#[derive(Parser)]
#[command(name = "xtask", about = "leekwars-core automation")]
struct Cli {
    /// Private data repo checkout (default: $LEEKWARS_PRIVATE).
    #[arg(long, global = true, env = "LEEKWARS_PRIVATE")]
    private: Option<PathBuf>,
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Fetch data/get-all and service/get-all into a new snapshot directory (skipped when
    /// the latest snapshot has the same master version).
    FetchData {
        /// Snapshot root (default: `<private>/data/game`).
        #[arg(long)]
        root: Option<PathBuf>,
        /// Store a new snapshot even if the master version did not change.
        #[arg(long)]
        force: bool,
    },
    /// Compare two snapshots table by table (default: the two latest).
    DiffData {
        /// Older snapshot directory.
        old: Option<PathBuf>,
        /// Newer snapshot directory.
        new: Option<PathBuf>,
    },
    /// Regenerate the public test fixtures (trimmed snapshot, anonymised fights) from
    /// private data.
    Fixtures,
    /// Generate `leekwars-data/src/codes.rs` from the LeekScript constants of a snapshot.
    GenCodes {
        /// A `data/get-all` JSON file (default: the latest private snapshot).
        #[arg(long)]
        from: Option<PathBuf>,
        /// Fail if the file is not up to date instead of writing it.
        #[arg(long)]
        check: bool,
    },
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    let private = cli.private.clone();
    let require_private = || {
        private
            .clone()
            .context("set --private or LEEKWARS_PRIVATE to the private data repo")
    };
    match cli.command {
        Command::FetchData { root, force } => {
            let root = match root {
                Some(root) => root,
                None => require_private()?.join("data/game"),
            };
            fetch_data(&root, force)
        }
        Command::DiffData { old, new } => {
            let (old, new) = match (old, new) {
                (Some(old), Some(new)) => (SnapshotDir::open(old)?, SnapshotDir::open(new)?),
                (None, None) => {
                    let mut all = SnapshotDir::list(&require_private()?.join("data/game"))?;
                    if all.len() < 2 {
                        bail!("fewer than two snapshots to compare");
                    }
                    let new = all.pop().unwrap();
                    (all.pop().unwrap(), new)
                }
                _ => bail!("give both snapshot directories, or none"),
            };
            diff_data(&old, &new)
        }
        Command::Fixtures => fixtures::regenerate(&require_private()?, &workspace_root()),
        Command::GenCodes { from, check } => {
            let bytes = match from {
                Some(file) => {
                    std::fs::read(&file).with_context(|| format!("reading {}", file.display()))?
                }
                None => SnapshotDir::latest(&require_private()?.join("data/game"))?
                    .context("no snapshot")?
                    .read(snapshot::DATA_FILE)?,
            };
            let get_all = serde_json::from_slice(&bytes)?;
            let target = workspace_root().join("crates/leekwars-data/src/codes.rs");
            gen_codes::run(&get_all, &target, check)
        }
    }
}

fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("xtask lives in the workspace")
        .to_owned()
}

fn fetch_data(root: &Path, force: bool) -> Result<()> {
    let runtime = tokio::runtime::Runtime::new()?;
    runtime.block_on(async {
        let client = Client::builder().build()?;
        let data = client.game_data(CachePolicy::Bypass).await?;
        let master = data.data.version.master_version.clone();
        let latest = if root.exists() {
            SnapshotDir::latest(root)?
        } else {
            None
        };
        if let Some(latest) = &latest
            && latest.manifest().master_version == master
            && !force
        {
            println!("up to date: {} ({master})", latest.path().display());
            return Ok(());
        }
        let services = client.services(CachePolicy::Bypass).await?;
        let created = SnapshotDir::create(
            root,
            &master,
            jiff::Timestamp::now(),
            Some("cargo xtask fetch-data"),
            &[
                Response {
                    name: snapshot::DATA_FILE,
                    endpoint: "data/get-all",
                    body: &data.body,
                },
                Response {
                    name: snapshot::SERVICE_FILE,
                    endpoint: "service/get-all",
                    body: &services,
                },
            ],
        )?;
        println!("new snapshot: {}", created.path().display());
        let unknown: Vec<_> = data.data.unknown_fields().collect();
        if !unknown.is_empty() {
            println!("fields not modelled by leekwars-data (review the game update):");
            for field in unknown {
                println!("  {}.{}", field.table, field.field);
            }
        }
        if let Some(latest) = latest {
            diff_data(&latest, &created)?;
        }
        Ok(())
    })
}

fn diff_data(old: &SnapshotDir, new: &SnapshotDir) -> Result<()> {
    let read = |s: &SnapshotDir| -> Result<serde_json::Value> {
        Ok(serde_json::from_slice(&s.read(snapshot::DATA_FILE)?)?)
    };
    let d = diff(&read(old)?, &read(new)?);
    println!("{} → {}", old.path().display(), new.path().display());
    if d.tables.is_empty() {
        println!("no differences");
    }
    for table in d.tables {
        let list = |keys: &[String]| {
            if keys.len() > 12 {
                format!("{} …", keys[..12].join(", "))
            } else {
                keys.join(", ")
            }
        };
        println!("{}:", table.table);
        for (label, keys) in [
            ("added", &table.added),
            ("removed", &table.removed),
            ("changed", &table.changed),
        ] {
            if !keys.is_empty() {
                println!("  {label} ({}): {}", keys.len(), list(keys));
            }
        }
    }
    Ok(())
}
