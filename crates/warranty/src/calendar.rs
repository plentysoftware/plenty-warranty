//! Add to calendar (0.20.4's `WarrantyCalendar`, plus a claim's chase-up, handover §6.7): an all-day event on the
//! day a warranty ends, or "Chase up: … claim" on a claim's chase-up day. Through Plenty Core's calendar bridge with
//! a reminder, or Android's chooser. Never a serial number or a price.

use jiff::civil::Date;
use jiff::ToSpan;

use crate::dates;
use crate::record::{Claim, Warranty};
use crate::say;
use crate::words::{count, fill, w};

/// The reminder before the day when there's nothing else to go by (days).
pub const DEFAULT_DAYS: i64 = 30;

/// An event to add.
#[derive(Debug, Clone, PartialEq)]
pub struct Event {
    /// Its title.
    pub title: String,
    /// Its notes.
    pub notes: String,
    /// The day.
    pub day: Date,
    /// The reminder before it, in minutes (only through Plenty Connect's calendar).
    pub reminder_minutes: i64,
    /// What to say once it's on Plenty Connect's calendar.
    pub added: String,
}

/// The reminder before a warranty's end, in days: its first reminder (its own or the usual), or 30.
pub fn reminder_days(x: &Warranty, usual: &[i64]) -> i64 {
    x.remind
        .as_deref()
        .unwrap_or(usual)
        .iter()
        .copied()
        .filter(|d| *d > 0)
        .max()
        .unwrap_or(DEFAULT_DAYS)
}

/// An all-day event's start as Android wants it: the day's midnight in UTC (ms).
pub fn utc_midnight(d: Date) -> i64 {
    d.to_zoned(jiff::tz::TimeZone::UTC)
        .map(|z| z.timestamp().as_millisecond())
        .unwrap_or(0)
}

/// The day a warranty ends, as an event; `None` with no end date.
pub fn warranty_event(x: &Warranty, usual: &[i64]) -> Option<Event> {
    let day = x.expires()?;
    let days = reminder_days(x, usual);
    let mut notes = Vec::new();
    let bm = [x.brand.as_str(), x.model.as_str()]
        .iter()
        .filter(|s| !s.is_empty())
        .copied()
        .collect::<Vec<_>>()
        .join(" ");
    if !bm.is_empty() {
        notes.push(bm);
    }
    if !x.vendor.is_empty() {
        notes.push(format!("{}: {}", w("wr_f_store"), x.vendor));
    }
    notes.push(w("wr_cal_note"));
    Some(Event {
        title: fill("wr_cal_title", &[&say::name_of(x)]),
        notes: notes.join("\n"),
        day,
        reminder_minutes: days * 24 * 60,
        added: count("wr_cal_added", days),
    })
}

/// A claim's chase-up event: on its chase-up day, or today plus the nudge days (that day then becomes its chase-up
/// day); a reminder on the morning of the day. Returns the event and the chase-up day to keep.
pub fn claim_event(x: &Warranty, c: &Claim, today: Date, nudge_days: i64) -> Event {
    let day = dates::parse(&c.follow_up, false).unwrap_or_else(|| {
        let add = if nudge_days > 0 { nudge_days } else { 14 };
        today.checked_add(add.days()).unwrap_or(today)
    });
    let name = say::name_of(x);
    let title = if c.number.is_empty() {
        fill("wr_cal_claim_title", &[&name])
    } else {
        fill("wr_cal_claim_title_n", &[&name, &c.number])
    };
    let what = c.description.trim();
    let notes = if what.is_empty() {
        w("wr_cal_claim_note_empty")
    } else {
        fill("wr_cal_claim_note", &[what])
    };
    Event {
        title,
        notes,
        day,
        // on the day itself (the morning, as the calendar shows an all-day event's reminder)
        reminder_minutes: 0,
        added: w("wr_cal_added_plain"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::record::Ctx;

    fn ctx() -> Ctx {
        Ctx::new(Date::new(2026, 12, 5).unwrap(), 0, 4)
    }

    // 0.20.4's calendarReminder test, as vectors
    #[test]
    fn warranty_end() {
        let c = ctx();
        let mut x = Warranty::new("w", &c);
        x.remind = Some(vec![90, 30]);
        assert_eq!(reminder_days(&x, &[30, 7]), 90);
        x.remind = None;
        assert_eq!(reminder_days(&x, &[30, 7]), 30);
        x.remind = Some(vec![]);
        assert_eq!(reminder_days(&x, &[30, 7]), 30);
        x.remind = None;
        assert_eq!(reminder_days(&x, &[0]), 30);
        assert_eq!(
            utc_midnight(Date::new(2026, 1, 1).unwrap()),
            1_767_225_600_000
        );
        assert!(warranty_event(&x, &[30]).is_none());
        x.name = "Washing machine".into();
        x.brand = "LG".into();
        x.vendor = "The Good Guys".into();
        x.expires_on = "2026-12-24".into();
        let e = warranty_event(&x, &[30, 7]).unwrap();
        assert_eq!(e.title, "Warranty ends: Washing machine");
        assert_eq!(e.notes, "LG\nBought from: The Good Guys\nFrom Plenty Warranty. If anything's wrong with it, claim before this day.");
        assert_eq!(e.reminder_minutes, 30 * 24 * 60);
        assert_eq!(
            e.added,
            "Added to your calendar, with a reminder 30 days before"
        );
    }

    #[test]
    fn claim_chase_up() {
        let c = ctx();
        let mut x = Warranty::new("w", &c);
        x.name = "Cordless drill kit".into();
        let mut k = Claim::new("k", &c);
        k.number = "RY-55821".into();
        k.description = "Stops after a minute".into();
        let e = claim_event(&x, &k, c.today, 14);
        assert_eq!(e.title, "Chase up: Cordless drill kit claim (RY-55821)");
        assert_eq!(
            e.notes,
            "From Plenty Warranty. What's wrong: Stops after a minute"
        );
        assert_eq!(e.day, Date::new(2026, 12, 19).unwrap());
        k.follow_up = "2026-12-10".into();
        assert_eq!(
            claim_event(&x, &k, c.today, 14).day,
            Date::new(2026, 12, 10).unwrap()
        );
        assert_eq!(e.added, "Added to your calendar");
    }
}
