//! Serde mirror of the `data/get-all` response.
//!
//! These types follow the JSON exactly (field names, string-keyed maps, numeric codes). Every
//! struct keeps the fields it does not know in `extra`, so a game update that adds a field is
//! detected (see [`GameData::unknown_fields`](crate::GameData::unknown_fields)) instead of being
//! silently dropped. Use [`GameData`](crate::GameData) for the typed model.

// Fields mirror the JSON one to one; the typed model documents their meaning.
#![allow(missing_docs)]

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Fields not modelled by a raw struct.
pub type Extra = BTreeMap<String, Value>;

/// The whole `data/get-all` response.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct GetAll {
    /// The tables.
    pub data: Tables,
    /// Content hash of each table, as published by the API.
    pub hashes: BTreeMap<String, String>,
    /// Version of the whole data set.
    pub master_version: String,
    /// Unknown top-level fields.
    #[serde(flatten)]
    pub extra: Extra,
}

/// The tables of `data/get-all`. Maps are keyed by the decimal id.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Tables {
    /// Item catalogue.
    pub items: BTreeMap<String, Item>,
    /// Weapons.
    pub weapons: BTreeMap<String, Weapon>,
    /// Chips.
    pub chips: BTreeMap<String, Chip>,
    /// Chip template → item.
    pub chip_templates: BTreeMap<String, Template>,
    /// Summon templates.
    pub summon_templates: BTreeMap<String, SummonTemplate>,
    /// Components.
    pub components: BTreeMap<String, Component>,
    /// Hats.
    pub hats: BTreeMap<String, Hat>,
    /// Hat template → item.
    pub hat_templates: BTreeMap<String, Template>,
    /// Potions.
    pub potions: BTreeMap<String, Potion>,
    /// Crafting schemes.
    pub schemes: BTreeMap<String, Scheme>,
    /// Pomps (cosmetic options).
    pub pomps: BTreeMap<String, Pomp>,
    /// Alterations and their rules.
    pub alterations: Alterations,
    /// LeekScript constants.
    pub constants: Vec<Constant>,
    /// LeekScript functions.
    pub functions: Vec<Function>,
    /// Complexity labels of LeekScript functions (`"O(1)"`, …), by complexity id.
    pub complexities: BTreeMap<String, String>,
    /// Trophies (kept raw).
    pub trophies: Vec<Value>,
    /// Trophy categories (kept raw).
    pub trophy_categories: Vec<Value>,
    /// Unknown tables.
    #[serde(flatten)]
    pub extra: Extra,
}

/// An item of the catalogue.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Item {
    pub id: u16,
    pub name: String,
    #[serde(rename = "type")]
    pub kind: u8,
    pub level: u16,
    pub price: Option<u32>,
    pub crystals: u32,
    pub rarity: u8,
    pub buyable: bool,
    pub buyable_crystals: bool,
    pub sellable: bool,
    pub market: bool,
    pub public: bool,
    pub singleton: bool,
    pub trophy: Option<u16>,
    pub params: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub candy: Option<Value>,
    #[serde(flatten)]
    pub extra: Extra,
}

/// An effect of a weapon or chip. `id` is the effect type (`EFFECT_*`); `type` is a different
/// code (see [`crate::Effect::category`]).
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Effect {
    pub id: u16,
    #[serde(rename = "type")]
    pub kind: u16,
    pub value1: f64,
    pub value2: f64,
    pub turns: i32,
    pub targets: u8,
    pub modifiers: u8,
    #[serde(flatten)]
    pub extra: Extra,
}

/// A weapon.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Weapon {
    pub id: u16,
    pub item: u16,
    pub name: String,
    pub level: u16,
    pub cost: u8,
    pub min_range: u8,
    pub max_range: u8,
    pub launch_type: u8,
    pub area: u8,
    pub los: bool,
    pub max_uses: i16,
    pub effects: Vec<Effect>,
    pub passive_effects: Vec<Effect>,
    pub forgotten: bool,
    pub template: u16,
    #[serde(flatten)]
    pub extra: Extra,
}

