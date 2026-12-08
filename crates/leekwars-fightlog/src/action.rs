//! The action log: one JSON array per action, `[code, args…]`.

use leekwars_data::{EffectType, UseResult};
use num_enum::{FromPrimitive, IntoPrimitive};
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use serde_json::Value;

/// Action codes of the log (first element of each entry).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, FromPrimitive, IntoPrimitive)]
#[repr(i64)]
pub enum ActionCode {
    /// The fight starts.
    StartFight = 0,
    /// An entity dies.
    PlayerDead = 5,
    /// A new turn starts.
    NewTurn = 6,
    /// An entity starts playing (`LEEK_TURN`).
    EntityTurn = 7,
    /// An entity ends its turn.
    EndTurn = 8,
    /// A summon appears.
    Summon = 9,
    /// An entity moves.
    Move = 10,
    /// An entity kills another.
    Kill = 11,
    /// A chip is used.
    UseChip = 12,
    /// A weapon is equipped.
    SetWeapon = 13,
    /// An effect stacks.
    StackEffect = 14,
    /// A chest is opened.
    OpenChest = 15,
    /// A weapon is used.
    UseWeapon = 16,
    /// A plant wakes up.
    PlantAwake = 17,
    /// A plant falls asleep.
    PlantAsleep = 18,
    /// Turn points lost.
    TpLost = 100,
    /// Direct damage.
    LifeLost = 101,
    /// Movement points lost.
    MpLost = 102,
    /// Heal.
    Care = 103,
    /// Vitality boost.
    BoostVitality = 104,
    /// Resurrection.
    Resurrection = 105,
    /// Nova damage.
    NovaDamage = 107,
    /// Damage return.
    DamageReturn = 108,
    /// Life damage.
    LifeDamage = 109,
    /// Poison damage.
    PoisonDamage = 110,
    /// Aftereffect damage.
    Aftereffect = 111,
    /// Nova vitality.
    NovaVitality = 112,
    /// The lama.
    Lama = 201,
    /// An entity speaks.
    Say = 203,
    /// A cell is highlighted.
    ShowCell = 205,
    /// A weapon adds an effect.
    AddWeaponEffect = 301,
    /// A chip adds an effect.
    AddChipEffect = 302,
    /// An effect ends.
    RemoveEffect = 303,
    /// An effect value changes.
    UpdateEffect = 304,
    /// A stacked effect is added.
    AddStackedEffect = 305,
    /// Effects are reduced.
    ReduceEffects = 306,
    /// Poisons are removed.
    RemovePoisons = 307,
    /// Shackles are removed.
    RemoveShackles = 308,
    /// An effect duration changes.
    UpdateEffectTurns = 309,
    /// An AI bug.
    Bug = 1002,
    /// A code this crate does not know.
    #[num_enum(catch_all)]
    Other(i64),
}

/// What added an effect.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum EffectSource {
    /// A weapon (`item` is the weapon's item id).
    Weapon,
    /// A chip (`item` is the chip id).
    Chip,
    /// A stacked effect added onto an existing one.
    Stacked,
}

