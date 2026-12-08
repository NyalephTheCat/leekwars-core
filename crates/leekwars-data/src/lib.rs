//! Typed Leek Wars game data.
//!
//! The site publishes its game data (`data/get-all`): items, weapons, chips, summon templates,
//! components, hats, potions, crafting schemes, LeekScript constants and functions. This crate
//! turns such a snapshot into typed tables, and also holds the level and capital rules that the
//! snapshot does not contain.
//!
//! - [`GameData::from_json`] parses a `data/get-all` response.
//! - Tables are indexed by **official ids** ([`ItemId`], [`WeaponId`], [`ChipId`], …): the same
//!   numbers the site, fight logs and LeekScript use, stable across snapshots.
//! - [`rules`] covers level-dependent base stats and the capital cost of characteristics.
//! - [`codes`] are enums over the game's numeric codes (effect types, areas, launch types,
//!   use results…), generated from the snapshot's LeekScript constants.
//! - [`diff`] compares two raw snapshots table by table (game update review).
//! - With the `fs` feature, [`snapshot`] reads and writes versioned snapshot directories.
//!
//! The crate is WASM-clean without the `fs` feature.
//!
//! Unofficial: not affiliated with Leek Wars.

pub mod codes;
pub mod diff;
mod error;
mod game;
mod id;
mod model;
pub mod raw;
pub mod rules;
#[cfg(feature = "fs")]
pub mod snapshot;
mod stat;
mod table;

pub use codes::{
    Area, EffectModifiers, EffectTargets, EffectType, EntityState, EntityType, FightContext,
    FightType, LaunchType, MapTheme, UseResult,
};
pub use error::DataError;
pub use game::{DataVersion, GameData, UnknownField};
pub use id::{
    AlterationId, ChipId, ComponentId, HatId, Id, ItemId, PompId, PotionId, SchemeId, SummonId,
    WeaponId,
};
pub use model::{
    Alteration, Chip, Component, Constant, Effect, Function, FunctionArg, Hat, Ingredient, Item,
    ItemKind, Pomp, Potion, PotionEffect, Range, Scheme, SummonTemplate, Weapon,
};
pub use stat::{Stat, StatRange, Stats};
pub use table::{Entry, Table};
