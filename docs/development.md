# Development

```sh
just check          # what CI runs: fmt, clippy, tests, wasm32 build, docs, gen-codes --check, deny
just test-private   # tests over private data
```

## xtask

| Command | Does |
|---|---|
| `cargo xtask fetch-data` | Fetches `data/get-all` and `service/get-all`; stores a new snapshot if `master_version` changed; prints unknown fields and the diff |
| `cargo xtask diff-data [old new]` | Table-by-table diff of two snapshots (default: the two latest) |
| `cargo xtask gen-codes [--from file] [--check]` | Generates `codes.rs` from a snapshot's constants |
| `cargo xtask fixtures` | Regenerates the public fixtures from private data |

Commands reading private data use `--private <dir>` or `LEEKWARS_PRIVATE`.

## Tests

| Test | Data | Runs in CI |
|---|---|---|
| unit tests | inline | yes |
| `leekwars-data/tests/mini_snapshot.rs` | trimmed public snapshot | yes |
| `leekwars-fightlog/tests/fixtures.rs` | one anonymised fight per fight type | yes |
| `leekwars-api/tests/mock_server.rs` | local mock server | yes |
| `leekwars-data/tests/private_snapshot.rs` | latest full snapshot | no (`LEEKWARS_PRIVATE`) |
| `leekwars-fightlog/tests/private_corpus.rs` | whole fight corpus | no (`LEEKWARS_PRIVATE`) |

**Fixtures** are generated, not hand-written: the trimmed snapshot keeps a few entries per table
and every constant; fights are anonymised (every name replaced by `Name N`, chat messages and
comments removed). Fight and entity ids are kept: fights are public on the site anyway.

## Bootstrapping `codes.rs`

`xtask` depends on `leekwars-data`, which needs `codes.rs` to compile. The file is committed,
so this only matters if it is broken: compile `xtask/src/gen_codes.rs` on its own (it only
needs `serde_json` and `anyhow`) to regenerate it.