/// One action of the log.
///
/// Entities are fight entity ids (the `id` of [`Entity`](crate::Entity); `FightData::leeks`
/// is in play order, not id order), cells are map cell numbers. Fields marked *unconfirmed* have a stable position in the log
/// but their meaning is inferred, not documented.
#[derive(Clone, PartialEq, Debug)]
pub enum Action {
    /// The fight starts.
    StartFight,
    /// An entity dies.
    PlayerDead {
        /// The dead entity.
        entity: i32,
        /// Present in some fights; *unconfirmed*: the entity credited with the kill.
        killer: Option<i32>,
    },
    /// A new turn starts.
    NewTurn {
        /// Turn number (from 1).
        turn: i32,
    },
    /// An entity starts playing.
    EntityTurn {
        /// The entity.
        entity: i32,
    },
    /// An entity ends its turn.
    EndTurn {
        /// The entity.
        entity: i32,
        /// The entity's current turn points (its full TP with buffs, not the TP left).
        tp: i32,
        /// The entity's current movement points (full MP with buffs, not the MP left).
        mp: i32,
    },
    /// An entity summons another.
    Summon {
        /// The summoner.
        caster: i32,
        /// The new entity.
        summon: i32,
        /// Cell of the summon.
        cell: i32,
        /// Outcome.
        result: UseResult,
    },
    /// An entity moves.
    Move {
        /// The entity.
        entity: i32,
        /// Destination cell.
        to: i32,
        /// Cells walked through, destination included.
        path: Vec<i32>,
    },
    /// An entity is killed. The official generator writes the victim in both fields (the
    /// killer is not recorded).
    Kill {
        /// Victim (the generator writes the victim here too).
        caster: i32,
        /// Victim.
        target: i32,
    },
    /// The current entity uses a chip.
    UseChip {
        /// The chip's template (`Chip::template`), not its id.
        chip: i32,
        /// Target cell.
        cell: i32,
        /// Outcome (success, critical…).
        result: UseResult,
    },
    /// The current entity equips a weapon.
    SetWeapon {
        /// The weapon's template (`Weapon::template`), not its item id.
        weapon: i32,
    },
    /// An effect stacks onto an existing one.
    StackEffect {
        /// Effect instance id.
        effect: i32,
        /// Value added.
        value: i64,
    },
    /// A chest is opened.
    OpenChest {
        /// *Unconfirmed*: the entity that opened it.
        entity: i32,
        /// *Unconfirmed*: the chest entity.
        chest: i32,
        /// Loot, as published (item id → quantity).
        loot: Value,
    },
    /// The current entity uses its weapon.
    UseWeapon {
        /// Target cell.
        cell: i32,
        /// Outcome (success, critical…).
        result: UseResult,
    },
    /// A plant wakes up and plays.
    PlantAwake {
        /// The plant.
        plant: i32,
        /// *Unconfirmed* second value.
        arg: i32,
        /// Turn points of the plant.
        tp: i32,
    },
    /// A plant goes back to sleep.
    PlantAsleep {
        /// The plant.
        plant: i32,
    },
    /// Turn points lost.
    TpLost {
        /// The entity.
        entity: i32,
        /// Amount.
        amount: i64,
    },
    /// Movement points lost.
    MpLost {
        /// The entity.
        entity: i32,
        /// Amount.
        amount: i64,
    },
    /// Life lost to direct damage, damage return, poison, life damage or an aftereffect.
    Damage {
        /// Kind of damage (the action code).
        kind: DamageKind,
        /// The entity hurt.
        entity: i32,
        /// Life lost.
        amount: i64,
        /// Maximum life lost (erosion).
        erosion: i64,
    },
    /// Maximum life lost (nova damage).
    NovaDamage {
        /// The entity.
        entity: i32,
        /// Amount.
        amount: i64,
        /// *Unconfirmed* third value.
        erosion: i64,
    },
    /// Life healed.
    Care {
        /// The entity.
        entity: i32,
        /// Amount.
        amount: i64,
    },
    /// Maximum and current life raised (vitality boost).
    BoostVitality {
        /// The entity.
        entity: i32,
        /// Amount.
        amount: i64,
    },
    /// Maximum life restored (nova vitality).
    NovaVitality {
        /// The entity.
        entity: i32,
        /// Amount.
        amount: i64,
    },
    /// An entity is resurrected.
    Resurrection {
        /// The caster.
        caster: i32,
        /// The resurrected entity.
        target: i32,
        /// Cell.
        cell: i32,
        /// Life after resurrection.
        life: i64,
        /// Maximum life after resurrection.
        max_life: i64,
    },
    /// The lama easter egg.
    Lama,
    /// An entity says something.
    Say {
        /// Message.
        message: String,
    },
    /// An entity highlights a cell.
    ShowCell {
        /// Cell.
        cell: i32,
        /// Colour, `rrggbb` hex.
        color: String,
    },
    /// An effect is added to an entity.
    AddEffect {
        /// What added it.
        source: EffectSource,
        /// Item (weapon item id or chip id).
        item: i32,
        /// Effect instance id (referenced by later effect actions).
        effect: i32,
        /// Caster.
        caster: i32,
        /// Target.
        target: i32,
        /// Effect type.
        kind: EffectType,
        /// Value.
        value: i64,
        /// Duration in turns.
        turns: i32,
        /// Modifier bits, when present.
        modifiers: Option<i32>,
    },
    /// An effect ends.
    RemoveEffect {
        /// Effect instance id.
        effect: i32,
    },
    /// An effect's value changes.
    UpdateEffect {
        /// Effect instance id.
        effect: i32,
        /// New value.
        value: i64,
    },
    /// An effect's duration changes.
    UpdateEffectTurns {
        /// Effect instance id.
        effect: i32,
        /// New duration.
        turns: i32,
    },
    /// An entity's effects are reduced.
    ReduceEffects {
        /// The entity.
        target: i32,
        /// Reduction amount.
        amount: i64,
    },
    /// An entity's poisons are removed.
    RemovePoisons {
        /// The entity.
        target: i32,
    },
    /// An entity's shackles are removed.
    RemoveShackles {
        /// The entity.
        target: i32,
    },
    /// An entity's AI crashed or misbehaved.
    Bug {
        /// The entity.
        entity: i32,
    },
    /// Any action whose code or shape is not recognised, kept verbatim.
    Other(Vec<Value>),
}

