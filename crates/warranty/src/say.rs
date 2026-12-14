//! How things are said (0.20.4's `Words`): time left ("Ends in 15 days"), how long a warranty is, reminder days,
//! statuses, claim statuses, kinds of file and sizes. Every word comes from [`crate::words`].

use jiff::civil::Date;

use crate::record::{self, Status, Warranty};
use crate::words::{count, fill, w};

/// "name", "name and brand", "name, brand and price".
pub fn list(items: &[String]) -> String {
    match items {
        [] => String::new(),
        [one] => one.clone(),
        [rest @ .., last] => format!("{} {} {}", rest.join(", "), w("wr_and"), last),
    }
}

/// "Ends in 12 days", "Ends today", "Ended 3 months ago", "For life", "No end date" (0.20.4's `Words.left`, exactly).
pub fn left(x: &Warranty, today: Date) -> String {
    if x.lifetime {
        return w("wr_lifetime");
    }
    match x.days_left(today) {
        None => w("wr_no_end"),
        Some(d) => left_days(d),
    }
}

/// [`left`] for a number of days left.
pub fn left_days(d: i64) -> String {
    match d {
        0 => w("wr_ends_today"),
        1..=59 => count("wr_ends_in_days", d),
        60..=729 => count("wr_ends_in_months", d / 30),
        730.. => count("wr_ends_in_years", d / 365),
        -59..=-1 => count("wr_ended_days", -d),
        -729..=-60 => count("wr_ended_months", -d / 30),
        _ => count("wr_ended_years", -d / 365),
    }
}

/// The big words on a warranty's top card: [`left`], but "Covered for life" for life.
pub fn top_card(x: &Warranty, today: Date) -> String {
    if x.lifetime {
        w("wr_covered_for_life")
    } else {
        left(x, today)
    }
}

/// "2 years", "1 year 6 months", "90 days", "For life", "Until 1 March 2027" (0.20.4's `Words.length`).
pub fn length(x: &Warranty) -> String {
    if x.lifetime {
        return w("wr_lifetime");
    }
    if x.years == 0 && x.months == 0 && x.days == 0 {
        return match crate::dates::parse(&x.expires_on, false) {
            Some(d) => fill("wr_until", &[&crate::dates::long(d)]),
            None => String::new(),
        };
    }
    let mut parts = Vec::new();
    if x.years > 0 {
        parts.push(count("wr_years", x.years));
    }
    if x.months > 0 {
        parts.push(count("wr_months", x.months));
    }
    if x.days > 0 {
        parts.push(count("wr_days", x.days));
    }
    parts.join(" ")
}

/// A usual length in months: "1 year", "18 months", "None" (handover §8.1).
pub fn months(m: i64) -> String {
    if m <= 0 {
        w("wr_length_none")
    } else if m % 12 == 0 {
        count("wr_years", m / 12)
    } else {
        count("wr_months", m)
    }
}

/// "30 and 7 days before", "1 day before and on the day", "On the day", "No reminders" (0.20.4's
/// `Words.reminders`).
pub fn reminders(days: &[i64]) -> String {
    if days.is_empty() {
        return w("wr_remind_none");
    }
    let mut before: Vec<i64> = days.iter().copied().filter(|d| *d > 0).collect();
    before.sort_unstable_by(|a, b| b.cmp(a));
    let on_day = days.contains(&0);
    let first = match before.as_slice() {
        [] => None,
        [one] => Some(count("wr_remind_days_before", *one)),
        many => Some(fill(
            "wr_remind_days_list",
            &[&list(&many.iter().map(i64::to_string).collect::<Vec<_>>())],
        )),
    };
    match first {
        None => capitalise(&w("wr_remind_on_day")),
        Some(f) if on_day => format!("{f} {} {}", w("wr_and"), w("wr_remind_on_day")),
        Some(f) => f,
    }
}

fn capitalise(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        Some(f) => f.to_uppercase().chain(c).collect(),
        None => String::new(),
    }
}

/// A status in words.
pub fn status(s: Status) -> String {
    w(match s {
        Status::Active => "wr_status_active",
        Status::Soon => "wr_status_soon",
        Status::Expired => "wr_status_expired",
        Status::Lifetime => "wr_lifetime",
        Status::NoDate => "wr_status_no_date",
    })
}

