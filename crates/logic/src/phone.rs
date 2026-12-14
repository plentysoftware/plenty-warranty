//! What Warranty's logic asks of the phone. On Android the app's `android.rs` answers through Plenty Core's shell
//! (`notify`, `widget`, `shortcut`, `background`); in tests, [`crate::fake`] answers and remembers what was asked.
//! Everything has a harmless default, so a fake only writes what a test looks at.

use std::path::PathBuf;

use warranty::remind::Notice;

/// The phone, as Warranty's logic sees it.
pub trait Phone {
    /// Now, in ms since 1970.
    fn now(&self) -> i64;
    /// The phone's time zone (an IANA name, "Australia/Brisbane").
    fn zone(&self) -> String;
    /// A random number for new ids (the shell's random source; tests give a fixed one).
    fn seed(&self) -> u64;
    /// The app's own folder (Android's `filesDir`'s parent: `files/`, `shared_prefs/`), or None on a computer.
    fn app_dir(&self) -> Option<PathBuf>;
    /// Shows a notification, with its buttons.
    fn show(&self, _notice: &Notice) {}
    /// Whether Warranty may show notifications at all.
    fn notifications_allowed(&self) -> bool {
        true
    }
    /// Draws the Ending soon widget again.
    fn widgets_changed(&self) {}
    /// Runs a background job soon (a sync after a change), on a network when `network`.
    fn run_job(&self, _job: &str, _network: bool) {}
    /// Runs a background job in `secs` seconds.
    fn run_later(&self, _job: &str, _secs: i64) {}
    /// Runs a background job every `minutes` (0: stops it).
    fn every(&self, _job: &str, _minutes: i64) {}
    /// Sets the icon's shortcuts.
    fn set_shortcuts(&self, _list: &[plenty_shell::shortcut::Shortcut]) {}
    /// The phone's country ("AU").
    fn country(&self) -> String {
        "AU".into()
    }
    /// Whether the phone shows the 24-hour clock (None: not known).
    fn phone_24(&self) -> Option<bool> {
        None
    }
    /// A line in the phone's log: ids and counts only.
    fn log(&self, _line: &str) {}
}

/// The phone's time zone, as jiff knows it (UTC when the name isn't known).
pub fn tz(phone: &dyn Phone) -> jiff::tz::TimeZone {
    jiff::tz::TimeZone::get(&phone.zone()).unwrap_or(jiff::tz::TimeZone::UTC)
}

/// Today, on the phone.
pub fn today(phone: &dyn Phone) -> jiff::civil::Date {
    jiff::Timestamp::from_millisecond(phone.now())
        .map(|t| t.to_zoned(tz(phone)).date())
        .unwrap_or_default()
}

/// The hour now, on the phone.
pub fn hour(phone: &dyn Phone) -> i64 {
    jiff::Timestamp::from_millisecond(phone.now())
        .map(|t| i64::from(t.to_zoned(tz(phone)).hour()))
        .unwrap_or(0)
}

/// A reading context for the engine: today, now, and a seed for new ids.
pub fn ctx(phone: &dyn Phone) -> warranty::record::Ctx {
    warranty::record::Ctx::new(today(phone), phone.now(), phone.seed())
}

/// The background jobs.
pub mod jobs {
    /// Plenty Connect's sync (soon after a change, and every so often).
    pub const SYNC: &str = "sync";
    /// The daily reminder check.
    pub const REMIND: &str = "remind";
    /// A scheduled backup.
    pub const BACKUP: &str = "backup";
    /// Sync with your other devices and the folder.
    pub const OTHER: &str = "other_sync";
    /// Drawing the widget again.
    pub const WIDGETS: &str = "widgets";
}