/// Kinds of life loss sharing the `[code, entity, amount, erosion]` shape.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum DamageKind {
    /// Direct damage (`LIFE_LOST`).
    Direct,
    /// Damage return.
    Return,
    /// Life damage (damage proportional to the caster's life).
    Life,
    /// Poison.
    Poison,
    /// Aftereffect.
    Aftereffect,
}

impl DamageKind {
    /// The action code of this kind of damage.
    pub fn code(self) -> ActionCode {
        match self {
            DamageKind::Direct => ActionCode::LifeLost,
            DamageKind::Return => ActionCode::DamageReturn,
            DamageKind::Life => ActionCode::LifeDamage,
            DamageKind::Poison => ActionCode::PoisonDamage,
            DamageKind::Aftereffect => ActionCode::Aftereffect,
        }
    }
}

/// Reads the arguments of an action as `i64`s; `None` unless all are integers.
fn ints(args: &[Value]) -> Option<Vec<i64>> {
    args.iter().map(Value::as_i64).collect()
}

fn i(v: i64) -> Option<i32> {
    i32::try_from(v).ok()
}

impl Action {
    /// The action's code.
    pub fn code(&self) -> ActionCode {
        use ActionCode as C;
        match self {
            Action::StartFight => C::StartFight,
            Action::PlayerDead { .. } => C::PlayerDead,
            Action::NewTurn { .. } => C::NewTurn,
            Action::EntityTurn { .. } => C::EntityTurn,
            Action::EndTurn { .. } => C::EndTurn,
            Action::Summon { .. } => C::Summon,
            Action::Move { .. } => C::Move,
            Action::Kill { .. } => C::Kill,
            Action::UseChip { .. } => C::UseChip,
            Action::SetWeapon { .. } => C::SetWeapon,
            Action::StackEffect { .. } => C::StackEffect,
            Action::OpenChest { .. } => C::OpenChest,
            Action::UseWeapon { .. } => C::UseWeapon,
            Action::PlantAwake { .. } => C::PlantAwake,
            Action::PlantAsleep { .. } => C::PlantAsleep,
            Action::TpLost { .. } => C::TpLost,
            Action::MpLost { .. } => C::MpLost,
            Action::Damage { kind, .. } => kind.code(),
            Action::NovaDamage { .. } => C::NovaDamage,
            Action::Care { .. } => C::Care,
            Action::BoostVitality { .. } => C::BoostVitality,
            Action::NovaVitality { .. } => C::NovaVitality,
            Action::Resurrection { .. } => C::Resurrection,
            Action::Lama => C::Lama,
            Action::Say { .. } => C::Say,
            Action::ShowCell { .. } => C::ShowCell,
            Action::AddEffect { source, .. } => match source {
                EffectSource::Weapon => C::AddWeaponEffect,
                EffectSource::Chip => C::AddChipEffect,
                EffectSource::Stacked => C::AddStackedEffect,
            },
            Action::RemoveEffect { .. } => C::RemoveEffect,
            Action::UpdateEffect { .. } => C::UpdateEffect,
            Action::UpdateEffectTurns { .. } => C::UpdateEffectTurns,
            Action::ReduceEffects { .. } => C::ReduceEffects,
            Action::RemovePoisons { .. } => C::RemovePoisons,
            Action::RemoveShackles { .. } => C::RemoveShackles,
            Action::Bug { .. } => C::Bug,
            Action::Other(values) => values
                .first()
                .and_then(Value::as_i64)
                .map_or(ActionCode::Other(-1), ActionCode::from),
        }
    }

