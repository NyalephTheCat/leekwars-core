//! Loads the latest full snapshot of the private data repo, when available.
//!
//! Set `LEEKWARS_PRIVATE` to a checkout of the private data repo to run it
//! (`$LEEKWARS_PRIVATE/data/game`); without it the test passes trivially.

#![cfg(feature = "fs")]

use std::path::PathBuf;

use leekwars_data::snapshot::SnapshotDir;
use leekwars_data::{ItemKind, Stat};

#[test]
fn latest_snapshot_is_fully_modelled() {
    let Some(root) = std::env::var_os("LEEKWARS_PRIVATE") else {
        eprintln!("LEEKWARS_PRIVATE not set: skipping the private snapshot test");
        return;
    };
    let dir = PathBuf::from(root).join("data/game");
    let snapshot = SnapshotDir::latest(&dir).unwrap().expect("no snapshot");
    let data = snapshot.game_data().unwrap();
    assert_eq!(
        data.version.master_version,
        snapshot.manifest().master_version
    );

    let unknown: Vec<_> = data.unknown_fields().collect();
    assert!(unknown.is_empty(), "unmodelled fields: {unknown:?}");

    assert!(data.weapons.len() > 30 && data.chips.len() > 100 && data.items.len() > 500);
    for weapon in data.weapons.iter() {
        let item = &data.items[weapon.item];
        assert_eq!(item.kind, ItemKind::Weapon, "{}", weapon.name);
        assert_eq!(item.name, format!("weapon_{}", weapon.name));
        assert_eq!(data.weapon_by_item(weapon.item).unwrap().id, weapon.id);
    }
    for chip in data.chips.iter() {
        let item = &data.items[chip.id.item()];
        assert_eq!(item.kind, ItemKind::Chip, "{}", chip.name);
    }
    for summon in data.summons.iter() {
        for chip in &summon.chips {
            assert!(
                data.chips.get(*chip).is_some(),
                "{} uses chip {chip}",
                summon.name
            );
        }
        assert!(summon.stats.min[Stat::Life] <= summon.stats.max[Stat::Life]);
    }
    let pistol = data.weapons.by_name("pistol").unwrap();
    assert_eq!(
        data.constant("WEAPON_PISTOL").and_then(|c| c.as_i64()),
        Some(i64::from(pistol.item.raw()))
    );
    assert_eq!(pistol.effects[0].kind, leekwars_data::EffectType::Damage);
    // The effect type is the API's `id`, not its `type` (they differ for most chips).
    let steroid = data.chips.by_name("steroid").unwrap();
    assert_eq!(
        steroid.effects[0].kind,
        leekwars_data::EffectType::RawBuffStrength
    );
    eprintln!(
        "snapshot {}: {} items, {} weapons, {} chips, {} constants, {} functions",
        snapshot.path().display(),
        data.items.len(),
        data.weapons.len(),
        data.chips.len(),
        data.constants.len(),
        data.functions.len()
    );
}
