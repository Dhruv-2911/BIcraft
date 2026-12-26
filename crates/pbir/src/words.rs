//! The words Microsoft's published schemas give to a report's files: the names of properties and the values
//! a property may take. A text of a report that is none of them is its author's.
//!
//! Role: map schema (vocabulary)

use std::collections::HashSet;
use std::sync::OnceLock;

use serde_json::Value;

use crate::schema_files::FILES;

/// Deepest object of a schema read.
const MAX_DEPTH: usize = 128;

/// Adds the names of the properties and the listed values of `schema` to `out`.
pub fn words_of(schema: &Value, out: &mut HashSet<String>) {
    fn walk(v: &Value, out: &mut HashSet<String>, depth: usize) {
        if depth > MAX_DEPTH {
            return;
        }
        match v {
            Value::Array(a) => a.iter().for_each(|x| walk(x, out, depth + 1)),
            Value::Object(o) => {
                for (k, x) in o {
                    match (k.as_str(), x) {
                        ("properties", Value::Object(names)) => out.extend(names.keys().cloned()),
                        ("enum", Value::Array(all)) => {
                            out.extend(all.iter().filter_map(Value::as_str).map(str::to_string));
                        }
                        ("const", Value::String(s)) => {
                            out.insert(s.clone());
                        }
                        _ => {}
                    }
                    walk(x, out, depth + 1);
                }
            }
            _ => {}
        }
    }
    walk(schema, out, 0);
}

/// The words of every vendored schema.
pub fn vocabulary() -> &'static HashSet<String> {
    static WORDS: OnceLock<HashSet<String>> = OnceLock::new();
    WORDS.get_or_init(|| {
        let mut out = HashSet::new();
        for (_, text) in FILES {
            if let Ok(schema) = serde_json::from_str(text) {
                words_of(&schema, &mut out);
            }
        }
        out
    })
}