    /// Decodes one log entry. Never fails: unknown codes and unexpected shapes become
    /// [`Action::Other`].
    pub fn decode(entry: Vec<Value>) -> Action {
        Self::try_decode(&entry).unwrap_or(Action::Other(entry))
    }

    fn try_decode(entry: &[Value]) -> Option<Action> {
        use ActionCode as C;
        let (code, args) = entry.split_first()?;
        let code = ActionCode::from(code.as_i64()?);
        // Actions with non-integer arguments first.
        match code {
            C::Move => {
                let [entity, to, path] = args else {
                    return None;
                };
                let path = path
                    .as_array()?
                    .iter()
                    .map(|c| c.as_i64().and_then(i))
                    .collect::<Option<Vec<_>>>()?;
                return Some(Action::Move {
                    entity: i(entity.as_i64()?)?,
                    to: i(to.as_i64()?)?,
                    path,
                });
            }
            C::Say => {
                let [message] = args else { return None };
                return Some(Action::Say {
                    message: message.as_str()?.to_owned(),
                });
            }
            C::ShowCell => {
                let [cell, color] = args else { return None };
                return Some(Action::ShowCell {
                    cell: i(cell.as_i64()?)?,
                    color: color.as_str()?.to_owned(),
                });
            }
            C::OpenChest => {
                let [entity, chest, loot] = args else {
                    return None;
                };
                if !loot.is_object() {
                    return None;
                }
                return Some(Action::OpenChest {
                    entity: i(entity.as_i64()?)?,
                    chest: i(chest.as_i64()?)?,
                    loot: loot.clone(),
                });
            }
            _ => {}
        }
        let a = ints(args)?;
        let damage = |kind| match a[..] {
            [entity, amount, erosion] => Some(Action::Damage {
                kind,
                entity: i(entity)?,
                amount,
                erosion,
            }),
            _ => None,
        };
        Some(match (code, &a[..]) {
            (C::StartFight, []) => Action::StartFight,
            (C::PlayerDead, &[entity]) => Action::PlayerDead {
                entity: i(entity)?,
                killer: None,
            },
            (C::PlayerDead, &[entity, killer]) => Action::PlayerDead {
                entity: i(entity)?,
                killer: Some(i(killer)?),
            },
            (C::NewTurn, &[turn]) => Action::NewTurn { turn: i(turn)? },
            (C::EntityTurn, &[entity]) => Action::EntityTurn { entity: i(entity)? },
            (C::EndTurn, &[entity, tp, mp]) => Action::EndTurn {
                entity: i(entity)?,
                tp: i(tp)?,
                mp: i(mp)?,
            },
            (C::Summon, &[caster, summon, cell, result]) => Action::Summon {
                caster: i(caster)?,
                summon: i(summon)?,
                cell: i(cell)?,
                result: UseResult::from(result),
            },
            (C::Kill, &[caster, target]) => Action::Kill {
                caster: i(caster)?,
                target: i(target)?,
            },
            (C::UseChip, &[chip, cell, result]) => Action::UseChip {
                chip: i(chip)?,
                cell: i(cell)?,
                result: UseResult::from(result),
            },
            (C::SetWeapon, &[weapon]) => Action::SetWeapon { weapon: i(weapon)? },
            (C::StackEffect, &[effect, value]) => Action::StackEffect {
                effect: i(effect)?,
                value,
            },
            (C::UseWeapon, &[cell, result]) => Action::UseWeapon {
                cell: i(cell)?,
                result: UseResult::from(result),
            },
            (C::PlantAwake, &[plant, arg, tp]) => Action::PlantAwake {
                plant: i(plant)?,
                arg: i(arg)?,
                tp: i(tp)?,
            },
            (C::PlantAsleep, &[plant]) => Action::PlantAsleep { plant: i(plant)? },
            (C::TpLost, &[entity, amount]) => Action::TpLost {
                entity: i(entity)?,
                amount,
            },
            (C::MpLost, &[entity, amount]) => Action::MpLost {
                entity: i(entity)?,
                amount,
            },
            (C::LifeLost, _) => damage(DamageKind::Direct)?,
            (C::DamageReturn, _) => damage(DamageKind::Return)?,
            (C::LifeDamage, _) => damage(DamageKind::Life)?,
            (C::PoisonDamage, _) => damage(DamageKind::Poison)?,
            (C::Aftereffect, _) => damage(DamageKind::Aftereffect)?,
            (C::NovaDamage, &[entity, amount, erosion]) => Action::NovaDamage {
                entity: i(entity)?,
                amount,
                erosion,
            },
            (C::Care, &[entity, amount]) => Action::Care {
                entity: i(entity)?,
                amount,
            },
            (C::BoostVitality, &[entity, amount]) => Action::BoostVitality {
                entity: i(entity)?,
                amount,
            },
            (C::NovaVitality, &[entity, amount]) => Action::NovaVitality {
                entity: i(entity)?,
                amount,
            },
            (C::Resurrection, &[caster, target, cell, life, max_life]) => Action::Resurrection {
                caster: i(caster)?,
                target: i(target)?,
                cell: i(cell)?,
                life,
                max_life,
            },
            (C::Lama, []) => Action::Lama,
            (C::AddWeaponEffect | C::AddChipEffect | C::AddStackedEffect, a) => {
                let source = match code {
                    C::AddWeaponEffect => EffectSource::Weapon,
                    C::AddChipEffect => EffectSource::Chip,
                    _ => EffectSource::Stacked,
                };
                let (fields, modifiers) = match a {
                    [fields @ .., m] if a.len() == 8 => (fields, Some(i(*m)?)),
                    fields if a.len() == 7 => (fields, None),
                    _ => return None,
                };
                let &[item, effect, caster, target, kind, value, turns] = fields else {
                    return None;
                };
                Action::AddEffect {
                    source,
                    item: i(item)?,
                    effect: i(effect)?,
                    caster: i(caster)?,
                    target: i(target)?,
                    kind: EffectType::from(kind),
                    value,
                    turns: i(turns)?,
                    modifiers,
                }
            }
            (C::RemoveEffect, &[effect]) => Action::RemoveEffect { effect: i(effect)? },
            (C::UpdateEffect, &[effect, value]) => Action::UpdateEffect {
                effect: i(effect)?,
                value,
            },
            (C::UpdateEffectTurns, &[effect, turns]) => Action::UpdateEffectTurns {
                effect: i(effect)?,
                turns: i(turns)?,
            },
            (C::ReduceEffects, &[target, amount]) => Action::ReduceEffects {
                target: i(target)?,
                amount,
            },
            (C::RemovePoisons, &[target]) => Action::RemovePoisons { target: i(target)? },
            (C::RemoveShackles, &[target]) => Action::RemoveShackles { target: i(target)? },
            (C::Bug, &[entity]) => Action::Bug { entity: i(entity)? },
            _ => return None,
        })
    }

