//! Level and capital rules (not part of `data/get-all`).
//!
//! A leek's characteristics are its level's base values, plus what its capital buys, plus its
//! equipment. Capital buys characteristic points by tiers: the price and the number of points
//! per purchase depend on how many points of that characteristic were already bought.
//!
//! ```
//! use leekwars_data::rules::{self, Allocation};
//! use leekwars_data::Stat;
//!
//! assert_eq!(rules::total_capital(301), Some(1780));
//! let mut alloc = Allocation::default();
//! alloc[Stat::Strength] = 300; // 100 capital buy 200 points (2 per capital), then 1:1
//! let bought = alloc.bonuses();
//! assert_eq!(bought.stats[Stat::Strength], 400);
//! ```

use std::ops::{Index, IndexMut};

use crate::stat::{Stat, Stats};

/// Highest leek level.
pub const MAX_LEVEL: u16 = 301;

/// Total capital of a leek at `level` (1 to [`MAX_LEVEL`]).
pub fn total_capital(level: u16) -> Option<u32> {
    if !(1..=MAX_LEVEL).contains(&level) {
        return None;
    }
    let level = u32::from(level);
    let mut capital = 50 + (level - 1) * 5 + (level / 100) * 45;
    if level == u32::from(MAX_LEVEL) {
        capital += 95;
    }
    Some(capital)
}

/// Characteristics of a leek at `level` before capital and equipment.
pub fn base_stats(level: u16) -> Option<Stats> {
    if !(1..=MAX_LEVEL).contains(&level) {
        return None;
    }
    let mut stats = Stats::ZERO;
    stats[Stat::Life] = 100 + (i32::from(level) - 1) * 3;
    stats[Stat::Frequency] = 100;
    stats[Stat::Cores] = 1;
    stats[Stat::Ram] = 6;
    stats[Stat::Tp] = 10;
    stats[Stat::Mp] = 3;
    Some(stats)
}

/// One price tier: once `from` points have been bought, each purchase costs `capital` and
/// gives `points`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Tier {
    /// Points already bought from which this tier applies.
    pub from: u32,
    /// Capital per purchase.
    pub capital: u32,
    /// Points per purchase.
    pub points: u32,
}

const fn tier(from: u32, capital: u32, points: u32) -> Tier {
    Tier {
        from,
        capital,
        points,
    }
}

const LIFE: &[Tier] = &[tier(0, 1, 4), tier(1000, 1, 3), tier(2000, 1, 2)];
const PRIMARY: &[Tier] = &[
    tier(0, 1, 2),
    tier(200, 1, 1),
    tier(400, 2, 1),
    tier(600, 3, 1),
];
const FREQUENCY: &[Tier] = &[tier(0, 1, 1)];
/// Cores and RAM: 20, 30, …, 100 capital per point.
const CORES_RAM: &[Tier] = &[
    tier(0, 20, 1),
    tier(1, 30, 1),
    tier(2, 40, 1),
    tier(3, 50, 1),
    tier(4, 60, 1),
    tier(5, 70, 1),
    tier(6, 80, 1),
    tier(7, 90, 1),
    tier(8, 100, 1),
];
/// Turn points: 30, 35, …, 100 capital per point.
const TP: &[Tier] = &[
    tier(0, 30, 1),
    tier(1, 35, 1),
    tier(2, 40, 1),
    tier(3, 45, 1),
    tier(4, 50, 1),
    tier(5, 55, 1),
    tier(6, 60, 1),
    tier(7, 65, 1),
    tier(8, 70, 1),
    tier(9, 75, 1),
    tier(10, 80, 1),
    tier(11, 85, 1),
    tier(12, 90, 1),
    tier(13, 95, 1),
    tier(14, 100, 1),
];
/// Movement points: 20, 40, …, 180 capital per point.
const MP: &[Tier] = &[
    tier(0, 20, 1),
    tier(1, 40, 1),
    tier(2, 60, 1),
    tier(3, 80, 1),
    tier(4, 100, 1),
    tier(5, 120, 1),
    tier(6, 140, 1),
    tier(7, 160, 1),
    tier(8, 180, 1),
];

