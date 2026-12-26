//! Texts rewritten value by value, every other byte kept (`file.redact`): the names and the string
//! values of a JSON text.
//!
//! Role: edit json (desktop-compatible)

use serde_json::Value;

/// The names and the string values of `v` in document order.
fn strings<'a>(v: &'a Value, out: &mut Vec<&'a str>) {
    let mut stack = vec![(None, v)];
    while let Some((name, v)) = stack.pop() {
        out.extend(name);
        match v {
            Value::String(s) => out.push(s),
            Value::Array(a) => stack.extend(a.iter().rev().map(|x| (None, x))),
            Value::Object(o) => stack.extend(o.iter().rev().map(|(k, x)| (Some(k.as_str()), x))),
            _ => {}
        }
    }
}

/// The JSON `text` of `old` with the names and string values that differ in `new` replaced, and nothing
/// else changed. `None` when the two do not have the same shape, or the text does not hold the
/// strings of `old` in order (a key written twice).
pub(crate) fn json(text: &str, old: &Value, new: &Value) -> Option<String> {
    let (mut a, mut b) = (Vec::new(), Vec::new());
    strings(old, &mut a);
    strings(new, &mut b);
    if a.len() != b.len() {
        return None;
    }
    let bytes = text.as_bytes();
    let mut out = String::with_capacity(text.len());
    let mut kept = 0usize;
    let mut next = 0usize;
    let mut i = 0usize;
    while let Some(c) = bytes.get(i) {
        if *c != b'"' {
            i += 1;
            continue;
        }
        let start = i;
        i += 1;
        loop {
            match bytes.get(i)? {
                b'\\' => i += 2,
                b'"' => break,
                _ => i += 1,
            }
        }
        i += 1;
        let (was, now) = (a.get(next)?, b.get(next)?);
        next += 1;
        if was == now {
            continue;
        }
        let token = text.get(start..i)?;
        if serde_json::from_str::<String>(token).ok()?.as_str() != *was {
            return None;
        }
        out.push_str(text.get(kept..start)?);
        out.push_str(&serde_json::to_string(now).ok()?);
        kept = i;
    }
    if next != a.len() {
        return None;
    }
    out.push_str(text.get(kept..)?);
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn only_the_changed_strings_change() {
        let text = "{ \"a\" : \"x\\u0041\",\r\n\t\"b\": [1.50, \"y\\\"z\", {\"x\": \"keep\\/me\"}] }\n";
        let old: Value = serde_json::from_str(text).unwrap();
        let mut new = old.clone();
        new["b"][1] = json!("n\"w");
        assert_eq!(
            json(text, &old, &new).unwrap(),
            text.replace("\"y\\\"z\"", "\"n\\\"w\"")
        );
        assert_eq!(json(text, &old, &old).unwrap(), text);
        // a key written twice, another shape
        let twice = r#"{"a": "1", "a": "2"}"#;
        let v: Value = serde_json::from_str(twice).unwrap();
        assert_eq!(json(twice, &v, &v), None);
        assert_eq!(json(text, &old, &json!(["x"])), None);
    }
}
