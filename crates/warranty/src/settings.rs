//! Plenty Warranty's own settings (0.20.4's `warranty_prefs` keys and defaults, unchanged, plus the new Receipts
//! page's `scan_as` and `scan_edges`), what this phone keeps about its server (`warranty_server`: never in a
//! settings file or an export), the household's starting point set by admins (`household.warranty-defaults`), and
//! your reminder settings record that goes to your other devices.

use serde_json::{json, Map, Value};

use crate::json::{self as j, Obj};
use crate::remind;

/// The settings file's name on 0.20.4 (`shared_prefs/warranty_prefs.xml`), kept as the settings file's key group.
pub const FILE: &str = "warranty_prefs";
/// What 0.20.4 kept about its server (`shared_prefs/warranty_server.xml`).
pub const SERVER_FILE: &str = "warranty_server";
/// 0.20.4's file hashes still to send (`shared_prefs/warranty_uploads.xml`).
pub const UPLOADS_FILE: &str = "warranty_uploads";
/// 0.20.4's reminders already said (`shared_prefs/warranty_told.xml`, key `keys`).
pub const TOLD_FILE: &str = "warranty_told";
/// "Follow the household's usual length".
pub const HOUSEHOLD_MONTHS: i64 = -1;
/// The usual length when nobody says: 1 year.
pub const USUAL_MONTHS: i64 = 12;

/// The orders of the warranty list.
pub const SORTS: [&str; 5] = ["ends", "name", "bought", "added", "price"];
/// The chips over the warranty list.
pub const FILTERS: [&str; 7] = [
    "all",
    "soon",
    "active",
    "ended",
    "lifetime",
    "household",
    "archived",
];
/// Where new warranties go.
pub const PLACES: [&str; 3] = ["private", "household", "phone"];
/// "Ending soon" means (days).
pub const SOON_CHOICES: [i64; 5] = [7, 14, 30, 60, 90];
/// "Usual warranty" choices, in months.
pub const LENGTH_CHOICES: [i64; 7] = [0, 3, 6, 12, 24, 36, 60];

/// Every setting a person can change, with its default (and so its kind), for settings files, Transfer and Reset.
pub fn defaults() -> Vec<(&'static str, Value)> {
    vec![
        ("default_months", json!(HOUSEHOLD_MONTHS)),
        ("sort", json!("ends")),
        ("filter", json!("all")),
        ("new_place", json!("private")),
        ("own_reminders", json!(false)),
        ("remind_days", json!("30,7")),
        ("remind_hour", json!(9)),
        ("soon_days", json!(30)),
        ("remind_expired", json!(true)),
        ("claim_days", json!(14)),
        ("remind_whose", json!("mine")),
        ("reminders_updated", json!(0)),
        ("scan_as", json!("pdf")),
        ("scan_edges", json!(true)),
    ]
}

/// The keys that move the reminders when they change (0.20.4's `REMINDER_KEYS`).
pub const REMINDER_KEYS: [&str; 7] = [
    "own_reminders",
    "remind_days",
    "remind_hour",
    "soon_days",
    "remind_expired",
    "claim_days",
    "remind_whose",
];

/// Whether a settings file's text value is one this app takes (0.20.4's rules, plus `scan_as`).
pub fn text_ok(key: &str, v: &str) -> bool {
    match key {
        "sort" => SORTS.contains(&v),
        "filter" => FILTERS.contains(&v),
        "new_place" => PLACES.contains(&v),
        "remind_whose" => v == "mine" || v == "all",
        "remind_days" => v.is_empty() || remind::parse(Some(v)).is_some(),
        "scan_as" => v == "pdf" || v == "jpeg",
        _ => true,
    }
}