/// Price tiers of a characteristic, in increasing `from` order. The last tier applies forever.
pub const fn tiers(stat: Stat) -> &'static [Tier] {
    match stat {
        Stat::Life => LIFE,
        Stat::Strength
        | Stat::Wisdom
        | Stat::Agility
        | Stat::Resistance
        | Stat::Science
        | Stat::Magic => PRIMARY,
        Stat::Frequency => FREQUENCY,
        Stat::Cores | Stat::Ram => CORES_RAM,
        Stat::Tp => TP,
        Stat::Mp => MP,
    }
}

fn tier_at(tiers: &[Tier], bought: u32) -> Tier {
    tiers
        .iter()
        .rev()
        .find(|t| t.from <= bought)
        .copied()
        .unwrap_or(tiers[0])
}

/// What an amount of capital buys in one characteristic.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Purchase {
    /// Points bought.
    pub points: u32,
    /// Capital spent (≤ the amount given; the rest cannot buy anything).
    pub spent: u32,
}

/// Spends up to `capital` on `stat`, buying greedily tier by tier.
pub fn buy(stat: Stat, capital: u32) -> Purchase {
    let tiers = tiers(stat);
    let (mut points, mut spent) = (0u32, 0u32);
    loop {
        let t = tier_at(tiers, points);
        // Whole purchases left in this tier before the next tier starts.
        let next_from = tiers.iter().find(|n| n.from > points).map(|n| n.from);
        let affordable = (capital - spent) / t.capital;
        if affordable == 0 {
            break;
        }
        let purchases = match next_from {
            Some(from) => affordable.min((from - points).div_ceil(t.points)),
            None => affordable,
        };
        points += purchases * t.points;
        spent += purchases * t.capital;
    }
    Purchase { points, spent }
}

/// Capital needed to buy exactly `points` of `stat`, or `None` if purchases cannot land on
/// that exact number (e.g. 5 life points, since life comes by 4 at first).
pub fn cost(stat: Stat, points: u32) -> Option<u32> {
    let tiers = tiers(stat);
    let (mut bought, mut capital) = (0u32, 0u32);
    while bought < points {
        let t = tier_at(tiers, bought);
        bought += t.points;
        capital += t.capital;
    }
    (bought == points).then_some(capital)
}

/// Capital assigned to each characteristic.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub struct Allocation(pub [u32; Stat::COUNT]);

/// Result of [`Allocation::bonuses`].
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Bonuses {
    /// Points bought per characteristic.
    pub stats: Stats,
    /// Capital spent in total.
    pub spent: u32,
    /// Capital assigned but unable to buy anything (rounding at tier prices).
    pub wasted: u32,
}

impl Allocation {
    /// Total capital assigned.
    pub fn total(&self) -> u32 {
        self.0.iter().sum()
    }

    /// Points each characteristic's capital buys.
    pub fn bonuses(&self) -> Bonuses {
        let mut stats = Stats::ZERO;
        let mut spent = 0;
        for stat in Stat::ALL {
            let purchase = buy(stat, self[stat]);
            stats[stat] = i32::try_from(purchase.points).unwrap_or(i32::MAX);
            spent += purchase.spent;
        }
        Bonuses {
            stats,
            spent,
            wasted: self.total() - spent,
        }
    }

    /// Characteristics of a leek at `level` with this allocation (before equipment), or
    /// `None` if the level is invalid or the allocation exceeds the level's capital.
    pub fn stats_at(&self, level: u16) -> Option<Stats> {
        if self.total() > total_capital(level)? {
            return None;
        }
        Some(base_stats(level)? + self.bonuses().stats)
    }
}

impl Index<Stat> for Allocation {
    type Output = u32;
    fn index(&self, stat: Stat) -> &u32 {
        &self.0[stat as usize]
    }
}

