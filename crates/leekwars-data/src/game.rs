use std::collections::{BTreeMap, BTreeSet, HashMap};

use serde_json::Value;

use crate::codes::{Area, EffectModifiers, EffectTargets, EffectType, EntityState, LaunchType};
use crate::error::DataError;
use crate::id::{Id, ItemId, WeaponId};
use crate::model::{
    Alteration, Chip, Component, Constant, Effect, Function, FunctionArg, Hat, Ingredient, Item,
    ItemKind, Pomp, Potion, PotionEffect, Range, RawTable, Scheme, SummonTemplate, Weapon,
};
use crate::raw::{self, Extra};
use crate::stat::{Stat, StatRange};
use crate::table::{Entry, Table};

/// Identity of a game data snapshot.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DataVersion {
    /// The API's `master_version` (changes whenever any table changes).
    pub master_version: String,
    /// The API's content hash of each table.
    pub table_hashes: BTreeMap<String, String>,
}

/// A field present in the snapshot that this crate does not model (a game update?).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct UnknownField {
    /// Where it was found (`"weapons"`, `"weapons.effects"`, `"data"` for whole tables…).
    pub table: String,
    /// The field name.
    pub field: String,
}

/// Typed game data from one `data/get-all` snapshot.
#[derive(Clone, Debug)]
pub struct GameData {
    /// Snapshot identity.
    pub version: DataVersion,
    /// Item catalogue.
    pub items: Table<Item>,
    /// Weapons.
    pub weapons: Table<Weapon>,
    /// Chips.
    pub chips: Table<Chip>,
    /// Summon templates.
    pub summons: Table<SummonTemplate>,
    /// Components.
    pub components: Table<Component>,
    /// Hats.
    pub hats: Table<Hat>,
    /// Potions.
    pub potions: Table<Potion>,
    /// Crafting schemes.
    pub schemes: Table<Scheme>,
    /// Pomps.
    pub pomps: Table<Pomp>,
    /// Alterations.
    pub alterations: Table<Alteration>,
    /// LeekScript constants, in API order.
    pub constants: Vec<Constant>,
    /// LeekScript functions, in API order.
    pub functions: Vec<Function>,
    /// Parts of the snapshot not modelled yet, kept as raw JSON: `trophies`,
    /// `trophy_categories`, `alteration_rules` (everything in `alterations` except the
    /// entries), and any unknown table.
    pub other: BTreeMap<String, RawTable>,
    complexities: BTreeMap<i32, String>,
    constant_by_name: HashMap<String, usize>,
    weapon_by_item: HashMap<ItemId, WeaponId>,
    unknown: BTreeSet<UnknownField>,
}

impl GameData {
    /// Parses a `data/get-all` response.
    pub fn from_json(bytes: &[u8]) -> Result<Self, DataError> {
        let raw: raw::GetAll = serde_json::from_slice(bytes)?;
        Self::from_raw(raw)
    }