/// A claim's status in words.
pub fn claim_status(s: &str) -> String {
    w(match s {
        record::SUBMITTED => "wr_claim_submitted",
        record::IN_PROGRESS => "wr_claim_in_progress",
        record::APPROVED => "wr_claim_approved",
        record::DENIED => "wr_claim_denied",
        record::RESOLVED => "wr_claim_resolved",
        _ => "wr_claim_cancelled",
    })
}

/// A claim status's colour: amber while open, green approved or resolved, red denied, grey cancelled.
pub fn claim_colour(s: &str) -> u32 {
    match s {
        record::SUBMITTED | record::IN_PROGRESS => Status::Soon.colour(),
        record::APPROVED | record::RESOLVED => Status::Active.colour(),
        record::DENIED => Status::Expired.colour(),
        _ => Status::NoDate.colour(),
    }
}

/// A kind of file in words ("Receipt", "Photo", "Manual", "Document").
pub fn file_kind(k: &str) -> String {
    w(match k {
        record::RECEIPT => "wr_kind_receipt",
        record::PHOTO => "wr_kind_photo",
        record::MANUAL => "wr_kind_manual",
        _ => "wr_kind_other",
    })
}

/// "512 B", "40 KB", "3.2 MB".
pub fn size(bytes: i64) -> String {
    if bytes < 1024 {
        format!("{bytes} B")
    } else if bytes < 1024 * 1024 {
        format!("{} KB", bytes / 1024)
    } else {
        format!("{:.1} MB", bytes as f64 / 1024.0 / 1024.0)
    }
}

/// The untitled name, for a warranty with none.
pub fn name_of(x: &Warranty) -> String {
    if x.name.is_empty() {
        w("wr_untitled")
    } else {
        x.name.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::record::{Ctx, Warranty};

    fn ctx() -> Ctx {
        Ctx::new(Date::new(2026, 12, 5).unwrap(), 0, 1)
    }

    // handover §8.1: today's Words.left, as vectors
    #[test]
    fn time_left() {
        let v: [(i64, &str); 14] = [
            (0, "Ends today"),
            (1, "Ends in 1 day"),
            (15, "Ends in 15 days"),
            (59, "Ends in 59 days"),
            (60, "Ends in 2 months"),
            (365, "Ends in 12 months"),
            (729, "Ends in 24 months"),
            (730, "Ends in 2 years"),
            (-1, "Ended 1 day ago"),
            (-59, "Ended 59 days ago"),
            (-60, "Ended 2 months ago"),
            (-517, "Ended 17 months ago"),
            (-730, "Ended 2 years ago"),
            (-1100, "Ended 3 years ago"),
        ];
        for (d, words) in v {
            assert_eq!(left_days(d), words, "{d}");
        }
        let c = ctx();
        let mut x = Warranty::new("a", &c);
        assert_eq!(left(&x, c.today), "No end date");
        x.lifetime = true;
        assert_eq!(left(&x, c.today), "For life");
        assert_eq!(top_card(&x, c.today), "Covered for life");
    }

    #[test]
    fn lengths() {
        let c = ctx();
        let mut x = Warranty::new("a", &c);
        x.years = 1;
        x.months = 6;
        assert_eq!(length(&x), "1 year 6 months");
        x.years = 0;
        x.months = 0;
        x.days = 90;
        assert_eq!(length(&x), "90 days");
        x.days = 0;
        assert_eq!(length(&x), "");
        x.expires_on = "2027-03-01".into();
        assert_eq!(length(&x), "Until 1 March 2027");
        assert_eq!(months(12), "1 year");
        assert_eq!(months(18), "18 months");
        assert_eq!(months(0), "None");
    }

    #[test]
    fn reminder_days_in_words() {
        assert_eq!(reminders(&[30, 7]), "30 and 7 days before");
        assert_eq!(reminders(&[90, 30, 7]), "90, 30 and 7 days before");
        assert_eq!(reminders(&[1, 0]), "1 day before and on the day");
        assert_eq!(reminders(&[0]), "On the day");
        assert_eq!(reminders(&[]), "No reminders");
    }

    #[test]
    fn the_rest() {
        assert_eq!(claim_status(record::IN_PROGRESS), "In progress");
        assert_eq!(file_kind(record::OTHER), "Document");
        assert_eq!(size(2048), "2 KB");
        assert_eq!(size(3_400_000), "3.2 MB");
        assert_eq!(list(&["a".into(), "b".into(), "c".into()]), "a, b and c");
    }
}
