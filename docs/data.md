# Game data

`GameData::from_json` turns a `data/get-all` response into typed tables.

## Two layers

1. **`raw`**: serde types mirroring the JSON one to one (string-keyed maps, numeric codes).
   Each struct keeps unknown fields in `extra`.
2. **The model** (`Item`, `Weapon`, `Chip`, `SummonTemplate`, `Component`, `Hat`, `Potion`,
   `Scheme`, `Pomp`, `Alteration`, `Constant`, `Function`): typed fields, generated code enums,
   characteristic names parsed into [`Stat`].

`GameData::unknown_fields()` lists every field and table the model does not know. It is empty
for the current game; after a game update it says what to look at (`cargo xtask fetch-data`
prints it).

Tables the model does not cover yet (trophies, trophy categories, the alteration rules) are kept
as raw JSON in `GameData::other`.

## Ids and tables

`Id<T>` is the official number of an entry of type `T`; aliases name the common ones
(`ItemId = Id<Item>`, `WeaponId = Id<Weapon>`, `ChipId = Id<Chip>`, …). The type parameter keeps
tables apart: a weapon id cannot index the chip table.

`Table<T>` is indexed directly by `Id<T>` (ids are small, so a vector slot per id), with
lookup by name.

Facts about ids, checked against the full snapshot:

- A **chip's id is its item id**; same for potions (`ChipId::item()`).
- A **weapon has its own id** and an item id; LeekScript's `WEAPON_*` constants are **item ids**
  (`GameData::weapon_by_item`).
- A component's and an alteration's `template` field is their item id (`item` in the model).

## Values

- `max_uses`: the API uses `-1` for unlimited; the model has `Option<u8>` (`None` = unlimited).
- Effect `value1`/`value2` can be decimals: `f64`.
- Effect targets and modifiers are bit sets ([`EffectTargets`], [`EffectModifiers`]).
- An effect's **type is the API's `id` field**; its `type` field is another code, kept as
  `Effect::category` (they coincide for only a third of the effects).