    /// Encodes the action back into its log entry.
    pub fn encode(&self) -> Vec<Value> {
        let code = Value::from(i64::from(self.code()));
        let mut out = vec![code];
        let mut push = |v: Value| out.push(v);
        match self {
            Action::StartFight | Action::Lama => {}
            Action::PlayerDead { entity, killer } => {
                push((*entity).into());
                if let Some(killer) = killer {
                    push((*killer).into());
                }
            }
            Action::NewTurn { turn } => push((*turn).into()),
            Action::EntityTurn { entity }
            | Action::PlantAsleep { plant: entity }
            | Action::Bug { entity } => push((*entity).into()),
            Action::EndTurn { entity, tp, mp } => {
                push((*entity).into());
                push((*tp).into());
                push((*mp).into());
            }
            Action::Summon {
                caster,
                summon,
                cell,
                result,
            } => {
                for v in [caster, summon, cell] {
                    push((*v).into());
                }
                push(i64::from(*result).into());
            }
            Action::Move { entity, to, path } => {
                push((*entity).into());
                push((*to).into());
                push(path.iter().copied().map(Value::from).collect());
            }
            Action::Kill { caster, target } => {
                push((*caster).into());
                push((*target).into());
            }
            Action::UseChip { chip, cell, result } => {
                push((*chip).into());
                push((*cell).into());
                push(i64::from(*result).into());
            }
            Action::SetWeapon { weapon } => push((*weapon).into()),
            Action::StackEffect { effect, value } | Action::UpdateEffect { effect, value } => {
                push((*effect).into());
                push((*value).into());
            }
            Action::OpenChest {
                entity,
                chest,
                loot,
            } => {
                push((*entity).into());
                push((*chest).into());
                push(loot.clone());
            }
            Action::UseWeapon { cell, result } => {
                push((*cell).into());
                push(i64::from(*result).into());
            }
            Action::PlantAwake { plant, arg, tp } => {
                for v in [plant, arg, tp] {
                    push((*v).into());
                }
            }
            Action::TpLost { entity, amount }
            | Action::MpLost { entity, amount }
            | Action::Care { entity, amount }
            | Action::BoostVitality { entity, amount }
            | Action::NovaVitality { entity, amount } => {
                push((*entity).into());
                push((*amount).into());
            }
            Action::Damage {
                entity,
                amount,
                erosion,
                ..
            }
            | Action::NovaDamage {
                entity,
                amount,
                erosion,
            } => {
                push((*entity).into());
                push((*amount).into());
                push((*erosion).into());
            }
            Action::Resurrection {
                caster,
                target,
                cell,
                life,
                max_life,
            } => {
                push((*caster).into());
                push((*target).into());
                push((*cell).into());
                push((*life).into());
                push((*max_life).into());
            }
            Action::Say { message } => push(message.clone().into()),
            Action::ShowCell { cell, color } => {
                push((*cell).into());
                push(color.clone().into());
            }
            Action::AddEffect {
                item,
                effect,
                caster,
                target,
                kind,
                value,
                turns,
                modifiers,
                ..
            } => {
                for v in [item, effect, caster, target] {
                    push((*v).into());
                }
                push(i64::from(*kind).into());
                push((*value).into());
                push((*turns).into());
                if let Some(m) = modifiers {
                    push((*m).into());
                }
            }
            Action::RemoveEffect { effect } => push((*effect).into()),
            Action::UpdateEffectTurns { effect, turns } => {
                push((*effect).into());
                push((*turns).into());
            }
            Action::ReduceEffects { target, amount } => {
                push((*target).into());
                push((*amount).into());
            }
            Action::RemovePoisons { target } | Action::RemoveShackles { target } => {
                push((*target).into());
            }
            Action::Other(values) => return values.clone(),
        }
        out
    }
}

