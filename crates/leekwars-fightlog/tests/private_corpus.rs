//! Round-trip over a full private corpus, when available.
//!
//! Set `LEEKWARS_PRIVATE` to a checkout of the private data repo to run it
//! (`$LEEKWARS_PRIVATE/data/fights`); without it the test passes trivially.

#![cfg(feature = "corpus")]

use std::collections::BTreeMap;
use std::path::PathBuf;

use leekwars_fightlog::compare::first_difference;
use leekwars_fightlog::corpus::Corpus;
use leekwars_fightlog::{
    Action, EffectType, EntityType, FightContext, FightRecord, FightType, UseResult,
};

#[test]
fn every_record_roundtrips() {
    let Some(root) = std::env::var_os("LEEKWARS_PRIVATE") else {
        eprintln!("LEEKWARS_PRIVATE not set: skipping the private corpus round-trip");
        return;
    };
    let corpus = Corpus::new(PathBuf::from(root).join("data/fights"));
    let mut count = 0;
    let mut other: BTreeMap<String, usize> = BTreeMap::new();
    for raw in corpus.raw_records().unwrap() {
        let raw = raw.unwrap();
        let id = raw["id"].clone();
        let record: FightRecord =
            serde_json::from_value(raw.clone()).unwrap_or_else(|e| panic!("fight {id}: {e}"));
        let back = serde_json::to_value(&record).unwrap();
        if let Some(diff) = first_difference(&raw, &back) {
            panic!("fight {id}: {diff}");
        }
        let mut unknown = |what: &str, known: bool| {
            if !known {
                *other.entry(what.to_owned()).or_default() += 1;
            }
        };
        unknown(
            "fight type",
            !matches!(record.fight_type, FightType::Other(_)),
        );
        unknown(
            "fight context",
            !matches!(record.context, FightContext::Other(_)),
        );
        for entity in &record.data.leeks {
            unknown(
                "entity type",
                !matches!(entity.entity_type(), EntityType::Other(_)),
            );
        }
        for action in &record.data.actions {
            match action {
                Action::Other(_) => unknown(&format!("action {}", i64::from(action.code())), false),
                Action::UseChip { result, .. }
                | Action::UseWeapon { result, .. }
                | Action::Summon { result, .. } => {
                    unknown("use result", !matches!(result, UseResult::Other(_)));
                }
                Action::AddEffect { kind, .. } => {
                    unknown("effect type", !matches!(kind, EffectType::Other(_)));
                }
                _ => {}
            }
        }
        count += 1;
    }
    assert!(count > 0, "empty corpus");
    assert!(other.is_empty(), "codes not covered: {other:?}");
    eprintln!("{count} fights round-trip, every action and code recognised");
}
