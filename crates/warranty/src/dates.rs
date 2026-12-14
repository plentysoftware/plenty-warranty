//! Dates as the app keeps them (`2026-03-01`), the many ways people and other apps write them (0.20.4's
//! `Dates.parse` rules, its tests as vectors), calendar-correct adding, and how dates are shown.

use jiff::civil::Date;
use jiff::ToSpan;

const MONTHS: [&str; 12] = [
    "jan", "feb", "mar", "apr", "may", "jun", "jul", "aug", "sep", "oct", "nov", "dec",
];
const LONG: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

/// A day, from its parts, when it's a real day between 1900 and 2200.
pub fn of(year: i64, month: i64, day: i64) -> Option<Date> {
    if !(1900..=2200).contains(&year) {
        return None;
    }
    Date::new(
        i16::try_from(year).ok()?,
        i8::try_from(month).ok()?,
        i8::try_from(day).ok()?,
    )
    .ok()
}

/// One piece of a written date.
#[derive(Debug, PartialEq)]
enum Piece<'a> {
    Num(&'a str),
    Word(&'a str),
    Sep(char),
    Space,
}

fn pieces(t: &str) -> Vec<Piece<'_>> {
    let mut out = Vec::new();
    let mut rest = t;
    while let Some(c) = rest.chars().next() {
        let run = |f: fn(char) -> bool| rest.find(|x: char| !f(x)).unwrap_or(rest.len());
        let n = if c.is_ascii_digit() {
            let n = run(|x| x.is_ascii_digit());
            out.push(Piece::Num(rest.get(..n).unwrap_or("")));
            n
        } else if c.is_ascii_alphabetic() {
            let n = run(|x| x.is_ascii_alphabetic());
            out.push(Piece::Word(rest.get(..n).unwrap_or("")));
            n
        } else if matches!(c, ' ' | '\t' | '\n' | '\u{b}' | '\u{c}' | '\r') {
            let n = run(|x| matches!(x, ' ' | '\t' | '\n' | '\u{b}' | '\u{c}' | '\r'));
            out.push(Piece::Space);
            n
        } else {
            out.push(Piece::Sep(c));
            c.len_utf8()
        };
        rest = rest.get(n..).unwrap_or("");
    }
    out
}

fn num(s: &str) -> i64 {
    s.parse::<i64>().unwrap_or(-1)
}

fn year(s: &str) -> i64 {
    let n = num(s);
    if s.len() <= 2 {
        2000 + n
    } else {
        n
    }
}

fn month_word(w: &str) -> Option<i64> {
    let three = w.get(..3)?.to_ascii_lowercase();
    MONTHS
        .iter()
        .position(|m| *m == three)
        .and_then(|i| i64::try_from(i + 1).ok())
}

fn digits(s: &str, low: usize, high: usize) -> bool {
    (low..=high).contains(&s.len())
}

/// Reads a date as people and other apps write it: `2026-03-01` (with a time after it too), `2026/03/01`,
/// `01/03/2026` (day first unless `month_first`, but a part over 12 can only be the day), `1.3.26`, `1 March 2026`,
/// `1 Mar 26` and `March 1, 2026`. Years 1900 to 2200; two-digit years mean 20xx.
pub fn parse(s: &str, month_first: bool) -> Option<Date> {
    let t = crate::json::kotlin_trim(s);
    if t.is_empty() || t.eq_ignore_ascii_case("null") {
        return None;
    }
    let p = pieces(t);
    use Piece::*;
    // 2026-03-01, or 2026-03-01T10:00:00Z (anything may follow)
    if let [Num(y), Sep('-'), Num(m), Sep('-'), Num(d), rest @ ..] = p.as_slice() {
        // the day is at most two digits; a third one would be part of something else
        if y.len() == 4 && digits(m, 1, 2) && !d.is_empty() {
            let d2 = d.get(..d.len().min(2)).unwrap_or(d);
            let _ = rest;
            return of(num(y), num(m), num(d2));
        }
    }
    match p.as_slice() {
        // 2026/03/01, 2026.3.1
        [Num(y), Sep(a), Num(m), Sep(b), Num(d)]
            if y.len() == 4
                && matches!(a, '/' | '.')
                && matches!(b, '/' | '.')
                && digits(m, 1, 2)
                && digits(d, 1, 2) =>
        {
            of(num(y), num(m), num(d))
        }
        // 01/03/2026, 1.3.26, 03-01-2026
        [Num(a), Sep(x), Num(b), Sep(z), Num(y)]
            if digits(a, 1, 2)
                && digits(b, 1, 2)
                && digits(y, 2, 4)
                && matches!(x, '/' | '.' | '-')
                && matches!(z, '/' | '.' | '-') =>
        {
            let (mut a, mut b, y) = (num(a), num(b), year(y));
            if a > 12 && b <= 12 {
                return of(y, b, a);
            }
            if b > 12 && a <= 12 {
                return of(y, a, b);
            }
            if month_first {
                std::mem::swap(&mut a, &mut b);
            }
            of(y, b, a)
        }
        _ => words_date(&p),
    }
}

