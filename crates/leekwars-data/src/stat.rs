use std::fmt;
use std::ops::{Index, IndexMut};
use std::str::FromStr;

use serde::{Deserialize, Serialize};

/// A characteristic of a leek or summon.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Stat {
    /// Life points.
    Life,
    /// Strength (weapon and chip damage).
    Strength,
    /// Wisdom (heals, critical chance).
    Wisdom,
    /// Agility (critical chance, damage return).
    Agility,
    /// Resistance (shields).
    Resistance,
    /// Science (buffs, poisons).
    Science,
    /// Magic (poisons, debuffs).
    Magic,
    /// Frequency (turn order).
    Frequency,
    /// Cores (operation budget).
    Cores,
    /// RAM (memory budget).
    Ram,
    /// Turn points.
    Tp,
    /// Movement points.
    Mp,
}

impl Stat {
    /// Number of characteristics.
    pub const COUNT: usize = 12;

    /// Every characteristic, in declaration order.
    pub const ALL: [Stat; Stat::COUNT] = [
        Stat::Life,
        Stat::Strength,
        Stat::Wisdom,
        Stat::Agility,
        Stat::Resistance,
        Stat::Science,
        Stat::Magic,
        Stat::Frequency,
        Stat::Cores,
        Stat::Ram,
        Stat::Tp,
        Stat::Mp,
    ];

    /// Name used by the API (`"life"`, `"tp"`, …).
    pub const fn api_name(self) -> &'static str {
        match self {
            Stat::Life => "life",
            Stat::Strength => "strength",
            Stat::Wisdom => "wisdom",
            Stat::Agility => "agility",
            Stat::Resistance => "resistance",
            Stat::Science => "science",
            Stat::Magic => "magic",
            Stat::Frequency => "frequency",
            Stat::Cores => "cores",
            Stat::Ram => "ram",
            Stat::Tp => "tp",
            Stat::Mp => "mp",
        }
    }

    const fn index(self) -> usize {
        self as usize
    }
}

impl fmt::Display for Stat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.api_name())
    }
}

/// Error returned when parsing an unknown characteristic name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnknownStat(pub String);

impl FromStr for Stat {
    type Err = UnknownStat;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Stat::ALL
            .into_iter()
            .find(|stat| stat.api_name() == s)
            .ok_or_else(|| UnknownStat(s.to_owned()))
    }
}

/// One value per characteristic.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default, Serialize, Deserialize)]
pub struct Stats(pub [i32; Stat::COUNT]);

impl Stats {
    /// All characteristics at zero.
    pub const ZERO: Stats = Stats([0; Stat::COUNT]);

    /// Iterates over `(characteristic, value)` pairs.
    pub fn iter(&self) -> impl Iterator<Item = (Stat, i32)> + '_ {
        Stat::ALL.into_iter().map(|stat| (stat, self[stat]))
    }
}

impl Index<Stat> for Stats {
    type Output = i32;
    fn index(&self, stat: Stat) -> &i32 {
        &self.0[stat.index()]
    }
}

impl IndexMut<Stat> for Stats {
    fn index_mut(&mut self, stat: Stat) -> &mut i32 {
        &mut self.0[stat.index()]
    }
}

impl std::ops::Add for Stats {
    type Output = Stats;
    fn add(mut self, rhs: Stats) -> Stats {
        for stat in Stat::ALL {
            self[stat] += rhs[stat];
        }
        self
    }
}

/// An inclusive range of values for each characteristic (summon templates scale between
/// `min` and `max` with the summoner's level).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default, Serialize, Deserialize)]
pub struct StatRange {
    /// Values at the low end.
    pub min: Stats,
    /// Values at the high end.
    pub max: Stats,
}
