# On-disk formats

Both formats store **verbatim API responses**, compressed with zstd using a long window
(`zstd -d --long=27` to decompress by hand). They are written by these crates and live in the
private data repo.

## Game data snapshots (`leekwars_data::snapshot`, feature `fs`)

```text
<root>/<YYYY-MM-DD>_<master_version>/
  data-get-all.json.zst      data/get-all
  service-get-all.json.zst   service/get-all
  snapshot.toml              master_version, fetched_at, and per file: name, endpoint, sha256
```

- The sha256 is of the decompressed JSON and is checked on every read.
- `SnapshotDir::create` refuses to overwrite an existing directory; `cargo xtask fetch-data`
  only creates one when `master_version` changed (or with `--force`), then prints the diff
  against the previous snapshot and any field the model does not know.

## Fight corpora (`leekwars_fightlog::corpus`, feature `corpus`)

```text
<dir>/YYYY-MM.jsonl.zst    fight/get responses, one per line, sorted by fight id;
                           the month is the UTC month of the record's `date`
<dir>/sets/<name>.ids      fight ids, one per line, sorted
```

- A fight id appears in exactly one monthly file. `Corpus::add` merges new records (a record
  with a known id replaces the old one) and rewrites the touched months atomically.
- Sets record provenance (`mine`, `ladder`, `curated`, …) and may overlap.