/// `1 March 2026`, `1 Mar. 26`, `March 1, 2026`.
fn words_date(p: &[Piece<'_>]) -> Option<Date> {
    use Piece::*;
    // drop an optional "." and "," straight after the month word / day, as 0.20.4 allowed
    let mut q: Vec<&Piece<'_>> = Vec::new();
    for x in p {
        q.push(x);
    }
    match q.as_slice() {
        [Num(d), Space, Word(m), rest @ ..] if digits(d, 1, 2) && m.len() >= 3 => {
            let rest = skip(rest, &['.']);
            let rest = skip(rest, &[',']);
            match rest {
                [Space, Num(y)] if digits(y, 2, 4) => of(year(y), month_word(m)?, num(d)),
                _ => None,
            }
        }
        [Word(m), rest @ ..] if m.len() >= 3 => {
            let rest = skip(rest, &['.']);
            match rest {
                [Space, Num(d), rest @ ..] if digits(d, 1, 2) => {
                    let rest = skip(rest, &[',']);
                    match rest {
                        [Space, Num(y)] if digits(y, 2, 4) => of(year(y), month_word(m)?, num(d)),
                        _ => None,
                    }
                }
                _ => None,
            }
        }
        _ => None,
    }
}

fn skip<'a, 'b>(rest: &'b [&'a Piece<'a>], seps: &[char]) -> &'b [&'a Piece<'a>] {
    match rest {
        [Piece::Sep(c), more @ ..] if seps.contains(c) => more,
        _ => rest,
    }
}

/// The date as kept (`2026-03-01`).
pub fn iso(d: Date) -> String {
    format!("{:04}-{:02}-{:02}", d.year(), d.month(), d.day())
}

/// A kept date read back (or anything [`parse`] reads), as kept; "" when it isn't one.
pub fn tidy(s: &str) -> String {
    parse(s, false).map(iso).unwrap_or_default()
}

/// `years`, then `months`, then `days` added, each one calendar-correct (31 January + 1 month is 28 or 29
/// February), as 0.20.4 added them.
pub fn add(d: Date, years: i64, months: i64, days: i64) -> Option<Date> {
    let d = d.checked_add(years.years()).ok()?;
    let d = d.checked_add(months.months()).ok()?;
    d.checked_add(days.days()).ok()
}

/// Whole days from `from` to `to` (negative when `to` is earlier).
pub fn days_between(from: Date, to: Date) -> i64 {
    from.until(to).map(|s| i64::from(s.get_days())).unwrap_or(0)
}

/// "24 December 2026".
pub fn long(d: Date) -> String {
    format!("{} {} {}", d.day(), month_name(d), d.year())
}

/// "24 Dec 2026".
pub fn short(d: Date) -> String {
    format!("{} {} {}", d.day(), month_short(d), d.year())
}

/// "24 December" (the year left out).
pub fn day_month(d: Date) -> String {
    format!("{} {}", d.day(), month_name(d))
}

/// "December".
pub fn month_name(d: Date) -> &'static str {
    LONG.get(usize::try_from(d.month() - 1).unwrap_or(0))
        .copied()
        .unwrap_or("")
}

/// "Dec".
pub fn month_short(d: Date) -> &'static str {
    month_name(d).get(..3).unwrap_or("")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(y: i16, m: i8, day: i8) -> Option<Date> {
        Some(Date::new(y, m, day).unwrap())
    }

    // 0.20.4's DatesTest, as vectors
    #[test]
    fn reads_the_usual_ways() {
        assert_eq!(parse("2026-03-01", false), d(2026, 3, 1));
        assert_eq!(parse("2026-03-01T10:15:00Z", false), d(2026, 3, 1));
        assert_eq!(parse("2026/3/1", false), d(2026, 3, 1));
        assert_eq!(parse("01/03/2026", false), d(2026, 3, 1));
        assert_eq!(parse("1.3.26", false), d(2026, 3, 1));
        assert_eq!(parse("1 March 2026", false), d(2026, 3, 1));
        assert_eq!(parse("March 1, 2026", false), d(2026, 3, 1));
        assert_eq!(parse("1 Mar 26", false), d(2026, 3, 1));
        assert_eq!(parse("1 Mar. 2026", false), d(2026, 3, 1));
        assert_eq!(parse(" 2026-3-1 ", false), d(2026, 3, 1));
        assert_eq!(parse("03-01-2026", false), d(2026, 1, 3));
    }

    #[test]
    fn a_number_over_12_can_only_be_the_day() {
        assert_eq!(parse("03/25/2026", false), d(2026, 3, 25));
        assert_eq!(parse("25/03/2026", false), d(2026, 3, 25));
    }

    #[test]
    fn month_first_when_the_phone_says() {
        assert_eq!(parse("01/03/2026", true), d(2026, 1, 3));
    }

    #[test]
    fn nonsense_is_none() {
        for s in [
            "",
            "null",
            "NULL",
            "someday",
            "2026-02-30",
            "31/31/2026",
            "1/1/1800",
            "1 Smarch 2026",
            "2026/03/01x",
            "1/2/202",
        ] {
            assert_eq!(parse(s, false), None, "{s}");
        }
    }

    #[test]
    fn adding_is_calendar_correct() {
        let jan31 = Date::new(2026, 1, 31).unwrap();
        assert_eq!(add(jan31, 0, 1, 3), d(2026, 3, 3));
        // years first, then months, as 0.20.4: 29 Feb 2024 + 1 year = 28 Feb 2025, + 1 month = 28 March
        let leap = Date::new(2024, 2, 29).unwrap();
        assert_eq!(add(leap, 1, 1, 0), d(2025, 3, 28));
        assert_eq!(
            days_between(
                Date::new(2026, 12, 5).unwrap(),
                Date::new(2026, 12, 20).unwrap()
            ),
            15
        );
        assert_eq!(
            days_between(
                Date::new(2026, 12, 5).unwrap(),
                Date::new(2026, 12, 1).unwrap()
            ),
            -4
        );
    }

    #[test]
    fn shown() {
        let x = Date::new(2026, 12, 24).unwrap();
        assert_eq!(long(x), "24 December 2026");
        assert_eq!(short(x), "24 Dec 2026");
        assert_eq!(day_month(x), "24 December");
        assert_eq!(iso(x), "2026-12-24");
        assert_eq!(tidy("24/12/2026"), "2026-12-24");
    }
}