impl IndexMut<Stat> for Allocation {
    fn index_mut(&mut self, stat: Stat) -> &mut u32 {
        &mut self.0[stat as usize]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn capital_by_level() {
        assert_eq!(total_capital(0), None);
        assert_eq!(total_capital(1), Some(50));
        assert_eq!(total_capital(2), Some(55));
        assert_eq!(total_capital(99), Some(540));
        assert_eq!(total_capital(100), Some(590));
        assert_eq!(total_capital(300), Some(1680));
        assert_eq!(total_capital(301), Some(1780));
        assert_eq!(total_capital(302), None);
    }

    #[test]
    fn base_values() {
        let s = base_stats(301).unwrap();
        assert_eq!(s[Stat::Life], 1000);
        assert_eq!((s[Stat::Tp], s[Stat::Mp]), (10, 3));
        assert_eq!(s[Stat::Strength], 0);
    }

    #[test]
    fn primary_tiers() {
        // 100 capital → 200 points; then 1:1 to 400; then 2 per point; then 3 per point.
        assert_eq!(
            buy(Stat::Strength, 100),
            Purchase {
                points: 200,
                spent: 100
            }
        );
        assert_eq!(
            buy(Stat::Strength, 300),
            Purchase {
                points: 400,
                spent: 300
            }
        );
        assert_eq!(
            buy(Stat::Strength, 701),
            Purchase {
                points: 600,
                spent: 700
            }
        );
        assert_eq!(
            buy(Stat::Strength, 703),
            Purchase {
                points: 601,
                spent: 703
            }
        );
        assert_eq!(cost(Stat::Strength, 600), Some(700));
        assert_eq!(cost(Stat::Strength, 1), None);
    }

    #[test]
    fn life_tiers() {
        assert_eq!(
            buy(Stat::Life, 250),
            Purchase {
                points: 1000,
                spent: 250
            }
        );
        assert_eq!(
            buy(Stat::Life, 251),
            Purchase {
                points: 1003,
                spent: 251
            }
        );
        assert_eq!(cost(Stat::Life, 5), None);
        // 1000 at 4, then 3 per capital: 1000 + 3*334 = 2002 (crosses 2000 mid-purchase).
        assert_eq!(buy(Stat::Life, 584).points, 2002);
        assert_eq!(buy(Stat::Life, 585).points, 2004);
    }

    #[test]
    fn point_stats() {
        assert_eq!(cost(Stat::Tp, 1), Some(30));
        assert_eq!(cost(Stat::Tp, 2), Some(65));
        assert_eq!(cost(Stat::Mp, 3), Some(120));
        assert_eq!(
            cost(Stat::Cores, 10),
            Some(20 + 30 + 40 + 50 + 60 + 70 + 80 + 90 + 100 + 100)
        );
        assert_eq!(
            buy(Stat::Mp, 119),
            Purchase {
                points: 2,
                spent: 60
            }
        );
    }

    #[test]
    fn buy_and_cost_agree() {
        for stat in Stat::ALL {
            for capital in 0..2000 {
                let p = buy(stat, capital);
                assert_eq!(cost(stat, p.points), Some(p.spent), "{stat} {capital}");
            }
        }
    }

    #[test]
    fn allocation() {
        let mut a = Allocation::default();
        a[Stat::Tp] = 65;
        a[Stat::Life] = 10;
        a[Stat::Mp] = 30;
        let b = a.bonuses();
        assert_eq!(b.stats[Stat::Tp], 2);
        assert_eq!(b.stats[Stat::Life], 40);
        assert_eq!(b.stats[Stat::Mp], 1);
        assert_eq!((b.spent, b.wasted), (95, 10));
        assert_eq!(a.stats_at(10), None, "105 capital > 95 at level 10");
        let s = a.stats_at(30).unwrap();
        assert_eq!(s[Stat::Tp], 12);
        a[Stat::Frequency] = 1000;
        assert_eq!(a.stats_at(30), None);
    }
}
