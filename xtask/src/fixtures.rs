//! `cargo xtask fixtures`: public test fixtures derived from private data.
//!
//! - `crates/leekwars-data/tests/fixtures/get-all-mini.json`: the latest snapshot trimmed to a
//!   few entries per table (all LeekScript constants kept, so `gen-codes --check` works on it).
//! - `crates/leekwars-fightlog/tests/fixtures/<type>.json`: one fight per fight type,
//!   anonymised (every name replaced, chat messages and comments removed).

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use anyhow::{Context, Result};
use leekwars_data::snapshot::{self, SnapshotDir};
use leekwars_fightlog::FightType;
use leekwars_fightlog::corpus::Corpus;
use serde_json::{Map, Value};

const WEAPONS: &[&str] = &[
    "pistol",
    "magnum",
    "laser",
    "grenade_launcher",
    "leek_saber",
];
const CHIPS: &[&str] = &["shock", "bandage", "helmet", "teleportation", "puny_bulb"];

pub fn regenerate(private: &Path, workspace: &Path) -> Result<()> {
    mini_snapshot(private, workspace)?;
    fights(private, workspace)
}

fn mini_snapshot(private: &Path, workspace: &Path) -> Result<()> {
    let snap = SnapshotDir::latest(&private.join("data/game"))?.context("no snapshot")?;
    let mut all: Value = serde_json::from_slice(&snap.read(snapshot::DATA_FILE)?)?;
    let data = all["data"].as_object_mut().context("no data")?;

    let keep_by_name = |table: &Value, names: &[&str]| -> BTreeSet<String> {
        table
            .as_object()
            .map(|t| {
                t.iter()
                    .filter(|(_, v)| names.contains(&v["name"].as_str().unwrap_or("")))
                    .map(|(k, _)| k.clone())
                    .collect()
            })
            .unwrap_or_default()
    };
    let first = |table: &Value, n: usize| -> BTreeSet<String> {
        table
            .as_object()
            .map(|t| t.keys().take(n).cloned().collect())
            .unwrap_or_default()
    };

    let weapons = keep_by_name(&data["weapons"], WEAPONS);
    let summons = first(&data["summon_templates"], 1);
    let mut chips = keep_by_name(&data["chips"], CHIPS);
    for key in &summons {
        for chip in data["summon_templates"][key]["chips"]
            .as_array()
            .into_iter()
            .flatten()
        {
            chips.insert(chip.to_string());
        }
    }
    let components = first(&data["components"], 2);
    let hats = first(&data["hats"], 1);
    let potions = first(&data["potions"], 1);
    let schemes = first(&data["schemes"], 1);
    let pomps = first(&data["pomps"], 1);
    let alterations = first(&data["alterations"]["alterations"], 2);

    // Items referenced by the kept entries.
    let mut items: BTreeSet<String> = BTreeSet::new();
    for key in &weapons {
        items.insert(data["weapons"][key]["item"].to_string());
    }
    items.extend(chips.iter().cloned());
    items.extend(potions.iter().cloned());
    for key in &components {
        items.insert(data["components"][key]["template"].to_string());
    }
    for key in &hats {
        items.insert(data["hats"][key]["item"].to_string());
    }
    for key in &schemes {
        let scheme = &data["schemes"][key];
        items.insert(scheme["result"].to_string());
        for cell in scheme["items"].as_array().into_iter().flatten() {
            if let Some(item) = cell.get(0) {
                items.insert(item.to_string());
            }
        }
    }
    for key in &alterations {
        items.insert(data["alterations"]["alterations"][key]["template"].to_string());
    }

    let retain = |table: &mut Value, keys: &BTreeSet<String>| {
        if let Some(t) = table.as_object_mut() {
            t.retain(|k, _| keys.contains(k));
        }
    };
    retain(&mut data["weapons"], &weapons);
    retain(&mut data["chips"], &chips);
    retain(&mut data["summon_templates"], &summons);
    retain(&mut data["components"], &components);
    retain(&mut data["hats"], &hats);
    retain(&mut data["potions"], &potions);
    retain(&mut data["schemes"], &schemes);
    retain(&mut data["pomps"], &pomps);
    retain(&mut data["alterations"]["alterations"], &alterations);
    retain(&mut data["items"], &items);
    let chip_templates: BTreeSet<String> = chips
        .iter()
        .map(|c| data["chips"][c]["template"].to_string())
        .collect();
    retain(&mut data["chip_templates"], &chip_templates);
    let hat_templates = first(&data["hat_templates"], 1);
    retain(&mut data["hat_templates"], &hat_templates);
    for table in ["functions", "trophies"] {
        if let Some(list) = data[table].as_array_mut() {
            list.truncate(5);
        }
    }

    let out = workspace.join("crates/leekwars-data/tests/fixtures/get-all-mini.json");
    std::fs::create_dir_all(out.parent().unwrap())?;
    std::fs::write(&out, serde_json::to_string_pretty(&all)? + "\n")?;
    println!("wrote {}", out.display());
    Ok(())
}

