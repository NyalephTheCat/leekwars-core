//! One anonymised fight per fight type (`cargo xtask fixtures`): each round-trips losslessly
//! and decodes every action.

use leekwars_fightlog::compare::first_difference;
use leekwars_fightlog::{Action, EntityType, FightRecord, FightType, UseResult};
use serde_json::Value;

const FIXTURES: &[(&str, &str, FightType)] = &[
    ("solo", include_str!("fixtures/solo.json"), FightType::Solo),
    (
        "farmer",
        include_str!("fixtures/farmer.json"),
        FightType::Farmer,
    ),
    ("team", include_str!("fixtures/team.json"), FightType::Team),
    (
        "battle-royale",
        include_str!("fixtures/battle-royale.json"),
        FightType::BattleRoyale,
    ),
    ("boss", include_str!("fixtures/boss.json"), FightType::Boss),
    ("war", include_str!("fixtures/war.json"), FightType::War),
    (
        "chest-hunt",
        include_str!("fixtures/chest-hunt.json"),
        FightType::ChestHunt,
    ),
    (
        "colossus",
        include_str!("fixtures/colossus.json"),
        FightType::Colossus,
    ),
];

#[test]
fn every_fixture_roundtrips() {
    for (name, json, fight_type) in FIXTURES {
        let raw: Value = serde_json::from_str(json).unwrap();
        let record =
            FightRecord::from_json(json.as_bytes()).unwrap_or_else(|e| panic!("{name}: {e}"));
        assert_eq!(record.fight_type, *fight_type, "{name}");
        assert_eq!(record.unrecognised_actions(), 0, "{name}");
        let back = serde_json::to_value(&record).unwrap();
        assert_eq!(first_difference(&raw, &back), None, "{name}");
    }
}

#[test]
fn solo_fight_structure() {
    let record = FightRecord::from_json(FIXTURES[0].1.as_bytes()).unwrap();
    let data = &record.data;
    assert!(matches!(data.actions.first(), Some(Action::StartFight)));
    assert!(
        data.leeks
            .iter()
            .any(|e| e.entity_type() == EntityType::Leek && !e.summon)
    );
    assert!(data.actions.iter().any(|a| matches!(
        a,
        Action::UseWeapon {
            result: UseResult::Success | UseResult::Critical,
            ..
        } | Action::UseChip {
            result: UseResult::Success | UseResult::Critical,
            ..
        }
    )));
    // Every move ends on its destination.
    for action in &data.actions {
        if let Action::Move { to, path, .. } = action {
            assert_eq!(path.last(), Some(to));
        }
    }
    assert!(data.map.obstacle_cells().count() > 0);
}