    /// Builds the typed model from the raw response.
    pub fn from_raw(raw: raw::GetAll) -> Result<Self, DataError> {
        let mut cx = Cx::default();
        cx.extra("response", &raw.extra);
        let t = raw.data;
        cx.extra("data", &t.extra);

        let items = cx.table("items", t.items, |cx, r| {
            cx.extra("items", &r.extra);
            Ok(Item {
                id: Id::new(r.id),
                name: r.name,
                kind: ItemKind::from_code(r.kind),
                level: r.level,
                price: r.price,
                crystals: r.crystals,
                rarity: r.rarity,
                buyable: r.buyable,
                buyable_crystals: r.buyable_crystals,
                sellable: r.sellable,
                market: r.market,
                public: r.public,
                singleton: r.singleton,
                trophy: r.trophy,
                params: r.params,
            })
        })?;

        let weapons = cx.table("weapons", t.weapons, |cx, r| {
            cx.extra("weapons", &r.extra);
            Ok(Weapon {
                id: Id::new(r.id),
                item: Id::new(r.item),
                name: r.name,
                level: r.level,
                cost: r.cost,
                range: Range {
                    min: r.min_range,
                    max: r.max_range,
                },
                launch_type: LaunchType::from(i64::from(r.launch_type)),
                area: Area::from(i64::from(r.area)),
                los: r.los,
                max_uses: max_uses(r.max_uses),
                effects: cx.effects("weapons.effects", r.effects),
                passive_effects: cx.effects("weapons.passive_effects", r.passive_effects),
                forgotten: r.forgotten,
                template: r.template,
            })
        })?;

        let chips = cx.table("chips", t.chips, |cx, r| {
            cx.extra("chips", &r.extra);
            Ok(Chip {
                id: Id::new(r.id),
                name: r.name,
                level: r.level,
                cost: r.cost,
                range: Range {
                    min: r.min_range,
                    max: r.max_range,
                },
                launch_type: LaunchType::from(i64::from(r.launch_type)),
                area: Area::from(i64::from(r.area)),
                los: r.los,
                max_uses: max_uses(r.max_uses),
                cooldown: r.cooldown,
                initial_cooldown: r.initial_cooldown,
                team_cooldown: r.team_cooldown,
                effects: cx.effects("chips.effects", r.effects),
                category: r.kind,
                template: r.template,
            })
        })?;

        let summons = cx.table("summon_templates", t.summon_templates, |cx, r| {
            cx.extra("summon_templates", &r.extra);
            let mut stats = StatRange::default();
            for (name, [min, max]) in &r.characteristics {
                let stat = parse_stat(name, || format!("summon template {}", r.name))?;
                stats.min[stat] = *min;
                stats.max[stat] = *max;
            }
            Ok(SummonTemplate {
                id: Id::new(r.id),
                name: r.name,
                stats,
                chips: r.chips.into_iter().map(Id::new).collect(),
                states: r
                    .states
                    .into_iter()
                    .map(|state| EntityState::from(i64::from(state)))
                    .collect(),
                zone: r.zone,
            })
        })?;

        let components = cx.table("components", t.components, |cx, r| {
            cx.extra("components", &r.extra);
            let stats = r
                .stats
                .iter()
                .map(|(name, value)| {
                    Ok((
                        parse_stat(name, || format!("component {}", r.name))?,
                        *value,
                    ))
                })
                .collect::<Result<_, DataError>>()?;
            Ok(Component {
                id: Id::new(r.id),
                item: Id::new(r.template),
                name: r.name,
                stats,
                capacity: r.capacity,
            })
        })?;

        let hats = cx.table("hats", t.hats, |cx, r| {
            cx.extra("hats", &r.extra);
            Ok(Hat {
                id: Id::new(r.id),
                item: Id::new(r.item),
                name: r.name,
                level: r.level,
                width: r.width,
                height: r.height,
                crop: r.crop,
            })
        })?;

        let potions = cx.table("potions", t.potions, |cx, r| {
            cx.extra("potions", &r.extra);
            let effects = r
                .effects
                .into_iter()
                .map(|e| {
                    cx.extra("potions.effects", &e.extra);
                    PotionEffect {
                        kind: e.kind,
                        params: e.params,
                    }
                })
                .collect();
            Ok(Potion {
                id: Id::new(r.id),
                name: r.name,
                level: r.level,
                consumable: r.consumable,
                duration: r.duration,
                effects,
            })
        })?;

        let schemes = cx.table("schemes", t.schemes, |cx, r| {
            cx.extra("schemes", &r.extra);
            Ok(Scheme {
                id: Id::new(r.id),
                name: r.comment,
                grid: r
                    .items
                    .into_iter()
                    .map(|cell| {
                        cell.map(|(item, quantity)| Ingredient {
                            item: Id::new(item),
                            quantity,
                        })
                    })
                    .collect(),
                result: Id::new(r.result),
                quantity: r.quantity,
            })
        })?;

        let pomps = cx.table("pomps", t.pomps, |cx, r| {
            cx.extra("pomps", &r.extra);
            Ok(Pomp {
                id: Id::new(r.id),
                name: r.name,
                template: r.template,
            })
        })?;

        let alt = t.alterations;
        cx.extra("alterations", &alt.extra);
        let alterations = cx.table("alterations.alterations", alt.alterations, |cx, r| {
            cx.extra("alterations.alterations", &r.extra);
            Ok(Alteration {
                id: Id::new(r.id),
                item: Id::new(r.template),
                stat: parse_stat(&r.carac, || format!("alteration {}", r.name))?,
                name: r.name,
                family: r.family,
                number: r.number,
            })
        })?;
        let mut alteration_rules = serde_json::Map::new();
        alteration_rules.insert(
            "component_families".into(),
            serde_json::to_value(alt.component_families)?,
        );
        alteration_rules.insert("efficiency".into(), alt.efficiency);
        alteration_rules.insert("gains".into(), alt.gains);
        alteration_rules.insert("max_items".into(), alt.max_items);
        alteration_rules.insert("weights".into(), alt.weights);
        alteration_rules.insert("well_coefficient".into(), alt.well_coefficient);
        alteration_rules.extend(alt.extra);

        // Template tables only duplicate links already present in the main tables; check them.
        for (key, template) in &t.chip_templates {
            cx.extra("chip_templates", &template.extra);
            cx.check_key("chip_templates", key, template.id)?;
        }
        for (key, template) in &t.hat_templates {
            cx.extra("hat_templates", &template.extra);
            cx.check_key("hat_templates", key, template.id)?;
        }

        let constants: Vec<Constant> = t
            .constants
            .into_iter()
            .map(|c| {
                cx.extra("constants", &c.extra);
                Constant {
                    id: c.id,
                    name: c.name,
                    value: c.value,
                    kind: c.kind,
                    category: c.category,
                    deprecated: c.deprecated,
                    replacement: c.replacement,
                    polyglot_only: c.polyglot_only,
                }
            })
            .collect();

        let functions = t
            .functions
            .into_iter()
            .map(|f| {
                cx.extra("functions", &f.extra);
                let args = f
                    .arguments_names
                    .into_iter()
                    .enumerate()
                    .map(|(i, name)| FunctionArg {
                        name,
                        ty: f.arguments_types.get(i).cloned().unwrap_or_default(),
                        optional: f.optional.get(i).copied().unwrap_or(false),
                    })
                    .collect();
                Function {
                    id: f.id,
                    name: f.name,
                    args,
                    return_name: f.return_name,
                    return_type: f.return_type,
                    operations: f.operations,
                    complexity: f.complexity,
                    category: f.category,
                    deprecated: f.deprecated,
                    replacement: f.replacement,
                }
            })
            .collect();

        let complexities = t
            .complexities
            .into_iter()
            .map(|(key, label)| {
                key.parse()
                    .map(|id| (id, label))
                    .map_err(|_| DataError::InvalidKey {
                        table: "complexities",
                        key,
                    })
            })
            .collect::<Result<_, _>>()?;

        let mut other = BTreeMap::new();
        other.insert("trophies".to_owned(), Value::Array(t.trophies));
        other.insert(
            "trophy_categories".to_owned(),
            Value::Array(t.trophy_categories),
        );
        other.insert(
            "alteration_rules".to_owned(),
            Value::Object(alteration_rules),
        );
        other.extend(t.extra);

        let constant_by_name = constants
            .iter()
            .enumerate()
            .map(|(i, c)| (c.name.clone(), i))
            .collect();
        let weapon_by_item = weapons.iter().map(|w| (w.item, w.id)).collect();

        Ok(GameData {
            version: DataVersion {
                master_version: raw.master_version,
                table_hashes: raw.hashes,
            },
            items,
            weapons,
            chips,
            summons,
            components,
            hats,
            potions,
            schemes,
            pomps,
            alterations,
            constants,
            functions,
            other,
            complexities,
            constant_by_name,
            weapon_by_item,
            unknown: cx.unknown,
        })
    }

