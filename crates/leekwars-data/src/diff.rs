//! Table-by-table comparison of two raw `data/get-all` responses.
//!
//! Works on raw JSON so that it sees everything, including fields and tables the typed model
//! ignores. Use it to review a game update: which weapons, chips, constants… were added,
//! removed or changed.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::Value;

/// Differences in one table.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TableDiff {
    /// Table name (`"weapons"`, `"alterations.alterations"`, …).
    pub table: String,
    /// Keys only in the new snapshot.
    pub added: Vec<String>,
    /// Keys only in the old snapshot.
    pub removed: Vec<String>,
    /// Keys in both with different content. For a table that is not keyed (a single value),
    /// this holds one empty key when the value changed.
    pub changed: Vec<String>,
}

impl TableDiff {
    /// Whether nothing differs.
    pub fn is_empty(&self) -> bool {
        self.added.is_empty() && self.removed.is_empty() && self.changed.is_empty()
    }
}

/// Differences between two snapshots, one entry per table that differs.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SnapshotDiff {
    /// Old and new `master_version`.
    pub master_versions: (Option<String>, Option<String>),
    /// Tables that differ, by name.
    pub tables: Vec<TableDiff>,
}

/// Compares two `data/get-all` responses (whole responses, as parsed JSON).
pub fn diff(old: &Value, new: &Value) -> SnapshotDiff {
    let empty = serde_json::Map::new();
    let old_tables = old.get("data").and_then(Value::as_object).unwrap_or(&empty);
    let new_tables = new.get("data").and_then(Value::as_object).unwrap_or(&empty);
    let mut tables = Vec::new();
    let names: BTreeSet<&String> = old_tables.keys().chain(new_tables.keys()).collect();
    for name in names {
        diff_value(
            name,
            old_tables.get(name),
            new_tables.get(name),
            &mut tables,
        );
    }
    let master = |v: &Value| {
        v.get("master_version")
            .and_then(Value::as_str)
            .map(str::to_owned)
    };
    SnapshotDiff {
        master_versions: (master(old), master(new)),
        tables,
    }
}

/// Diffs one named value; objects of objects are keyed tables, arrays of objects with an `id`
/// are keyed by id, a nested object of tables (like `alterations`) is walked recursively.
fn diff_value(name: &str, old: Option<&Value>, new: Option<&Value>, out: &mut Vec<TableDiff>) {
    if let (Some(Value::Object(o)), Some(Value::Object(n))) = (old, new) {
        let nested = o.values().chain(n.values()).any(is_keyed_object);
        if nested && !is_keyed_object_map(o) {
            // An object grouping several tables.
            let keys: BTreeSet<&String> = o.keys().chain(n.keys()).collect();
            for key in keys {
                diff_value(&format!("{name}.{key}"), o.get(key), n.get(key), out);
            }
            return;
        }
    }
    let (old_keyed, new_keyed) = (keyed(old), keyed(new));
    let mut table = TableDiff {
        table: name.to_owned(),
        ..TableDiff::default()
    };
    match (old_keyed, new_keyed) {
        (Some(o), Some(n)) => {
            for (key, value) in &n {
                match o.get(key) {
                    None => table.added.push(key.clone()),
                    Some(previous) if previous != value => table.changed.push(key.clone()),
                    Some(_) => {}
                }
            }
            table.removed = o.keys().filter(|k| !n.contains_key(*k)).cloned().collect();
        }
        _ => {
            if old != new {
                table.changed.push(String::new());
            }
        }
    }
    if !table.is_empty() {
        out.push(table);
    }
}

fn is_keyed_object(v: &Value) -> bool {
    v.as_object()
        .is_some_and(|m| !m.is_empty() && m.values().all(Value::is_object))
}

/// An object whose keys are numeric ids and whose values are objects: a keyed table.
fn is_keyed_object_map(m: &serde_json::Map<String, Value>) -> bool {
    !m.is_empty() && m.keys().all(|k| k.parse::<u64>().is_ok()) && m.values().all(Value::is_object)
}

fn keyed(v: Option<&Value>) -> Option<BTreeMap<String, &Value>> {
    match v? {
        Value::Object(m) if m.keys().all(|k| k.parse::<u64>().is_ok()) => {
            Some(m.iter().map(|(k, v)| (k.clone(), v)).collect())
        }
        Value::Array(items) => items
            .iter()
            .map(|item| {
                let id = item.get("id")?;
                Some((id.to_string(), item))
            })
            .collect(),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn keyed_tables_and_arrays() {
        let old = json!({"master_version": "a", "data": {
            "weapons": {"1": {"id": 1, "cost": 3}, "2": {"id": 2, "cost": 4}},
            "constants": [{"id": 1, "name": "PI"}, {"id": 2, "name": "E"}],
            "alterations": {"alterations": {"1": {"id": 1}}, "max_items": 8},
        }});
        let new = json!({"master_version": "b", "data": {
            "weapons": {"1": {"id": 1, "cost": 5}, "3": {"id": 3, "cost": 1}},
            "constants": [{"id": 1, "name": "PI"}, {"id": 2, "name": "E"}],
            "alterations": {"alterations": {"1": {"id": 1}}, "max_items": 9},
        }});
        let d = diff(&old, &new);
        assert_eq!(d.master_versions, (Some("a".into()), Some("b".into())));
        assert_eq!(
            d.tables,
            vec![
                TableDiff {
                    table: "alterations.max_items".into(),
                    changed: vec![String::new()],
                    ..Default::default()
                },
                TableDiff {
                    table: "weapons".into(),
                    added: vec!["3".into()],
                    removed: vec!["2".into()],
                    changed: vec!["1".into()],
                },
            ]
        );
    }
}
