//! Plenty Warranty's app logic, with no screens: what the Slint app (`crates/app`, part 2 of the rewrite) and the
//! shell's hooks (the daily reminder check, notification buttons, the widget, files handed in) all use.
//!
//! - [`phone::Phone`]: everything the logic asks of the phone (the shell on Android, [`fake`] in tests).
//! - [`keep`]: what's kept, in Plenty Core's store (warranties and receipts on their own in the `warranties`
//!   collection, files by hash with the 50 MB limit, thumbnails once), and the app's own state beside it (settings,
//!   this phone's server state, the reminders already said, deletes still to send).
//! - [`takeover`]: 0.20.4's files read once and moved in (handover §9.1); the old files are only read.
//! - [`act`]: the changes people make: save, archive, delete to the bin with Undo (warranties, claims and files),
//!   receipts on their own put on a warranty (a move, not a delete), Make a copy.
//! - [`remind`]: the daily check, each reminder said once, and the notification buttons' jobs (Archive).

#![cfg_attr(
    test,
    allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::indexing_slicing
    )
)]

pub mod act;
pub mod keep;
pub mod phone;
pub mod remind;
pub mod takeover;

#[cfg(test)]
pub mod fake;

/// The app colour (handover §3).
pub const BAR: u32 = 0xA9481F;
/// The accent.
pub const ACCENT: u32 = 0x2F5D50;
/// The app's name in backups and the Keystore key (`warranty`).
pub const APP: &str = "warranty";
/// The app's ID.
pub const APP_ID: &str = "org.plentysoftware.warranty";
/// The version.
pub const VERSION: &str = "0.21.0";
/// The most one file may be (50 MB).
pub const MAX_FILE: u64 = 50 * 1024 * 1024;
