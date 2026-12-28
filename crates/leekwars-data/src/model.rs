//! Typed model of the game data.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::codes::{Area, EffectModifiers, EffectTargets, EffectType, EntityState, LaunchType};
use crate::id::{
    AlterationId, ChipId, ComponentId, HatId, Id, ItemId, PompId, PotionId, SchemeId, SummonId,
    WeaponId,
};
use crate::stat::{Stat, StatRange};
use crate::table::Entry;

/// Kind of an item, from the item's `type` code.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub enum ItemKind {
    /// A weapon (`weapons` table).
    Weapon,
    /// A chip (`chips` table).
    Chip,
    /// A potion (`potions` table).
    Potion,
    /// A hat (`hats` table).
    Hat,
    /// A pomp (`pomps` table).
    Pomp,
    /// A fight pack.
    FightPack,
    /// A resource (habs, crystals, boxes, crafting materials…).
    Resource,
    /// A component (`components` table).
    Component,
    /// A crafting scheme (`schemes` table).
    Scheme,
    /// An alteration.
    Alteration,
    /// A code this crate does not know yet.
    Other(u8),
}

impl ItemKind {
    /// Kind from the API's `type` code.
    pub fn from_code(code: u8) -> Self {
        match code {
            1 => ItemKind::Weapon,
            2 => ItemKind::Chip,
            3 => ItemKind::Potion,
            4 => ItemKind::Hat,
            5 => ItemKind::Pomp,
            6 => ItemKind::FightPack,
            7 => ItemKind::Resource,
            8 => ItemKind::Component,
            9 => ItemKind::Scheme,
            10 => ItemKind::Alteration,
            other => ItemKind::Other(other),
        }
    }
}

/// An item of the catalogue.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Item {
    /// Item id.
    pub id: ItemId,
    /// Internal name (`"weapon_pistol"`, `"chip_shock"`, …).
    pub name: String,
    /// Kind.
    pub kind: ItemKind,
    /// Level required to equip or use it.
    pub level: u16,
    /// Price in habs, if sold for habs.
    pub price: Option<u32>,
    /// Price in crystals (0 if not sold for crystals).
    pub crystals: u32,
    /// Rarity tier.
    pub rarity: u8,
    /// Can be bought.
    pub buyable: bool,
    /// Can be bought with crystals.
    pub buyable_crystals: bool,
    /// Can be sold.
    pub sellable: bool,
    /// Tradable on the market.
    pub market: bool,
    /// Publicly listed.
    pub public: bool,
    /// At most one per farmer.
    pub singleton: bool,
    /// Trophy that grants it, if any.
    pub trophy: Option<u16>,
    /// Kind-specific parameter string (e.g. the template of a weapon).
    pub params: String,
}

/// Minimum and maximum range, in cells.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub struct Range {
    /// Minimum distance.
    pub min: u8,
    /// Maximum distance.
    pub max: u8,
}

/// An effect of a weapon or chip.
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub struct Effect {
    /// Effect type (the API's `id` field).
    pub kind: EffectType,
    /// The API's `type` field: a category distinct from the effect type (meaning not
    /// established yet).
    pub category: u16,
    /// Base value.
    pub value1: f64,
    /// Random extra value (an effect rolls `value1 + jet * value2`).
    pub value2: f64,
    /// Duration in turns (0 = instantaneous).
    pub turns: i32,
    /// Which entities it applies to.
    pub targets: EffectTargets,
    /// How it combines and scales.
    pub modifiers: EffectModifiers,
}

/// A weapon.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Weapon {
    /// Weapon id.
    pub id: WeaponId,
    /// Item id (what LeekScript's `WEAPON_*` constants hold).
    pub item: ItemId,
    /// Name (`"pistol"`).
    pub name: String,
    /// Level required.
    pub level: u16,
    /// Turn point cost per use.
    pub cost: u8,
    /// Range.
    pub range: Range,
    /// Cells it can target.
    pub launch_type: LaunchType,
    /// Area of effect.
    pub area: Area,
    /// Needs line of sight.
    pub los: bool,
    /// Uses per turn (`None` = unlimited).
    pub max_uses: Option<u8>,
    /// Effects of a use.
    pub effects: Vec<Effect>,
    /// Effects triggered passively while equipped.
    pub passive_effects: Vec<Effect>,
    /// Retired from the game.
    pub forgotten: bool,
    /// Visual template.
    pub template: u16,
}

