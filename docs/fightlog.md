# Fight records and the action log

`FightRecord` is the typed form of a `fight/get` response. Parsing then serialising gives back
the same JSON: every struct keeps unknown fields, optional fields are skipped only when absent,
and actions that do not match a known shape are kept verbatim (`Action::Other`).
`compare::first_difference` locates any discrepancy (`data.actions[12][3]: 4 vs 5`).

Checked over the whole private corpus (2,696 fights of all eight types): every record
round-trips, every action is recognised, every code maps to a known enum value.

## Quirks of the format

- An empty map is sent as `[]`, and a map whose keys are 0, 1, … as a list: `farmers1` /
  `farmers2` are `Farmers::ById` or `Farmers::List` (boss fights).
- Boss mobs have no farmer: `LeekSummary::farmer` is optional, farmer ids can be `-1`.
- `starter`, an entity's `hat` and `cellPos` can be `null`.
- Map obstacles are keyed by cell number as a string (`FightMap::obstacle_cells()` parses them).

## Actions

Each entry is `[code, args…]`. Entities are fight entity ids (the `id` of an entry of
`data.leeks`, which is in play order), cells are map cell numbers. *Unconfirmed* fields have a stable position but an inferred meaning.

| Code | `ActionCode` | Arguments | `Action` |
|---|---|---|---|
| 0 | `StartFight` | — | `StartFight` |
| 5 | `PlayerDead` | entity, [killer*] | `PlayerDead` |
| 6 | `NewTurn` | turn | `NewTurn` |
| 7 | `EntityTurn` | entity | `EntityTurn` |
| 8 | `EndTurn` | entity, current TP, current MP (full values, not what is left) | `EndTurn` |
| 9 | `Summon` | caster, summon, cell, result | `Summon` |
| 10 | `Move` | entity, destination, path | `Move` |
| 11 | `Kill` | victim, victim (the killer is not recorded) | `Kill` |
| 12 | `UseChip` | chip template, cell, result | `UseChip` |
| 13 | `SetWeapon` | weapon template | `SetWeapon` |
| 14 | `StackEffect` | effect, value | `StackEffect` |
| 15 | `OpenChest` | entity*, chest*, loot | `OpenChest` |
| 16 | `UseWeapon` | cell, result | `UseWeapon` |
| 17 | `PlantAwake` | plant, arg*, tp | `PlantAwake` |
| 18 | `PlantAsleep` | plant | `PlantAsleep` |
| 100 / 102 | `TpLost` / `MpLost` | entity, amount | `TpLost` / `MpLost` |
| 101, 108, 109, 110, 111 | `LifeLost`, `DamageReturn`, `LifeDamage`, `PoisonDamage`, `Aftereffect` | entity, amount, erosion | `Damage { kind }` |
| 103 | `Care` | entity, amount | `Care` |
| 104 | `BoostVitality` | entity, amount | `BoostVitality` |
| 105 | `Resurrection` | caster, target, cell, life, max life | `Resurrection` |
| 107 | `NovaDamage` | entity, amount, erosion* | `NovaDamage` |
| 112 | `NovaVitality` | entity, amount | `NovaVitality` |
| 201 | `Lama` | — | `Lama` |
| 203 | `Say` | message | `Say` |
| 205 | `ShowCell` | cell, colour | `ShowCell` |
| 301 / 302 / 305 | `AddWeaponEffect` / `AddChipEffect` / `AddStackedEffect` | item, effect, caster, target, type, value, turns, [modifiers] | `AddEffect { source }` |
| 303 | `RemoveEffect` | effect | `RemoveEffect` |
| 304 | `UpdateEffect` | effect, value | `UpdateEffect` |
| 306 | `ReduceEffects` | target, amount | `ReduceEffects` |
| 307 / 308 | `RemovePoisons` / `RemoveShackles` | target | `RemovePoisons` / `RemoveShackles` |
| 309 | `UpdateEffectTurns` | effect, turns | `UpdateEffectTurns` |
| 1002 | `Bug` | entity | `Bug` |

Codes 100, 102, 111 and 305 come from the official client's list and were not seen in the
corpus; their shapes follow the client. Legacy codes (1–3, 200, 202) decode as `Other`.

Result codes are `UseResult` (1 success, 2 critical, …); effect types are `EffectType`.
