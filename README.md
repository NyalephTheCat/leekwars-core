# leekwars-core

Foundation crates of an **unofficial** Rust toolkit for [Leek Wars](https://leekwars.com).
Part of the multi-repo project described in
[leekwars-dev](https://github.com/NyalephTheCat/leekwars-dev).

| Crate | What it does | WASM |
|---|---|---|
| [`leekwars-data`](crates/leekwars-data) | Typed game data from a `data/get-all` snapshot (items, weapons, chips, summons, components, constants…), game codes generated from the LeekScript constants, level and capital rules, snapshot diffs, versioned snapshot directories (`fs` feature) | yes (without `fs`) |
| [`leekwars-fightlog`](crates/leekwars-fightlog) | Typed, **lossless** fight records (`fight/get`) and action logs; fight corpora on disk (`corpus` feature) | yes (without `corpus`) |
| [`leekwars-api`](crates/leekwars-api) | Async leekwars.com client: token auth, 5 req/s limiter, on-disk cache, typed endpoints | no |
| `xtask` | `fetch-data`, `diff-data`, `gen-codes`, `fixtures` | — |

```rust
use leekwars_api::{ApiError, CachePolicy, Client};
use leekwars_fightlog::Action;

async fn demo() -> Result<(), ApiError> {
    let client = Client::builder().cache_dir(".cache/api").build()?;
    let game = client.game_data(CachePolicy::Prefer).await?.data;
    let pistol = game.weapons.by_name("pistol").unwrap();
    println!("pistol: {} TP, range {}-{}", pistol.cost, pistol.range.min, pistol.range.max);

    let fight = client.fight(55104284, CachePolicy::Prefer).await?.record;
    let moves = fight.data.actions.iter().filter(|a| matches!(a, Action::Move { .. })).count();
    println!("{moves} moves");
    Ok(())
}
```

## Development

```sh
just check            # fmt, clippy, tests, wasm32 build, docs
just test-private     # + tests over private data ($LEEKWARS_PRIVATE)
cargo xtask --help
```

Tests run on small public fixtures (a trimmed snapshot, one anonymised fight per fight type).
With `LEEKWARS_PRIVATE` pointing at a checkout of the private data repo, extra tests parse the
full latest snapshot and round-trip the whole fight corpus.

`crates/leekwars-data/src/codes.rs` is generated: `cargo xtask gen-codes` (CI checks it with
`--check` against the public fixture). Design notes: [`docs/`](docs/introduction.md)
(`mdbook serve`).

## Licence

Dual-licensed under either of [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your
option. Not affiliated with Leek Wars; game data belongs to its owners.