/// A settings file's values for this app, checked: a value of the wrong kind, or a word this app doesn't take, is
/// left out. Unknown keys are left out too.
pub fn checked(file: &Obj) -> Map<String, Value> {
    let mut out = Map::new();
    for (k, d) in defaults() {
        let Some(v) = file.get(k) else { continue };
        let fits = match (&d, v) {
            (Value::String(_), Value::String(s)) => text_ok(k, s),
            (Value::Bool(_), Value::Bool(_)) => true,
            (Value::Number(_), Value::Number(n)) => n.as_i64().is_some(),
            _ => false,
        };
        if fits {
            out.insert(k.to_string(), v.clone());
        }
    }
    out
}

/// What the household's admins set for everyone (the server's `household.warranty-defaults` record).
#[derive(Debug, Clone, PartialEq)]
pub struct Household {
    /// Reminder days.
    pub remind: Vec<i64>,
    /// The hour reminders come.
    pub hour: i64,
    /// "Ending soon" means.
    pub soon_days: i64,
    /// On the day it ends.
    pub expired: bool,
    /// Days between claim nudges.
    pub claim_days: i64,
    /// Where new warranties go ("private" or "household").
    pub new_place: String,
    /// A new warranty's usual length in months; `None` when the record doesn't say (left out when saved, so the
    /// server keeps its own).
    pub default_months: Option<i64>,
}

impl Default for Household {
    fn default() -> Household {
        Household {
            remind: vec![30, 7],
            hour: 9,
            soon_days: 30,
            expired: true,
            claim_days: 14,
            new_place: "private".into(),
            default_months: None,
        }
    }
}

/// The household record's id on Plenty Connect.
pub const HOUSEHOLD_ID: &str = "household.warranty-defaults";

impl Household {
    /// The record as 0.20.4 wrote it.
    pub fn to_json(&self) -> Value {
        let mut o = Map::new();
        o.insert("kind".into(), json!("defaults"));
        o.insert("name".into(), json!("Reminder settings for everyone"));
        o.insert("remind".into(), json!(self.remind));
        o.insert("hour".into(), json!(self.hour));
        o.insert("soonDays".into(), json!(self.soon_days));
        o.insert("expired".into(), json!(self.expired));
        o.insert("claimDays".into(), json!(self.claim_days));
        o.insert("newPlace".into(), json!(self.new_place));
        if let Some(m) = self.default_months {
            o.insert("defaultMonths".into(), json!(m));
        }
        Value::Object(o)
    }

    /// Read as 0.20.4 read it, every value tamed.
    pub fn from_json(o: &Obj) -> Household {
        let remind = j::opt_array(o, "remind")
            .map(|a| remind::clean(&a.iter().map(|v| j::item_int(v, -1)).collect::<Vec<_>>()))
            .unwrap_or_else(|| vec![30, 7]);
        let place = j::opt_string(o, "newPlace");
        let months = match o.get("defaultMonths") {
            Some(Value::Number(n)) => n
                .as_i64()
                .or_else(|| n.as_f64().filter(|d| d.fract() == 0.0).map(|d| d as i64)),
            Some(Value::String(s)) => s.parse::<i64>().ok(),
            _ => None,
        }
        .filter(|m| (1..=1200).contains(m));
        Household {
            remind,
            hour: j::opt_int(o, "hour", 9).clamp(0, 23),
            soon_days: j::opt_int(o, "soonDays", 30).clamp(1, 365),
            expired: j::opt_bool_or(o, "expired", true),
            claim_days: j::opt_int(o, "claimDays", 14).clamp(0, 365),
            new_place: if place == "private" || place == "household" {
                place
            } else {
                "private".into()
            },
            default_months: months,
        }
    }

    /// From the kept text (0.20.4's `household_defaults`), or the usual ones.
    pub fn from_text(text: Option<&str>) -> Household {
        text.and_then(|t| serde_json::from_str::<Value>(t).ok())
            .and_then(|v| v.as_object().map(Household::from_json))
            .unwrap_or_default()
    }
}

/// A new warranty's length: your own if picked, else the household's (only while joined), else 1 year.
pub fn pick_months(own: i64, household: Option<i64>, joined: bool) -> i64 {
    if own != HOUSEHOLD_MONTHS && (0..=1200).contains(&own) {
        return own;
    }
    match household {
        Some(h) if joined && (1..=1200).contains(&h) => h,
        _ => USUAL_MONTHS,
    }
}

