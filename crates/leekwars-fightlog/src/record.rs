use std::collections::BTreeMap;

use leekwars_data::{ChipId, EntityType, FightContext, FightType, ItemId, Stat, Stats};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::Extra;
use crate::action::Action;

/// A `fight/get` response: a finished fight with its participants, report and log.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct FightRecord {
    /// Fight id.
    pub id: u64,
    /// Fight type.
    #[serde(rename = "type")]
    pub fight_type: FightType,
    /// Why the fight happened.
    pub context: FightContext,
    /// Status code (2 = finished).
    pub status: i32,
    /// Winning team (1, 2, … ; 0 = draw).
    pub winner: i32,
    /// Farmer who started the fight, when known.
    pub starter: Option<i64>,
    /// Random seed of the fight.
    pub seed: i64,
    /// Start time, Unix seconds.
    pub date: i64,
    /// Year of the fight.
    pub year: i32,
    /// Tournament id, or -1.
    pub tournament: i64,
    /// View count.
    pub views: u64,
    /// Leeks of team 1.
    pub leeks1: Vec<LeekSummary>,
    /// Leeks of team 2.
    pub leeks2: Vec<LeekSummary>,
    /// Farmers of team 1.
    pub farmers1: Farmers,
    /// Farmers of team 2.
    pub farmers2: Farmers,
    /// Name of team 1, when the fight type has one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub team1_name: Option<String>,
    /// Name of team 2, when the fight type has one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub team2_name: Option<String>,
    /// Farmer of side 1 (farmer fights).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub farmer1: Option<i64>,
    /// Farmer of side 2 (farmer fights).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub farmer2: Option<i64>,
    /// Team of side 1 (team fights), as published.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub team1: Option<Value>,
    /// Team of side 2 (team fights), as published.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub team2: Option<Value>,
    /// Boss (boss fights), as published.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub boss_name: Option<Value>,
    /// The fight report (rewards, XP, duration).
    pub report: Report,
    /// The fight itself: map, entities, action log.
    pub data: FightData,
    /// Trophies unlocked during the fight.
    pub trophies: Vec<Value>,
    /// Comments.
    pub comments: Vec<Value>,
    /// Unknown fields.
    #[serde(flatten)]
    pub extra: Extra,
}

/// A leek as listed in a record's `leeks1` / `leeks2`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct LeekSummary {
    /// Leek id (negative for non-player entities).
    pub id: i64,
    /// Name.
    pub name: String,
    /// Level.
    pub level: u16,
    /// Owner farmer id (absent for boss mobs).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub farmer: Option<i64>,
    /// Other fields (appearance, talent, title…).
    #[serde(flatten)]
    pub extra: Extra,
}

/// The farmers of one side. Usually an object keyed by farmer id; the API sends a list when
/// the keys are 0, 1, … (boss fights) and `[]` when empty. The shape is kept for round-trips.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Farmers {
    /// Keyed by farmer id.
    ById(BTreeMap<String, FarmerSummary>),
    /// A plain list.
    List(Vec<FarmerSummary>),
}

impl Farmers {
    /// The farmers, whatever the shape.
    pub fn iter(&self) -> Box<dyn Iterator<Item = &FarmerSummary> + '_> {
        match self {
            Farmers::ById(map) => Box::new(map.values()),
            Farmers::List(list) => Box::new(list.iter()),
        }
    }
}

/// A farmer as listed in `farmers1` / `farmers2`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct FarmerSummary {
    /// Farmer id (-1 for non-player entities).
    pub id: i64,
    /// Name.
    pub name: String,
    /// Other fields.
    #[serde(flatten)]
    pub extra: Extra,
}

/// The fight report.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Report {
    /// Duration in turns.
    pub duration: u32,
    /// Winning side as seen by the report.
    pub win: i32,
    /// Results of team 1's leeks.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub leeks1: Option<Vec<ReportLeek>>,
    /// Results of team 2's leeks.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub leeks2: Option<Vec<ReportLeek>>,
    /// Other fields (bonuses, flags, season, team and farmer results…).
    #[serde(flatten)]
    pub extra: Extra,
}

/// A leek's result in the report.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ReportLeek {
    /// Leek id (negative for non-player entities).
    pub id: i64,
    /// Name.
    pub name: String,
    /// Level after the fight.
    pub level: u16,
    /// Died during the fight.
    pub dead: bool,
    /// Other fields (XP, money, talent…).
    #[serde(flatten)]
    pub extra: Extra,
}

/// The fight: map, entities and action log.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct FightData {
    /// Log format version.
    pub version: u32,
    /// The map.
    pub map: FightMap,
    /// Entities at the start of the fight (leeks, bosses, mobs, chests…), indexed by fight
    /// entity id; summons appear as they are created.
    pub leeks: Vec<Entity>,
    /// The action log.
    pub actions: Vec<Action>,
    /// Whether each leek (by leek id) ended dead.
    pub dead: BTreeMap<String, bool>,
    /// Operations used by each farmer's AIs (by side or farmer, as published).
    pub ops: BTreeMap<String, u64>,
    /// Unknown fields.
    #[serde(flatten)]
    pub extra: Extra,
}