/// A chip.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Chip {
    /// Chip id (equal to its item id).
    pub id: ChipId,
    /// Name (`"shock"`).
    pub name: String,
    /// Level required.
    pub level: u16,
    /// Turn point cost.
    pub cost: u8,
    /// Range.
    pub range: Range,
    /// Cells it can target.
    pub launch_type: LaunchType,
    /// Area of effect.
    pub area: Area,
    /// Needs line of sight.
    pub los: bool,
    /// Uses per turn (`None` = unlimited).
    pub max_uses: Option<u8>,
    /// Cooldown in turns after a use (0 = none).
    pub cooldown: i16,
    /// Cooldown at the start of the fight.
    pub initial_cooldown: i16,
    /// The cooldown is shared by the whole team.
    pub team_cooldown: bool,
    /// Effects of a use.
    pub effects: Vec<Effect>,
    /// Chip category code.
    pub category: u8,
    /// Visual template.
    pub template: u16,
}

/// A summon template (bulbs and other summons).
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SummonTemplate {
    /// Template id.
    pub id: SummonId,
    /// Name (`"puny_bulb"`).
    pub name: String,
    /// Characteristic ranges.
    pub stats: StatRange,
    /// Chips the summon uses.
    pub chips: Vec<ChipId>,
    /// States the summon starts with.
    pub states: Vec<EntityState>,
    /// Zone code.
    pub zone: i32,
}

/// A component (equipment granting characteristic bonuses).
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Component {
    /// Component id.
    pub id: ComponentId,
    /// Item id.
    pub item: ItemId,
    /// Name (`"core"`).
    pub name: String,
    /// Characteristic bonuses.
    pub stats: Vec<(Stat, i32)>,
    /// Capacity value of the component.
    pub capacity: i32,
}

/// A hat.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Hat {
    /// Hat id.
    pub id: HatId,
    /// Item id.
    pub item: ItemId,
    /// Name.
    pub name: String,
    /// Level required.
    pub level: u16,
    /// Rendering width.
    pub width: f64,
    /// Rendering height.
    pub height: f64,
    /// Rendering crop.
    pub crop: f64,
}

/// An effect of a potion.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PotionEffect {
    /// Effect code.
    pub kind: u16,
    /// Parameters.
    pub params: Vec<String>,
}

/// A potion.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Potion {
    /// Potion id (equal to its item id).
    pub id: PotionId,
    /// Name.
    pub name: String,
    /// Level required.
    pub level: u16,
    /// Consumed on use.
    pub consumable: bool,
    /// Duration.
    pub duration: i32,
    /// Effects.
    pub effects: Vec<PotionEffect>,
}

/// One cell of a crafting grid.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Ingredient {
    /// Item.
    pub item: ItemId,
    /// Quantity.
    pub quantity: u32,
}

/// A crafting scheme.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Scheme {
    /// Scheme id.
    pub id: SchemeId,
    /// Name (the API's `comment` field).
    pub name: String,
    /// Crafting grid, row by row (`None` = empty cell).
    pub grid: Vec<Option<Ingredient>>,
    /// Item produced.
    pub result: ItemId,
    /// Quantity produced.
    pub quantity: u32,
}

/// A pomp (cosmetic option).
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Pomp {
    /// Pomp id.
    pub id: PompId,
    /// Name.
    pub name: String,
    /// Template.
    pub template: u16,
}

/// An alteration.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Alteration {
    /// Alteration id.
    pub id: AlterationId,
    /// Item id.
    pub item: ItemId,
    /// Name.
    pub name: String,
    /// Characteristic it alters.
    pub stat: Stat,
    /// Family.
    pub family: u8,
    /// Number (as published).
    pub number: i32,
}