impl Serialize for Action {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        self.encode().serialize(s)
    }
}

impl<'de> Deserialize<'de> for Action {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        Vec::<Value>::deserialize(d).map(Action::decode)
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn roundtrip(entry: Value) -> Action {
        let action: Action = serde_json::from_value(entry.clone()).unwrap();
        assert_eq!(serde_json::to_value(&action).unwrap(), entry);
        action
    }

    #[test]
    fn typed_actions_roundtrip() {
        assert_eq!(roundtrip(json!([0])), Action::StartFight);
        assert_eq!(
            roundtrip(json!([10, 0, 371, [263, 281, 371]])),
            Action::Move {
                entity: 0,
                to: 371,
                path: vec![263, 281, 371]
            }
        );
        assert!(matches!(
            roundtrip(json!([302, 144, 6, 1, 1, 41, 100, 2, 4])),
            Action::AddEffect {
                source: EffectSource::Chip,
                modifiers: Some(4),
                ..
            }
        ));
        assert!(matches!(
            roundtrip(json!([301, 609, 9, 1, 0, 59, 13, 1])),
            Action::AddEffect {
                source: EffectSource::Weapon,
                modifiers: None,
                ..
            }
        ));
        assert!(matches!(
            roundtrip(json!([110, 0, 469, 94])),
            Action::Damage {
                kind: DamageKind::Poison,
                ..
            }
        ));
        assert!(matches!(
            roundtrip(json!([5, 3])),
            Action::PlayerDead { killer: None, .. }
        ));
        assert!(matches!(
            roundtrip(json!([15, 1, 2, {"192": 1}])),
            Action::OpenChest { .. }
        ));
        assert!(matches!(roundtrip(json!([203, "hi"])), Action::Say { .. }));
    }

    #[test]
    fn unknown_shapes_are_kept() {
        assert!(matches!(roundtrip(json!([999, 1, 2])), Action::Other(_)));
        assert!(matches!(roundtrip(json!([8, 0, 1])), Action::Other(_)));
        assert!(matches!(roundtrip(json!([6, 1.5])), Action::Other(_)));
        assert!(matches!(
            roundtrip(json!([6, 4294967296_i64])),
            Action::Other(_)
        ));
        assert!(matches!(roundtrip(json!([])), Action::Other(_)));
    }
}