/// A chip.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Chip {
    pub id: u16,
    pub name: String,
    pub level: u16,
    pub cost: u8,
    pub min_range: u8,
    pub max_range: u8,
    pub launch_type: u8,
    pub area: u8,
    pub los: bool,
    pub max_uses: i16,
    pub cooldown: i16,
    pub initial_cooldown: i16,
    pub team_cooldown: bool,
    pub effects: Vec<Effect>,
    #[serde(rename = "type")]
    pub kind: u8,
    pub template: u16,
    #[serde(flatten)]
    pub extra: Extra,
}

/// A template → item link (`chip_templates`, `hat_templates`).
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Template {
    pub id: u16,
    pub item: u16,
    #[serde(flatten)]
    pub extra: Extra,
}

/// A summon template.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SummonTemplate {
    pub id: u16,
    pub name: String,
    /// `[min, max]` per characteristic name.
    pub characteristics: BTreeMap<String, [i32; 2]>,
    pub chips: Vec<u16>,
    pub states: Vec<i32>,
    pub zone: i32,
    #[serde(flatten)]
    pub extra: Extra,
}

/// A component.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Component {
    pub id: u16,
    pub name: String,
    /// `[characteristic name, bonus]` pairs.
    pub stats: Vec<(String, i32)>,
    pub capacity: i32,
    /// Item id of the component.
    pub template: u16,
    #[serde(flatten)]
    pub extra: Extra,
}

/// A hat.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Hat {
    pub id: u16,
    pub item: u16,
    pub name: String,
    pub level: u16,
    pub width: f64,
    pub height: f64,
    pub crop: f64,
    #[serde(flatten)]
    pub extra: Extra,
}

/// A potion.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Potion {
    pub id: u16,
    pub name: String,
    pub level: u16,
    pub consumable: bool,
    pub duration: i32,
    pub effects: Vec<PotionEffect>,
    #[serde(flatten)]
    pub extra: Extra,
}

/// An effect of a potion.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PotionEffect {
    #[serde(rename = "type")]
    pub kind: u16,
    pub params: Vec<String>,
    #[serde(flatten)]
    pub extra: Extra,
}

/// A crafting scheme.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Scheme {
    pub id: u16,
    /// Crafting grid: `[item id, quantity]` or `null` per cell.
    pub items: Vec<Option<(u16, u32)>>,
    pub result: u16,
    pub quantity: u32,
    pub comment: String,
    #[serde(flatten)]
    pub extra: Extra,
}

/// A pomp (cosmetic option).
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Pomp {
    pub id: u16,
    pub name: String,
    pub template: u16,
    #[serde(flatten)]
    pub extra: Extra,
}

/// The `alterations` table: entries plus the rules of the alteration system.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Alterations {
    pub alterations: BTreeMap<String, Alteration>,
    pub component_families: BTreeMap<String, Value>,
    pub efficiency: Value,
    pub gains: Value,
    pub max_items: Value,
    pub weights: Value,
    pub well_coefficient: Value,
    #[serde(flatten)]
    pub extra: Extra,
}

/// An alteration.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Alteration {
    pub id: u16,
    pub name: String,
    pub carac: String,
    pub family: u8,
    pub number: i32,
    /// Item id of the alteration.
    pub template: u16,
    #[serde(flatten)]
    pub extra: Extra,
}

/// A LeekScript constant.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Constant {
    pub id: u16,
    pub name: String,
    pub value: String,
    #[serde(rename = "type")]
    pub kind: u8,
    pub category: u8,
    pub deprecated: bool,
    pub replacement: Option<u16>,
    /// Published when true only.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub polyglot_only: bool,
    #[serde(flatten)]
    pub extra: Extra,
}

/// A LeekScript function.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Function {
    pub id: u16,
    pub name: String,
    pub arguments_names: Vec<String>,
    pub arguments_types: Vec<String>,
    pub optional: Vec<bool>,
    pub return_name: String,
    pub return_type: i32,
    pub operations: i64,
    pub complexity: i32,
    pub category: u8,
    pub deprecated: bool,
    pub replacement: Option<u16>,
    #[serde(flatten)]
    pub extra: Extra,
}
