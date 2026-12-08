# Game codes

The game encodes effect types, areas, launch patterns, use results and more as numbers.
LeekScript exposes each of them as a constant (`EFFECT_DAMAGE = 1`, `AREA_CIRCLE_1 = 3`, …),
and the snapshot publishes every constant. `cargo xtask gen-codes` turns them into Rust types
in `crates/leekwars-data/src/codes.rs`:

| Type | Constants | Kind |
|---|---|---|
| `EffectType` | `EFFECT_*` (except targets and modifiers) | enum |
| `EffectTargets` | `EFFECT_TARGET_*` | bit set |
| `EffectModifiers` | `EFFECT_MODIFIER_*` | bit set |
| `Area` | `AREA_*` | enum |
| `LaunchType` | `LAUNCH_TYPE_*` | enum |
| `EntityType` | `ENTITY_*` | enum |
| `UseResult` | `USE_*` | enum |
| `FightType` | `FIGHT_TYPE_*` | enum |
| `FightContext` | `FIGHT_CONTEXT_*` | enum |
| `EntityState` | `STATE_*` | enum |
| `MapTheme` | `MAP_*` | enum |

## Enums

Plain Rust enums with `#[repr(i64)]`, derived with
[`num_enum`](https://docs.rs/num_enum): `From<i64>` (unknown codes become `Other(n)`, so newer
data still round-trips) and `From<Self> for i64`. Serde reads and writes the number.

Extras generated per enum: `VARIANTS` (every known value), `constant_name()` (the LeekScript
name), and associated constants for **aliases**: when two constants share a value
(`AREA_CIRCLE_1` and `AREA_PLUS_1` are both 3), the first non-deprecated one names the variant
and the others become constants (`Area::PLUS_1 == Area::Circle1`).

## Bit sets

Targets and modifiers combine (a pistol's targets are `31`: enemies, allies, caster, summons,
non-summons), so they are [`bitflags`](https://docs.rs/bitflags) types. Unknown bits are kept
(`from_bits_retain`, `const _ = !0`); serde reads and writes the number. Deprecated constants
are left out (`EFFECT_TARGET_NOT_CASTER` is 0, which cannot be a flag).

## Keeping it current

`codes.rs` is committed. Regenerate it after a game update (`cargo xtask gen-codes`, from the
latest private snapshot). CI runs `gen-codes --check` against the public fixture snapshot,
which keeps every constant, so a hand edit or a stale file fails the build.

## Log codes that differ

The fight log reuses some of these codes but not all:

- Use results (`UseChip`, `UseWeapon`, `Summon`) and effect types (`AddEffect`) are the
  LeekScript values.
- **Entity types are stored minus one** (leeks are 0, bulbs 1, plants 5; consistent over the
  whole corpus): use `Entity::entity_type()`.
- **Map types** (0 to 8 in the corpus) do not match `MAP_*` (1 to 11) in an established way, so
  `FightMap::kind` stays a number.