/// This app's settings, as kept (the settings file's keys); missing ones follow the household's.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Prefs {
    /// The values set.
    pub values: Map<String, Value>,
}

impl Prefs {
    /// From the kept values.
    pub fn new(values: Map<String, Value>) -> Prefs {
        Prefs { values }
    }

    fn int(&self, k: &str) -> Option<i64> {
        self.values.get(k).and_then(Value::as_i64)
    }
    fn text(&self, k: &str) -> Option<&str> {
        self.values.get(k).and_then(Value::as_str)
    }
    fn flag(&self, k: &str) -> Option<bool> {
        self.values.get(k).and_then(Value::as_bool)
    }

    /// Your own usual length (months, 0 none), or [`HOUSEHOLD_MONTHS`].
    pub fn own_months(&self) -> i64 {
        match self.int("default_months") {
            Some(m) if m == HOUSEHOLD_MONTHS || (0..=1200).contains(&m) => m,
            _ => HOUSEHOLD_MONTHS,
        }
    }
    /// The length a new warranty starts with.
    pub fn new_months(&self, h: &Household, joined: bool) -> i64 {
        pick_months(self.own_months(), h.default_months, joined)
    }
    /// The list's order.
    pub fn sort(&self) -> String {
        self.text("sort")
            .filter(|s| SORTS.contains(s))
            .unwrap_or("ends")
            .into()
    }
    /// The chip chosen.
    pub fn filter(&self) -> String {
        self.text("filter")
            .filter(|s| FILTERS.contains(s))
            .unwrap_or("all")
            .into()
    }
    /// Where new warranties go: yours, the household's choice, or "private".
    pub fn new_place(&self, h: &Household) -> String {
        self.text("new_place")
            .map(String::from)
            .unwrap_or_else(|| h.new_place.clone())
    }
    /// Whether you've set your own reminders.
    pub fn own_reminders(&self) -> bool {
        self.flag("own_reminders").unwrap_or(false)
    }
    /// The usual reminder days.
    pub fn remind_days(&self, h: &Household) -> Vec<i64> {
        remind::parse(self.text("remind_days")).unwrap_or_else(|| h.remind.clone())
    }
    /// The hour reminders come.
    pub fn remind_hour(&self, h: &Household) -> i64 {
        self.int("remind_hour").unwrap_or(h.hour).clamp(0, 23)
    }
    /// "Ending soon" means.
    pub fn soon_days(&self, h: &Household) -> i64 {
        self.int("soon_days").unwrap_or(h.soon_days).clamp(1, 365)
    }
    /// On the day it ends.
    pub fn remind_expired(&self, h: &Household) -> bool {
        self.flag("remind_expired").unwrap_or(h.expired)
    }
    /// Days between claim nudges (0: never).
    pub fn claim_days(&self, h: &Household) -> i64 {
        self.int("claim_days").unwrap_or(h.claim_days).clamp(0, 365)
    }
    /// "mine" or "all".
    pub fn remind_whose(&self) -> String {
        match self.text("remind_whose") {
            Some("all") => "all".into(),
            _ => "mine".into(),
        }
    }
    /// When your reminder settings last changed here (ms).
    pub fn reminders_updated(&self) -> i64 {
        self.int("reminders_updated").unwrap_or(0)
    }
    /// Save scans as "pdf" or "jpeg".
    pub fn scan_as(&self) -> String {
        match self.text("scan_as") {
            Some("jpeg") => "jpeg".into(),
            _ => "pdf".into(),
        }
    }
    /// Find the edges.
    pub fn scan_edges(&self) -> bool {
        self.flag("scan_edges").unwrap_or(true)
    }

    /// The rules for the daily check.
    pub fn rules(&self, h: &Household) -> remind::Rules {
        remind::Rules {
            days: self.remind_days(h),
            expired: self.remind_expired(h),
            claim_days: self.claim_days(h),
        }
    }