    /// The weapon whose item id is `item` (LeekScript's `WEAPON_*` values are item ids).
    pub fn weapon_by_item(&self, item: ItemId) -> Option<&Weapon> {
        self.weapon_by_item
            .get(&item)
            .and_then(|&id| self.weapons.get(id))
    }

    /// The LeekScript constant with this name.
    pub fn constant(&self, name: &str) -> Option<&Constant> {
        self.constant_by_name.get(name).map(|&i| &self.constants[i])
    }

    /// Label of a function complexity id (`"O(1)"`, …).
    pub fn complexity_label(&self, complexity: i32) -> Option<&str> {
        self.complexities.get(&complexity).map(String::as_str)
    }

    /// Fields and tables present in the snapshot but not modelled by this crate. Empty for a
    /// snapshot whose shape is fully known; a non-empty list after a game update says what to
    /// look at.
    pub fn unknown_fields(&self) -> impl Iterator<Item = &UnknownField> + '_ {
        self.unknown.iter()
    }
}

fn max_uses(raw: i16) -> Option<u8> {
    u8::try_from(raw).ok().filter(|&uses| uses > 0)
}

fn parse_stat(name: &str, context: impl FnOnce() -> String) -> Result<Stat, DataError> {
    name.parse().map_err(|_| DataError::UnknownStat {
        context: context(),
        name: name.to_owned(),
    })
}