/// The fight map.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct FightMap {
    /// Map id (custom or fixed maps).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<u64>,
    /// Width parameter of the diamond-shaped grid.
    pub width: u16,
    /// Height parameter of the diamond-shaped grid.
    pub height: u16,
    /// Map type (theme).
    #[serde(rename = "type")]
    pub kind: i32,
    /// Obstacles: cell number (decimal string, as published) → obstacle size code. See
    /// [`FightMap::obstacle_cells`].
    pub obstacles: BTreeMap<String, i32>,
    /// Pattern (fixed maps), as published.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pattern: Option<Value>,
    /// Unknown fields.
    #[serde(flatten)]
    pub extra: Extra,
}

/// An entity of the fight at its start.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Entity {
    /// Fight entity id (index in [`FightData::leeks`]).
    pub id: i32,
    /// Name.
    pub name: String,
    /// Entity type code as stored in the log; see [`Entity::entity_type`].
    #[serde(rename = "type")]
    pub kind: i32,
    /// Team (1, 2, …).
    pub team: i32,
    /// Owner farmer id (-1 for non-player entities).
    pub farmer: i64,
    /// Level.
    pub level: u16,
    /// Whether it is a summon.
    pub summon: bool,
    /// Summoner entity id, for summons.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub owner: Option<i32>,
    /// Starting cell (absent for entities that start off the map).
    #[serde(rename = "cellPos")]
    pub cell: Option<u32>,
    /// Life.
    pub life: i32,
    /// Strength.
    pub strength: i32,
    /// Wisdom.
    pub wisdom: i32,
    /// Agility.
    pub agility: i32,
    /// Resistance.
    pub resistance: i32,
    /// Science.
    pub science: i32,
    /// Magic.
    pub magic: i32,
    /// Frequency.
    pub frequency: i32,
    /// Cores.
    pub cores: i32,
    /// RAM.
    pub ram: i32,
    /// Turn points.
    pub tp: i32,
    /// Movement points.
    pub mp: i32,
    /// Equipment (leeks only).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub equipment: Option<Equipment>,
    /// Other fields (appearance, orientation, critical…).
    #[serde(flatten)]
    pub extra: Extra,
}

impl Entity {
    /// The entity's type. The log stores LeekScript's `ENTITY_*` value minus one (inferred
    /// from real fights: leeks are 0, bulbs 1 and plants 5, the last two always summons).
    pub fn entity_type(&self) -> EntityType {
        EntityType::from(i64::from(self.kind) + 1)
    }

    /// Characteristics as a [`Stats`] value.
    pub fn stats(&self) -> Stats {
        let mut s = Stats::ZERO;
        s[Stat::Life] = self.life;
        s[Stat::Strength] = self.strength;
        s[Stat::Wisdom] = self.wisdom;
        s[Stat::Agility] = self.agility;
        s[Stat::Resistance] = self.resistance;
        s[Stat::Science] = self.science;
        s[Stat::Magic] = self.magic;
        s[Stat::Frequency] = self.frequency;
        s[Stat::Cores] = self.cores;
        s[Stat::Ram] = self.ram;
        s[Stat::Tp] = self.tp;
        s[Stat::Mp] = self.mp;
        s
    }
}

/// A leek's equipment.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Equipment {
    /// Weapons, as item ids.
    pub weapons: Vec<ItemId>,
    /// Chips.
    pub chips: Vec<ChipId>,
    /// Components.
    pub components: Vec<ComponentRef>,
    /// Saved loadout used, as published.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub loadout: Option<Value>,
    /// Unknown fields.
    #[serde(flatten)]
    pub extra: Extra,
}

/// A component in an equipment list.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ComponentRef {
    /// The component's item id.
    #[serde(rename = "template")]
    pub item: ItemId,
    /// Unknown fields.
    #[serde(flatten)]
    pub extra: Extra,
}

impl FightMap {
    /// Obstacles as `(cell, size code)` pairs, skipping keys that are not cell numbers.
    pub fn obstacle_cells(&self) -> impl Iterator<Item = (u32, i32)> + '_ {
        self.obstacles
            .iter()
            .filter_map(|(cell, &size)| Some((cell.parse().ok()?, size)))
    }
}

impl FightRecord {
    /// Parses a `fight/get` response.
    pub fn from_json(bytes: &[u8]) -> Result<Self, serde_json::Error> {
        serde_json::from_slice(bytes)
    }

    /// Number of actions that were not recognised (kept as [`Action::Other`]).
    pub fn unrecognised_actions(&self) -> usize {
        self.data
            .actions
            .iter()
            .filter(|a| matches!(a, Action::Other(_)))
            .count()
    }
}
