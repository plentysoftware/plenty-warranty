//! Money: prices as whole cents (`i64`, never floating point: the Standard §4.4), currency codes, amounts as people
//! type them (0.20.4's `Money.parse` rules), and how a price shows.
//!
//! Records keep a price as 0.20.4 did, a JSON number of dollars (`1149` or `1149.5`), so older phones read it.

use serde_json::{Number, Value};

/// The most a price can be: under a trillion (in cents).
pub const MAX_CENTS: i64 = 100_000_000_000_000;

/// A three-letter currency code in capitals ("aud " is "AUD"), or "" when it isn't one.
pub fn code(s: &str) -> String {
    let t = crate::json::kotlin_trim(s).to_uppercase();
    if t.len() == 3 && t.chars().all(|c| c.is_ascii_uppercase()) {
        t
    } else {
        String::new()
    }
}

/// A plain decimal ("1299.5", "-0", ".5", "15.") to cents, rounding half up past the cent; `None` when it isn't one.
fn decimal_cents(t: &str) -> Option<i64> {
    let (neg, body) = match t.strip_prefix('-') {
        Some(b) => (true, b),
        None => (false, t),
    };
    let (whole, frac) = match body.split_once('.') {
        Some((w, f)) => (w, f),
        None => (body, ""),
    };
    if (whole.is_empty() && frac.is_empty())
        || !whole.chars().all(|c| c.is_ascii_digit())
        || !frac.chars().all(|c| c.is_ascii_digit())
    {
        return None;
    }
    let whole = whole.trim_start_matches('0');
    if whole.len() > 15 {
        return None;
    }
    let w: i64 = if whole.is_empty() {
        0
    } else {
        whole.parse().ok()?
    };
    let f = frac.as_bytes();
    let digit = |i: usize| i64::from(f.get(i).map_or(0, |b| b - b'0'));
    let mut cents = w * 100 + digit(0) * 10 + digit(1);
    if digit(2) >= 5 {
        cents += 1;
    }
    if neg && cents != 0 {
        return None;
    }
    (0..MAX_CENTS).contains(&cents).then_some(cents)
}

/// An amount as people type it: "$1,299.00", "1299", "1.299,00 €", "15,5". The last separator followed by one or
/// two digits is the decimal mark (a comma only when it's after the last dot). 0 to under a trillion.
pub fn parse(s: &str) -> Option<i64> {
    let t: String = s
        .chars()
        .filter(|c| c.is_ascii_digit() || matches!(c, '.' | ',' | '-'))
        .collect();
    if t.is_empty() {
        return None;
    }
    let last_comma = t.rfind(',');
    let last_dot = t.rfind('.');
    let comma_decimal = match (last_comma, last_dot) {
        (Some(c), d) => d.is_none_or(|d| c > d) && (1..=2).contains(&(t.len() - c - 1)),
        _ => false,
    };
    let plain = if comma_decimal {
        t.replace('.', "").replace(',', ".")
    } else {
        t.replace(',', "")
    };
    decimal_cents(&plain)
}

/// A price from a record (`price`): a number, or a string of one; `null`, missing, negative or a trillion and over
/// is no price.
pub fn from_json(v: Option<&Value>) -> Option<i64> {
    match v? {
        Value::Number(n) => {
            if let Some(i) = n.as_i64() {
                return i.checked_mul(100).filter(|c| (0..MAX_CENTS).contains(c));
            }
            let d = n.as_f64()?;
            from_f64(d)
        }
        Value::String(s) => {
            let d = crate::json::java_double(s)?;
            from_f64(d)
        }
        _ => None,
    }
}

/// Dollars as a double (Warracker's `purchase_price`) to cents.
pub fn from_f64(d: f64) -> Option<i64> {
    if d.is_nan() || d < 0.0 || d >= 1e12 {
        return None;
    }
    // through its shortest decimal form, so 19.99 is 1999 cents exactly
    decimal_cents(&format!("{d}"))
}