/// A LeekScript constant.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Constant {
    /// Constant id.
    pub id: u16,
    /// Name (`"WEAPON_PISTOL"`).
    pub name: String,
    /// Value as published (decimal text, or `"Infinity"`, `"NaN"`…).
    pub value: String,
    /// Value type code.
    pub kind: u8,
    /// Documentation category.
    pub category: u8,
    /// Deprecated.
    pub deprecated: bool,
    /// Replacement constant id, if deprecated.
    pub replacement: Option<u16>,
    /// For JavaScript and Python AIs only: LeekScript does not have it.
    #[serde(default)]
    pub polyglot_only: bool,
}

impl Constant {
    /// The value as an integer, if it is one.
    pub fn as_i64(&self) -> Option<i64> {
        self.value.parse().ok()
    }

    /// The value as a number (integers, decimals, `Infinity`, `NaN`).
    pub fn as_f64(&self) -> Option<f64> {
        match self.value.as_str() {
            "Infinity" => Some(f64::INFINITY),
            "-Infinity" => Some(f64::NEG_INFINITY),
            "NaN" => Some(f64::NAN),
            text => text.parse().ok(),
        }
    }
}

/// An argument of a LeekScript function.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct FunctionArg {
    /// Name.
    pub name: String,
    /// Type code (as published).
    pub ty: String,
    /// Optional argument.
    pub optional: bool,
}

/// A LeekScript function, as documented by the site.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Function {
    /// Function id.
    pub id: u16,
    /// Name.
    pub name: String,
    /// Arguments.
    pub args: Vec<FunctionArg>,
    /// Name of the return value.
    pub return_name: String,
    /// Return type code.
    pub return_type: i32,
    /// Documented operation cost (`-1` when variable).
    pub operations: i64,
    /// Complexity id (see [`GameData::complexity_label`](crate::GameData::complexity_label)).
    pub complexity: i32,
    /// Documentation category.
    pub category: u8,
    /// Deprecated.
    pub deprecated: bool,
    /// Replacement function id, if deprecated.
    pub replacement: Option<u16>,
}

/// Raw JSON kept for tables this crate does not model yet.
pub(crate) type RawTable = Value;

impl Entry for Item {
    const KIND: &'static str = "item";
    fn id(&self) -> Id<Self> {
        self.id
    }
    fn name(&self) -> &str {
        &self.name
    }
}

impl Entry for Weapon {
    const KIND: &'static str = "weapon";
    fn id(&self) -> Id<Self> {
        self.id
    }
    fn name(&self) -> &str {
        &self.name
    }
}

impl Entry for Chip {
    const KIND: &'static str = "chip";
    fn id(&self) -> Id<Self> {
        self.id
    }
    fn name(&self) -> &str {
        &self.name
    }
}

impl Entry for SummonTemplate {
    const KIND: &'static str = "summon";
    fn id(&self) -> Id<Self> {
        self.id
    }
    fn name(&self) -> &str {
        &self.name
    }
}

impl Entry for Component {
    const KIND: &'static str = "component";
    fn id(&self) -> Id<Self> {
        self.id
    }
    fn name(&self) -> &str {
        &self.name
    }
}

impl Entry for Hat {
    const KIND: &'static str = "hat";
    fn id(&self) -> Id<Self> {
        self.id
    }
    fn name(&self) -> &str {
        &self.name
    }
}

impl Entry for Potion {
    const KIND: &'static str = "potion";
    fn id(&self) -> Id<Self> {
        self.id
    }
    fn name(&self) -> &str {
        &self.name
    }
}

impl Entry for Scheme {
    const KIND: &'static str = "scheme";
    fn id(&self) -> Id<Self> {
        self.id
    }
    fn name(&self) -> &str {
        &self.name
    }
}

impl Entry for Pomp {
    const KIND: &'static str = "pomp";
    fn id(&self) -> Id<Self> {
        self.id
    }
    fn name(&self) -> &str {
        &self.name
    }
}

impl Entry for Alteration {
    const KIND: &'static str = "alteration";
    fn id(&self) -> Id<Self> {
        self.id
    }
    fn name(&self) -> &str {
        &self.name
    }
}