fn fights(private: &Path, workspace: &Path) -> Result<()> {
    let corpus = Corpus::new(private.join("data/fights"));
    let mine = corpus.set("mine")?;
    // Prefer our own fights; fall back to any fight of the type.
    let mut chosen: BTreeMap<&'static str, (bool, Value)> = BTreeMap::new();
    for raw in corpus.raw_records()? {
        let raw = raw?;
        let Some(name) = fixture_name(&raw) else {
            continue;
        };
        let is_mine = raw["id"].as_u64().is_some_and(|id| mine.contains(&id));
        let size = raw.to_string().len();
        let better = match chosen.get(name) {
            None => true,
            Some((was_mine, current)) => {
                (is_mine && !was_mine) || (is_mine == *was_mine && size < current.to_string().len())
            }
        };
        if better {
            chosen.insert(name, (is_mine, raw));
        }
    }
    let dir = workspace.join("crates/leekwars-fightlog/tests/fixtures");
    std::fs::create_dir_all(&dir)?;
    for (name, (_, mut record)) in chosen {
        anonymise(&mut record);
        let out = dir.join(format!("{name}.json"));
        std::fs::write(&out, serde_json::to_string(&record)? + "\n")?;
        println!("wrote {}", out.display());
    }
    Ok(())
}

fn fixture_name(record: &Value) -> Option<&'static str> {
    let fight_type = FightType::from(record["type"].as_i64()?);
    Some(match fight_type {
        FightType::Solo => "solo",
        FightType::Farmer => "farmer",
        FightType::Team => "team",
        FightType::BattleRoyale => "battle-royale",
        FightType::Boss => "boss",
        FightType::War => "war",
        FightType::ChestHunt => "chest-hunt",
        FightType::Colossus => "colossus",
        FightType::CaptureFlag => "capture-flag",
        FightType::Other(_) => return None,
    })
}

/// Replaces every name by a stable placeholder, empties chat messages and comments.
fn anonymise(record: &mut Value) {
    let mut names: BTreeMap<String, String> = BTreeMap::new();
    if let Some(obj) = record.as_object_mut() {
        obj.insert("comments".into(), Value::Array(Vec::new()));
    }
    walk(record, &mut names);
    if let Some(actions) = record["data"]["actions"].as_array_mut() {
        for action in actions {
            if action.get(0).and_then(Value::as_i64) == Some(203) {
                action[1] = Value::String("…".into());
            }
        }
    }
}

fn walk(value: &mut Value, names: &mut BTreeMap<String, String>) {
    match value {
        Value::Object(map) => anonymise_object(map, names),
        Value::Array(items) => items.iter_mut().for_each(|v| walk(v, names)),
        _ => {}
    }
}

fn anonymise_object(map: &mut Map<String, Value>, names: &mut BTreeMap<String, String>) {
    for (key, value) in map.iter_mut() {
        let is_name = matches!(key.as_str(), "name" | "team1_name" | "team2_name");
        match value {
            Value::String(text) if is_name => {
                let next = names.len() + 1;
                let placeholder = names
                    .entry(text.clone())
                    .or_insert_with(|| format!("Name {next}"))
                    .clone();
                *text = placeholder;
            }
            other => walk(other, names),
        }
    }
}