/// Cents as the JSON number 0.20.4 wrote: whole dollars without a point (`1149`), others as a decimal (`1149.5`).
pub fn to_json(cents: i64) -> Value {
    if cents % 100 == 0 {
        Value::Number(Number::from(cents / 100))
    } else {
        // f64 holds every cent amount under a trillion dollars exactly enough to print back the same
        Number::from_f64(cents as f64 / 100.0).map_or(Value::Null, Value::Number)
    }
}

/// "1149.00": two places, a point, no marks (spreadsheets).
pub fn plain(cents: i64) -> String {
    format!("{}.{:02}", cents / 100, cents % 100)
}

/// How many places a currency shows (Japanese yen and Korean won have none).
pub fn places(code: &str) -> u32 {
    match code {
        "JPY" | "KRW" | "VND" | "IDR" | "CLP" | "ISK" | "HUF" | "TWD" => 0,
        _ => 2,
    }
}

fn symbol(code: &str) -> Option<&'static str> {
    Some(match code {
        "AUD" | "USD" | "NZD" | "CAD" | "SGD" | "HKD" => "$",
        "EUR" => "€",
        "GBP" => "£",
        "JPY" => "¥",
        "INR" => "₹",
        _ => return None,
    })
}

fn grouped(n: i64, marks: bool) -> String {
    let digits = n.to_string();
    if !marks {
        return digits;
    }
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

/// A price shown: in Format's currency (`home`) with its symbol ("$1,149.00"), any other currency with its code
/// ("USD 1,149.00"); `marks` puts in the thousands marks (Format's setting, answer 50). An empty `currency` is
/// Format's.
pub fn show(cents: i64, currency: &str, home: &str, marks: bool) -> String {
    let c = if currency.is_empty() { home } else { currency };
    let number = if places(c) == 0 {
        grouped((cents + 50) / 100, marks)
    } else {
        format!("{}.{:02}", grouped(cents / 100, marks), cents % 100)
    };
    match (c == home, symbol(c)) {
        (true, Some(s)) => format!("{s}{number}"),
        _ if c.is_empty() => number,
        _ => format!("{c} {number}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    // 0.20.4's MoneyTest and ProductReader prices, as vectors
    #[test]
    fn amounts_as_typed() {
        assert_eq!(parse("$1,299.00"), Some(129_900));
        assert_eq!(parse("1.299,50 €"), Some(129_950));
        assert_eq!(parse("15"), Some(1500));
        assert_eq!(parse("15,5"), Some(1550));
        assert_eq!(parse("1,299"), Some(129_900));
        assert_eq!(parse(""), None);
        assert_eq!(parse("free"), None);
        assert_eq!(parse("-5"), None);
        assert_eq!(parse("1.2.3"), None);
        assert_eq!(parse("19.99"), Some(1999));
        assert_eq!(parse("1000000000000"), None);
        assert_eq!(parse("999999999999.99"), Some(99_999_999_999_999));
    }

    #[test]
    fn codes() {
        assert_eq!(code(" aud "), "AUD");
        assert_eq!(code("dollars"), "");
        assert_eq!(code(""), "");
    }

    #[test]
    fn json_both_ways() {
        assert_eq!(to_json(114_900), json!(1149));
        assert_eq!(to_json(114_950), json!(1149.5));
        assert_eq!(to_json(1999).to_string(), "19.99");
        assert_eq!(from_json(Some(&json!(1149))), Some(114_900));
        assert_eq!(from_json(Some(&json!(899.5))), Some(89_950));
        assert_eq!(from_json(Some(&json!(19.99))), Some(1999));
        assert_eq!(from_json(Some(&json!("12.5"))), Some(1250));
        assert_eq!(from_json(Some(&json!(-3))), None);
        assert_eq!(from_json(Some(&json!(null))), None);
        assert_eq!(from_json(None), None);
        assert_eq!(from_json(Some(&json!(1e12))), None);
    }

    #[test]
    fn shown() {
        assert_eq!(show(114_900, "AUD", "AUD", true), "$1,149.00");
        assert_eq!(show(114_900, "", "AUD", false), "$1149.00");
        assert_eq!(show(114_900, "USD", "AUD", true), "USD 1,149.00");
        assert_eq!(show(5_000_000, "JPY", "AUD", true), "JPY 50,000");
        assert_eq!(plain(19_900), "199.00");
    }
}
