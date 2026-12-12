set shell := ["bash", "-euo", "pipefail", "-c"]

# Full builds and suites run as one heavy job (leekwars-dev/bin/heavy: machine-wide lock,
# memory cap); plain commands where heavy is not installed (CI).
heavy := `command -v heavy || echo env`

default:
    @just --list

# Everything CI checks.
check:
    {{heavy}} {{just_executable()}} -f {{justfile()}} _check

_check:
    cargo fmt --all --check
    cargo clippy --workspace --all-targets --all-features -- -D warnings
    cargo test --workspace --all-features
    cargo build --target wasm32-unknown-unknown -p leekwars-data -p leekwars-fightlog
    RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --all-features
    cargo xtask gen-codes --from crates/leekwars-data/tests/fixtures/get-all-mini.json --check
    cargo deny check

# Tests over private data (full snapshot, whole fight corpus).
test-private:
    {{heavy}} {{just_executable()}} -f {{justfile()}} _test-private

_test-private:
    test -n "${LEEKWARS_PRIVATE:-}" || { echo "set LEEKWARS_PRIVATE"; exit 1; }
    cargo test --workspace --all-features --release -- --nocapture private

# Fetch a new game data snapshot into the private repo (if it changed).
fetch-data:
    cargo xtask fetch-data

# Regenerate codes.rs and the public fixtures from private data.
regen:
    cargo xtask gen-codes
    cargo xtask fixtures

# Serve the book.
book:
    mdbook serve --open
