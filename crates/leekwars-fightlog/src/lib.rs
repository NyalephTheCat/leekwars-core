//! Leek Wars fight records and action logs.
//!
//! [`FightRecord`] is the typed form of a `fight/get` response: who fought, the report, and
//! [`FightData`] — the map, the entities and the [`Action`] log the official viewer replays.
//!
//! **Lossless**: every struct keeps unknown fields, and an action whose shape is not
//! recognised is kept verbatim as [`Action::Other`]. Parsing a record and serialising it again
//! gives back the same JSON value; [`compare::first_difference`] locates any discrepancy.
//!
//! With the `corpus` feature, [`corpus`] reads and writes fight corpora (monthly zstd
//! JSON-lines files).
//!
//! The crate is WASM-clean without the `corpus` feature. Unofficial: not affiliated with Leek
//! Wars.

mod action;
pub mod compare;
#[cfg(feature = "corpus")]
pub mod corpus;
mod record;

pub use action::{Action, ActionCode, DamageKind, EffectSource};
pub use leekwars_data::{EffectType, EntityType, FightContext, FightType, UseResult};
pub use record::{
    ComponentRef, Entity, Equipment, FarmerSummary, Farmers, FightData, FightMap, FightRecord,
    LeekSummary, Report, ReportLeek,
};

/// Fields a struct does not model, kept to make round-trips lossless.
pub type Extra = std::collections::BTreeMap<String, serde_json::Value>;
