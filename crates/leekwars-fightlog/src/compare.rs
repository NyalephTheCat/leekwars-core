//! Structural comparison of JSON values (round-trip checks, log diffs).

use serde_json::Value;

/// Path and description of the first difference between two JSON values, or `None` if they
/// are equal. Paths look like `data.actions[12][3]`; object keys are visited in sorted order.
pub fn first_difference(a: &Value, b: &Value) -> Option<String> {
    let mut path = String::new();
    walk(a, b, &mut path)
}

fn walk(a: &Value, b: &Value, path: &mut String) -> Option<String> {
    match (a, b) {
        (Value::Object(x), Value::Object(y)) => {
            let mut keys: Vec<&String> = x.keys().chain(y.keys()).collect();
            keys.sort();
            keys.dedup();
            for key in keys {
                let len = path.len();
                if !path.is_empty() {
                    path.push('.');
                }
                path.push_str(key);
                let found = match (x.get(key), y.get(key)) {
                    (Some(u), Some(v)) => walk(u, v, path),
                    (Some(_), None) => Some(format!("{path}: missing on the right")),
                    (None, Some(_)) => Some(format!("{path}: missing on the left")),
                    (None, None) => None,
                };
                path.truncate(len);
                if found.is_some() {
                    return found;
                }
            }
            None
        }
        (Value::Array(x), Value::Array(y)) => {
            for (i, (u, v)) in x.iter().zip(y).enumerate() {
                let len = path.len();
                path.push_str(&format!("[{i}]"));
                let found = walk(u, v, path);
                path.truncate(len);
                if found.is_some() {
                    return found;
                }
            }
            (x.len() != y.len()).then(|| format!("{path}: length {} vs {}", x.len(), y.len()))
        }
        _ if a == b => None,
        _ => Some(format!("{path}: {a} vs {b}")),
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn finds_first_difference() {
        assert_eq!(
            first_difference(&json!({"a": [1, 2]}), &json!({"a": [1, 2]})),
            None
        );
        assert_eq!(
            first_difference(&json!({"a": [1, 2], "b": 1}), &json!({"a": [1, 3], "b": 2})),
            Some("a[1]: 2 vs 3".into())
        );
        assert_eq!(
            first_difference(&json!({"a": 1}), &json!({})),
            Some("a: missing on the right".into())
        );
        assert_eq!(
            first_difference(&json!([1]), &json!([1, 2])),
            Some(": length 1 vs 2".into())
        );
    }
}