    /// Back to the household's reminders (0.20.4's `useHousehold`).
    pub fn use_household(&mut self) {
        for k in [
            "remind_days",
            "remind_hour",
            "soon_days",
            "remind_expired",
            "claim_days",
        ] {
            self.values.remove(k);
        }
        self.values.insert("own_reminders".into(), json!(false));
    }

    /// Your reminder settings, to go to your other devices (Plenty Connect keeps them as yours).
    pub fn reminders_json(&self, h: &Household) -> Value {
        json!({
            "kind": "prefs",
            "own": self.own_reminders(),
            "remind": self.remind_days(h),
            "hour": self.remind_hour(h),
            "soonDays": self.soon_days(h),
            "expired": self.remind_expired(h),
            "claimDays": self.claim_days(h),
            "whose": self.remind_whose(),
            "updated": self.reminders_updated(),
        })
    }

    /// Your reminder settings from another device of yours, taken when newer than these. Returns whether they were
    /// taken (then the reminders move straight away).
    pub fn take_reminders(&mut self, o: &Obj) -> bool {
        let updated = j::opt_long(o, "updated", 0);
        if updated <= self.reminders_updated() {
            return false;
        }
        if j::opt_bool(o, "own") {
            let days = j::opt_array(o, "remind")
                .map(|a| a.iter().map(|v| j::item_int(v, -1)).collect::<Vec<_>>())
                .unwrap_or_default();
            let days = remind::clean(&days);
            let v = &mut self.values;
            v.insert(
                "remind_days".into(),
                json!(days
                    .iter()
                    .map(i64::to_string)
                    .collect::<Vec<_>>()
                    .join(",")),
            );
            v.insert(
                "remind_hour".into(),
                json!(j::opt_int(o, "hour", 9).clamp(0, 23)),
            );
            v.insert(
                "soon_days".into(),
                json!(j::opt_int(o, "soonDays", 30).clamp(1, 365)),
            );
            v.insert(
                "remind_expired".into(),
                json!(j::opt_bool_or(o, "expired", true)),
            );
            v.insert(
                "claim_days".into(),
                json!(j::opt_int(o, "claimDays", 14).clamp(0, 365)),
            );
            v.insert("own_reminders".into(), json!(true));
        } else {
            self.use_household();
        }
        let whose = j::opt_string(o, "whose");
        if whose == "mine" || whose == "all" {
            self.values.insert("remind_whose".into(), json!(whose));
        }
        self.values
            .insert("reminders_updated".into(), json!(updated));
        true
    }

    /// Marks your reminder settings changed now (they go to your other devices at the next sync).
    pub fn touch_reminders(&mut self, now_ms: i64) {
        self.values
            .insert("reminders_updated".into(), json!(now_ms));
    }
}

/// What this phone keeps about its server and Warracker (never in a settings file or an export; Reset leaves it).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Server {
    /// The household's settings, as the server's record's text.
    pub household_defaults: Option<String>,
    /// Whether you're an admin.
    pub is_admin: bool,
    /// The Warracker address last used.
    pub warracker_url: String,
    /// The Warracker name last used (the password is never kept).
    pub warracker_user: String,
}

