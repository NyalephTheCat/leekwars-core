use std::cmp::Ordering;
use std::fmt;
use std::hash::{Hash, Hasher};
use std::marker::PhantomData;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::model::{
    Alteration, Chip, Component, Hat, Item, Pomp, Potion, Scheme, SummonTemplate, Weapon,
};

/// Official numeric id of an entry of type `T` (an item, a weapon, a chip…).
///
/// The type parameter keeps ids of different tables apart: a [`WeaponId`] cannot index the
/// chip table. The number is the one the site, fight logs and LeekScript use.
pub struct Id<T>(u16, PhantomData<fn() -> T>);

impl<T> Id<T> {
    /// Id from its official number.
    pub const fn new(raw: u16) -> Self {
        Id(raw, PhantomData)
    }

    /// The official number.
    pub const fn raw(self) -> u16 {
        self.0
    }

    /// The id as a table index.
    pub const fn index(self) -> usize {
        self.0 as usize
    }
}

/// Item id: the universal id of anything a farmer can own (weapons, chips, potions, hats,
/// components, resources…). LeekScript's `WEAPON_*` and `CHIP_*` constants are item ids.
pub type ItemId = Id<Item>;
/// Weapon id (`weapons` table). Distinct from the weapon's [`ItemId`].
pub type WeaponId = Id<Weapon>;
/// Chip id (`chips` table). Equal to the chip's [`ItemId`].
pub type ChipId = Id<Chip>;
/// Summon template id (`summon_templates` table).
pub type SummonId = Id<SummonTemplate>;
/// Component id (`components` table).
pub type ComponentId = Id<Component>;
/// Hat id (`hats` table).
pub type HatId = Id<Hat>;
/// Potion id (`potions` table). Equal to the potion's [`ItemId`].
pub type PotionId = Id<Potion>;
/// Crafting scheme id (`schemes` table).
pub type SchemeId = Id<Scheme>;
/// Pomp (cosmetic option) id (`pomps` table).
pub type PompId = Id<Pomp>;
/// Alteration id (`alterations.alterations` table).
pub type AlterationId = Id<Alteration>;

impl ChipId {
    /// The chip's item id (chips share their id with their item).
    pub const fn item(self) -> ItemId {
        Id::new(self.0)
    }
}

impl PotionId {
    /// The potion's item id (potions share their id with their item).
    pub const fn item(self) -> ItemId {
        Id::new(self.0)
    }
}

// Manual impls: derives would require `T` itself to implement these traits.

impl<T> Clone for Id<T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T> Copy for Id<T> {}

impl<T> PartialEq for Id<T> {
    fn eq(&self, other: &Self) -> bool {
        self.0 == other.0
    }
}

impl<T> Eq for Id<T> {}

impl<T> PartialOrd for Id<T> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl<T> Ord for Id<T> {
    fn cmp(&self, other: &Self) -> Ordering {
        self.0.cmp(&other.0)
    }
}

impl<T> Hash for Id<T> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.hash(state);
    }
}

impl<T> fmt::Debug for Id<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let type_name = std::any::type_name::<T>();
        let kind = type_name.rsplit("::").next().unwrap_or(type_name);
        write!(f, "{kind}#{}", self.0)
    }
}

impl<T> fmt::Display for Id<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.0, f)
    }
}

impl<T> Serialize for Id<T> {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        self.0.serialize(s)
    }
}

impl<'de, T> Deserialize<'de> for Id<T> {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        u16::deserialize(d).map(Id::new)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids() {
        let chip = ChipId::new(1);
        assert_eq!(chip.item(), ItemId::new(1));
        assert_eq!(format!("{chip:?} {chip}"), "Chip#1 1");
        assert_eq!(serde_json::to_string(&chip).unwrap(), "1");
        assert_eq!(serde_json::from_str::<WeaponId>("37").unwrap().raw(), 37);
    }
}
