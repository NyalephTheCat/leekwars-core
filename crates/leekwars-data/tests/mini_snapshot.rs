//! The trimmed public snapshot (`cargo xtask fixtures`) parses into a fully modelled
//! [`GameData`].

use leekwars_data::rules;
use leekwars_data::{
    Area, EffectTargets, EffectType, GameData, ItemKind, LaunchType, Stat, UseResult,
};

const SNAPSHOT: &[u8] = include_bytes!("fixtures/get-all-mini.json");

fn data() -> GameData {
    GameData::from_json(SNAPSHOT).expect("fixture parses")
}

#[test]
fn fully_modelled() {
    let data = data();
    let unknown: Vec<_> = data.unknown_fields().collect();
    assert!(unknown.is_empty(), "unmodelled fields: {unknown:?}");
    assert!(!data.version.master_version.is_empty());
}

#[test]
fn pistol() {
    let data = data();
    let pistol = data.weapons.by_name("pistol").expect("pistol");
    assert_eq!(data.items[pistol.item].kind, ItemKind::Weapon);
    assert_eq!(
        data.weapon_by_item(pistol.item).map(|w| w.id),
        Some(pistol.id)
    );
    assert_eq!(
        data.constant("WEAPON_PISTOL").and_then(|c| c.as_i64()),
        Some(i64::from(pistol.item.raw()))
    );
    let damage = &pistol.effects[0];
    assert_eq!(damage.kind, EffectType::Damage);
    assert!(damage.targets.contains(EffectTargets::ENEMIES));
    assert!(pistol.range.min <= pistol.range.max);
    assert_ne!(pistol.area, Area::Other(0));
    assert!(!matches!(pistol.launch_type, LaunchType::Other(_)));
}

#[test]
fn leek_saber() {
    // The first weapon with a perpendicular line and a damage to max life passive (3.07).
    let data = data();
    let saber = data.weapons.by_name("leek_saber").expect("leek_saber");
    assert_eq!(saber.area, Area::PerpendicularLine);
    assert_eq!(saber.passive_effects[0].kind, EffectType::DamageToVitality);
}

#[test]
fn chips_and_summons() {
    let data = data();
    let shock = data.chips.by_name("shock").expect("shock");
    assert_eq!(data.items[shock.id.item()].kind, ItemKind::Chip);
    for summon in data.summons.iter() {
        for chip in &summon.chips {
            assert!(
                data.chips.get(*chip).is_some(),
                "{} uses {chip:?}",
                summon.name
            );
        }
        assert!(summon.stats.min[Stat::Life] <= summon.stats.max[Stat::Life]);
    }
}

#[test]
fn every_coded_constant_is_known() {
    // The generated enums cover every constant of their group in this snapshot.
    let data = data();
    for c in &data.constants {
        let Some(value) = c.as_i64() else { continue };
        let known =
            if c.name.starts_with("EFFECT_TARGET_") || c.name.starts_with("EFFECT_MODIFIER_") {
                true
            } else if c.name.starts_with("EFFECT_") {
                !matches!(EffectType::from(value), EffectType::Other(_))
            } else if c.name.starts_with("AREA_") {
                !matches!(Area::from(value), Area::Other(_))
            } else if c.name.starts_with("USE_") {
                !matches!(UseResult::from(value), UseResult::Other(_))
            } else if c.name.starts_with("LAUNCH_TYPE_") {
                !matches!(LaunchType::from(value), LaunchType::Other(_))
            } else {
                true
            };
        assert!(known, "{} = {value} has no variant", c.name);
    }
    assert_eq!(Area::PLUS_1, Area::Circle1);
    assert_eq!(EffectType::Damage.constant_name(), Some("EFFECT_DAMAGE"));
}

#[test]
fn level_rules_are_consistent() {
    for level in 1..=rules::MAX_LEVEL {
        let capital = rules::total_capital(level).unwrap();
        let base = rules::base_stats(level).unwrap();
        assert!(capital >= 50 && base[Stat::Life] >= 100);
    }
}
