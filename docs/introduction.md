# leekwars-core

The foundation of the project: what the game's data looks like, what a fight record looks
like, and how to talk to leekwars.com. Every other Leek Wars repo depends on these crates;
they depend on nothing of ours.

| Crate | Depends on | Network | WASM |
|---|---|---|---|
| `leekwars-data` | — | no | yes, without `fs` |
| `leekwars-fightlog` | `leekwars-data` | no | yes, without `corpus` |
| `leekwars-api` | `leekwars-data`, `leekwars-fightlog` | yes | no |

Principles:

- **Official ids and codes everywhere.** The numbers the site, the fight logs and LeekScript
  use are the identity of every entry; there is no second id space to translate.
- **Lossless.** Raw types keep unknown fields; fight records round-trip to identical JSON;
  enums keep unknown codes in `Other`. A game update never silently drops data.
- **Generated where the game defines it.** Enums over game codes are generated from the
  LeekScript constants of a snapshot, not typed by hand.
- **Tested on real data.** Public fixtures cover every fight type; tests over the private
  corpus (2,696 fights) and the full snapshot run when that data is available.

Architecture of the whole project:
[leekwars-dev](https://nyalephthecat.github.io/leekwars-dev/).