/// Conversion context: collects unknown fields.
#[derive(Default)]
struct Cx {
    unknown: BTreeSet<UnknownField>,
}

impl Cx {
    fn extra(&mut self, table: &str, extra: &Extra) {
        for field in extra.keys() {
            self.unknown.insert(UnknownField {
                table: table.to_owned(),
                field: field.clone(),
            });
        }
    }

    fn check_key(&self, table: &'static str, key: &str, id: u16) -> Result<(), DataError> {
        match key.parse::<u16>() {
            Ok(parsed) if parsed == id => Ok(()),
            Ok(_) => Err(DataError::KeyMismatch {
                table,
                key: key.to_owned(),
                id: u32::from(id),
            }),
            Err(_) => Err(DataError::InvalidKey {
                table,
                key: key.to_owned(),
            }),
        }
    }

    fn effects(&mut self, table: &str, effects: Vec<raw::Effect>) -> Vec<Effect> {
        effects
            .into_iter()
            .map(|e| {
                self.extra(table, &e.extra);
                Effect {
                    // The effect type is the API's `id`; its `type` is something else.
                    kind: EffectType::from(i64::from(e.id)),
                    category: e.kind,
                    value1: e.value1,
                    value2: e.value2,
                    turns: e.turns,
                    targets: EffectTargets::from_bits_retain(e.targets),
                    modifiers: EffectModifiers::from_bits_retain(e.modifiers),
                }
            })
            .collect()
    }

    /// Converts a string-keyed raw table, checking that every key matches its entry's id.
    fn table<R, V: Entry>(
        &mut self,
        name: &'static str,
        raw: BTreeMap<String, R>,
        mut convert: impl FnMut(&mut Self, R) -> Result<V, DataError>,
    ) -> Result<Table<V>, DataError> {
        let mut entries = Vec::with_capacity(raw.len());
        for (key, value) in raw {
            let entry = convert(self, value)?;
            let id = entry.id().index();
            if key.parse::<usize>().ok() != Some(id) {
                return Err(DataError::KeyMismatch {
                    table: name,
                    key,
                    id: u32::try_from(id).unwrap_or(u32::MAX),
                });
            }
            entries.push(entry);
        }
        Ok(Table::from_entries(entries))
    }
}
