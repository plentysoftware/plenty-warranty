//! Plenty Warranty's engine: the rules and data, with no screens and no phone calls. It keeps 0.20.4's facts exactly
//! (the warranty, claim and file records and their key order, end dates, statuses and "Ends in" words, reminders and
//! their said-once keys, the setting keys and defaults, Find my product's safety rules, Plenty Connect's record
//! shapes, Warracker's columns, API paths and claim words, the spreadsheet and backup formats, the share payload and
//! the words), adds the rewrite's new things (receipts on their own, a claim's chase-up day, notification buttons,
//! the widget's rows), and works out days with `jiff`.
//!
//! ```
//! use warranty::record::{Ctx, Warranty, Status};
//! let ctx = Ctx::new(jiff::civil::date(2026, 12, 5), 0, 1);
//! let mut w = Warranty::new("w1", &ctx);
//! w.name = "Washing machine".into();
//! w.purchase_date = "2025-12-20".into();
//! w.years = 1;
//! assert_eq!(w.status(ctx.today, 30), Status::Soon);
//! assert_eq!(warranty::say::left(&w, ctx.today), "Ends in 15 days");
//! ```

#![cfg_attr(
    test,
    allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::indexing_slicing
    )
)]

use flate2 as _;

pub mod backup;
pub mod calendar;
pub mod categories;
pub mod csv;
pub mod dates;
pub mod find;
pub mod json;
pub mod money;
pub mod paper;
pub mod phone;
pub mod record;
pub mod remind;
pub mod say;
pub mod settings;
pub mod share;
pub mod sheet;
pub mod stats;
pub mod sync;
pub mod takeover;
pub mod views;
pub mod warracker;
pub mod words;

/// The engine's sources, so a test can check every word they ask for is there.
#[cfg(test)]
pub(crate) const SOURCES: &[&str] = &[
    include_str!("backup.rs"),
    include_str!("calendar.rs"),
    include_str!("find.rs"),
    include_str!("paper.rs"),
    include_str!("record.rs"),
    include_str!("share.rs"),
    include_str!("sync.rs"),
    include_str!("takeover.rs"),
    include_str!("sheet.rs"),
    include_str!("warracker.rs"),
    include_str!("remind.rs"),
    include_str!("say.rs"),
    include_str!("settings.rs"),
    include_str!("stats.rs"),
    include_str!("views.rs"),
];
