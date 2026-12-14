//! Reading values the way 0.20.4 read them (Android's `org.json`: `optString`, `optInt`, `optLong`, `optBoolean`,
//! `optDouble`), never failing, and Kotlin's text helpers (`trim`, `take`) counted in UTF-16 units as Kotlin does.

use serde_json::{Map, Value};

/// A JSON object.
pub type Obj = Map<String, Value>;

/// `optString(k)`: a string as it is, a number or `true`/`false` as written, `null` as the word "null", a list or
/// object as its JSON text, and "" when it's missing.
pub fn opt_string(o: &Obj, key: &str) -> String {
    match o.get(key) {
        None => String::new(),
        Some(Value::String(s)) => s.clone(),
        Some(Value::Null) => "null".into(),
        Some(Value::Number(n)) => n.to_string(),
        Some(Value::Bool(b)) => b.to_string(),
        Some(v) => v.to_string(),
    }
}

/// 0.20.4's `str(k, max)`: `optString`, with the word "null" as nothing, trimmed, cut to `max` UTF-16 units.
pub fn str_of(o: &Obj, key: &str, max: usize) -> String {
    let s = opt_string(o, key);
    let s = if s == "null" { String::new() } else { s };
    take(kotlin_trim(&s), max)
}

/// `optDouble(k)`: a number, or a string that reads as one; otherwise not a number (`None`).
pub fn opt_double(o: &Obj, key: &str) -> Option<f64> {
    match o.get(key)? {
        Value::Number(n) => n.as_f64(),
        Value::String(s) => java_double(s),
        _ => None,
    }
    .filter(|d| !d.is_nan())
}

/// `optLong(k, default)`: a number cut to a whole one, or a string that reads as a number.
pub fn opt_long(o: &Obj, key: &str, default: i64) -> i64 {
    match o.get(key) {
        Some(Value::Number(n)) => n
            .as_i64()
            .unwrap_or_else(|| java_long(n.as_f64().unwrap_or(0.0))),
        Some(Value::String(s)) => s
            .trim()
            .parse::<i64>()
            .ok()
            .or_else(|| java_double(s).map(java_long))
            .unwrap_or(default),
        _ => default,
    }
}

/// `optInt(k, default)`: as [`opt_long`], then held to a Java `int` the way Java casts (a long wraps, a double holds
/// at the ends).
pub fn opt_int(o: &Obj, key: &str, default: i64) -> i64 {
    match o.get(key) {
        Some(Value::Number(n)) => match n.as_i64() {
            Some(l) => i64::from(l as i32),
            None => java_int(n.as_f64().unwrap_or(0.0)),
        },
        Some(Value::String(s)) => java_double(s).map(java_int).unwrap_or(default),
        _ => default,
    }
}

/// `optBoolean(k)`: `true`, or the word "true" in any case.
pub fn opt_bool(o: &Obj, key: &str) -> bool {
    opt_bool_or(o, key, false)
}

/// `optBoolean(k, default)`.
pub fn opt_bool_or(o: &Obj, key: &str, default: bool) -> bool {
    match o.get(key) {
        Some(Value::Bool(b)) => *b,
        Some(Value::String(s)) if s.eq_ignore_ascii_case("true") => true,
        Some(Value::String(s)) if s.eq_ignore_ascii_case("false") => false,
        _ => default,
    }
}

/// `isNull(k)`: missing or `null`.
pub fn is_null(o: &Obj, key: &str) -> bool {
    matches!(o.get(key), None | Some(Value::Null))
}

/// `optJSONArray(k)`.
pub fn opt_array<'a>(o: &'a Obj, key: &str) -> Option<&'a Vec<Value>> {
    o.get(key).and_then(Value::as_array)
}

/// 0.20.4's `objects()`: the objects in a list, anything else skipped.
pub fn objects<'a>(o: &'a Obj, key: &str) -> Vec<&'a Obj> {
    opt_array(o, key)
        .map(|a| a.iter().filter_map(Value::as_object).collect())
        .unwrap_or_default()
}

/// A list's item as `optString(i)` gives it.
pub fn item_string(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Null => "null".into(),
        Value::Number(n) => n.to_string(),
        Value::Bool(b) => b.to_string(),
        other => other.to_string(),
    }
}

/// A list's item as `optInt(i, default)` gives it.
pub fn item_int(v: &Value, default: i64) -> i64 {
    let mut o = Obj::new();
    o.insert("v".into(), v.clone());
    opt_int(&o, "v", default)
}

/// Java's `Double.parseDouble` for the forms people and files use (leading and trailing spaces allowed).
pub fn java_double(s: &str) -> Option<f64> {
    let t = s.trim_matches(|c: char| c <= ' ');
    if t.is_empty() || t.eq_ignore_ascii_case("nan") || t.contains("inf") {
        return None;
    }
    let t = t.strip_suffix(['d', 'D', 'f', 'F']).unwrap_or(t);
    t.parse::<f64>().ok()
}

/// Java's `(long) d`.
pub fn java_long(d: f64) -> i64 {
    if d.is_nan() {
        0
    } else {
        d as i64
    }
}

/// Java's `(int) d`.
pub fn java_int(d: f64) -> i64 {
    if d.is_nan() {
        0
    } else {
        i64::from(d as i32)
    }
}

/// Kotlin's `trim()`: every character at or below a space off both ends.
pub fn kotlin_trim(s: &str) -> &str {
    s.trim_matches(|c: char| c <= ' ')
}

/// Kotlin's `take(n)`: the first `n` UTF-16 units, never splitting a character in two.
pub fn take(s: &str, n: usize) -> String {
    let mut used = 0;
    let mut out = String::new();
    for c in s.chars() {
        used += c.len_utf16();
        if used > n {
            break;
        }
        out.push(c);
    }
    out
}

/// The number of UTF-16 units, as Kotlin's `length`.
pub fn len16(s: &str) -> usize {
    s.chars().map(char::len_utf16).sum()
}

/// A string value.
pub fn s(v: &str) -> Value {
    Value::String(v.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn o(v: Value) -> Obj {
        v.as_object().cloned().unwrap()
    }

    #[test]
    fn reads_as_org_json() {
        let x = o(
            json!({"a": "5", "b": 5.9, "c": null, "d": "TRUE", "e": [1], "f": 3000000000_i64, "g": "x"}),
        );
        assert_eq!(opt_int(&x, "a", 0), 5);
        assert_eq!(opt_int(&x, "b", 0), 5);
        assert_eq!(opt_int(&x, "c", 7), 7);
        assert_eq!(opt_int(&x, "g", 7), 7);
        assert_eq!(opt_int(&x, "f", 0), i64::from(3_000_000_000_i64 as i32));
        assert_eq!(opt_long(&x, "f", 0), 3_000_000_000);
        assert!(opt_bool(&x, "d"));
        assert_eq!(opt_string(&x, "c"), "null");
        assert_eq!(str_of(&x, "c", 10), "");
        assert_eq!(opt_string(&x, "e"), "[1]");
        assert_eq!(opt_string(&x, "missing"), "");
        assert_eq!(opt_double(&x, "a"), Some(5.0));
        assert_eq!(opt_double(&x, "g"), None);
        assert!(is_null(&x, "c") && is_null(&x, "zz") && !is_null(&x, "a"));
    }

    #[test]
    fn kotlin_text() {
        assert_eq!(take("a😀b", 2), "a");
        assert_eq!(take("a😀b", 3), "a😀");
        assert_eq!(len16("a😀"), 3);
        assert_eq!(kotlin_trim("\t x \n"), "x");
    }
}