impl Server {
    /// The household's settings.
    pub fn household(&self) -> Household {
        Household::from_text(self.household_defaults.as_deref())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn o(v: Value) -> Obj {
        v.as_object().cloned().unwrap()
    }

    // 0.20.4's HouseholdTest and Warranty020Test, as vectors
    #[test]
    fn household_round_trip() {
        let d = Household {
            remind: vec![60, 14],
            hour: 18,
            soon_days: 45,
            expired: false,
            claim_days: 7,
            new_place: "household".into(),
            default_months: Some(24),
        };
        assert_eq!(Household::from_json(&o(d.to_json())), d);
        assert_eq!(d.to_json()["defaultMonths"], json!(24));
        assert!(Household::default()
            .to_json()
            .get("defaultMonths")
            .is_none());
    }

    #[test]
    fn bad_household_values_are_tamed() {
        let d = Household::from_json(&o(
            json!({"hour": 99, "soonDays": 0, "newPlace": "everyone", "remind": [-4, 400, 7]}),
        ));
        assert_eq!(d.hour, 23);
        assert_eq!(d.soon_days, 1);
        assert_eq!(d.new_place, "private");
        assert_eq!(d.remind, [7]);
        for (v, want) in [
            (json!(5000), None),
            (json!(0), None),
            (json!(1.5), None),
            (json!("36"), Some(36)),
        ] {
            assert_eq!(
                Household::from_json(&o(json!({ "defaultMonths": v }))).default_months,
                want
            );
        }
        assert_eq!(
            Household::from_json(&o(json!({"hour": 9}))).default_months,
            None
        );
    }

    #[test]
    fn new_warranty_length() {
        assert_eq!(pick_months(HOUSEHOLD_MONTHS, Some(24), true), 24);
        assert_eq!(pick_months(6, Some(24), true), 6);
        assert_eq!(pick_months(0, Some(24), true), 0);
        assert_eq!(pick_months(HOUSEHOLD_MONTHS, Some(24), false), 12);
        assert_eq!(pick_months(HOUSEHOLD_MONTHS, None, true), 12);
        assert_eq!(pick_months(36, None, false), 36);
    }

    #[test]
    fn settings_follow_the_household_until_set() {
        let h = Household {
            remind: vec![60, 14],
            hour: 18,
            soon_days: 45,
            new_place: "household".into(),
            ..Household::default()
        };
        let mut p = Prefs::default();
        assert_eq!(p.remind_days(&h), [60, 14]);
        assert_eq!(p.remind_hour(&h), 18);
        assert_eq!(p.soon_days(&h), 45);
        assert_eq!(p.new_place(&h), "household");
        assert_eq!(
            (p.sort(), p.filter(), p.scan_as(), p.scan_edges()),
            ("ends".into(), "all".into(), "pdf".into(), true)
        );
        p.values.insert("remind_days".into(), json!("30,7"));
        assert_eq!(p.remind_days(&h), [30, 7]);
        p.use_household();
        assert_eq!(p.remind_days(&h), [60, 14]);
    }

    #[test]
    fn reminder_settings_between_devices() {
        let h = Household::default();
        let mut a = Prefs::default();
        let theirs = o(
            json!({"kind": "prefs", "own": true, "remind": [7, 30, 7], "hour": 20, "soonDays": 14,
            "expired": false, "claimDays": 0, "whose": "all", "updated": 5}),
        );
        assert!(a.take_reminders(&theirs));
        assert_eq!(a.remind_days(&h), [30, 7]);
        assert_eq!(a.remind_hour(&h), 20);
        assert_eq!(a.claim_days(&h), 0);
        assert_eq!(a.remind_whose(), "all");
        // older ones aren't taken
        assert!(!a.take_reminders(&theirs));
        let back = a.reminders_json(&h);
        assert_eq!(back["remind"], json!([30, 7]));
        assert_eq!(back["updated"], json!(5));
        // theirs follow the household: so do these
        assert!(a.take_reminders(&o(json!({"own": false, "updated": 9}))));
        assert!(!a.own_reminders());
        assert_eq!(a.remind_hour(&h), 9);
    }

    #[test]
    fn settings_files_are_checked() {
        let file = o(
            json!({"sort": "price", "filter": "nonsense", "remind_days": "30,7", "remind_hour": "9",
            "scan_as": "jpeg", "scan_edges": false, "warracker_url": "https://x", "new_place": "phone"}),
        );
        let c = checked(&file);
        assert_eq!(c.get("sort"), Some(&json!("price")));
        assert!(c.get("filter").is_none());
        assert!(c.get("remind_hour").is_none());
        assert!(c.get("warracker_url").is_none());
        assert_eq!(c.get("scan_as"), Some(&json!("jpeg")));
        assert_eq!(c.len(), 5);
    }
}
