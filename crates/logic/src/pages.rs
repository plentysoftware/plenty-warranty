//! Warranty's own Settings pages (handover §7) and what Plenty Core's shared pages need from Warranty: the main page
//! in the fixed order (Plenty Connect, Other ways to sync; Your data, Backups, Recycle bin; **Warranty**: New
//! warranties, Warranty list, Receipts; Notifications; Permissions; Look and feel with Make it yours's Widgets
//! first; Privacy and security with What leaves this phone; Help, Send feedback and About).

use plenty_ui::settings::{make, App, Need, NeedGroup, Page, Row, Section, Value};
use warranty::remind::REMIND_ME;
use warranty::settings::{Household, LENGTH_CHOICES, PLACES, SOON_CHOICES, SORTS};

use crate::keep::Kept;
use crate::{fill, w};

/// New warranties.
pub const NEW: &str = "wr_s_new";
/// Warranty list.
pub const LIST: &str = "wr_s_list";
/// Receipts.
pub const RECEIPTS: &str = "wr_s_receipts";

/// What Settings' main page holds (Plenty Core builds it in the fixed order).
pub fn app() -> App {
    App {
        name: w("app_launcher_name"),
        description: w("wr_settings_desc"),
        connect: true,
        other_sync: true,
        backups: true,
        bin: true,
        own: vec![make::section(
            Some(&w("app_home_name")),
            vec![
                make::opens(&w("wr_s_new"), "checklist", NEW),
                make::opens(&w("wr_s_list"), "sort", LIST),
                make::opens(&w("wr_s_receipts"), "receipt", RECEIPTS),
            ],
        )],
        notifications: true,
        permissions: true,
        advanced: false,
        help_page: Some("https://github.com/plentysoftware/plenty-warranty#help".into()),
        version: crate::VERSION.into(),
        home_assistant: false,
        widgets: vec![
            make::action(&w("wr_add_widget"), None, "wr_add_widget", None, false),
            make::note(&w("wr_shortcuts_note")),
        ],
        bottom_bar: true,
        // Warranty's export takes a password; it carries no Plenty Connect details (the alignment findings)
        export: plenty_ui::settings::Export {
            password: true,
            connect: false,
        },
    }
}

/// The crates About thanks (handover §4 #16, §11), and the ideas and formats.
pub fn credits() -> Vec<String> {
    let mut v: Vec<String> = [
        "Slint",
        "jiff",
        "serde_json",
        "scraper (html5ever)",
        "regex",
        "zip",
        "flate2",
        "sha2",
        "base64",
        "image",
        "pdf-writer",
        "ureq",
        "rustls",
        "zxing-android-embedded",
    ]
    .iter()
    .map(|s| (*s).to_string())
    .collect();
    v.push(w("wr_credit_warracker"));
    v.push(w("wr_credit_schema"));
    v
}

fn months_words(m: i64) -> String {
    if m == 0 {
        w("wr_length_none")
    } else {
        warranty::say::months(m)
    }
}

fn days_words(days: &[i64]) -> String {
    if days.is_empty() {
        w("wr_remind_none")
    } else {
        warranty::say::reminders(days)
    }
}

fn list_text(days: &[i64]) -> String {
    days.iter()
        .map(i64::to_string)
        .collect::<Vec<_>>()
        .join(",")
}

fn place_words(p: &str) -> String {
    match p {
        "household" => w("wr_household"),
        "phone" => w("wr_phone_only"),
        _ => w("wr_s_place_mine"),
    }
}

/// Whether the person is joined and an admin, for the "For everyone (admins)" parts.
#[derive(Debug, Clone, Copy, Default)]
pub struct Joined {
    /// Joined to Plenty Connect.
    pub joined: bool,
    /// An admin of the household.
    pub admin: bool,
}

/// What the phone allows, for Notifications and Permissions.
#[derive(Debug, Clone, Copy, Default)]
pub struct Allowed {
    /// Notifications.
    pub notifications: bool,
    /// The camera.
    pub camera: bool,
}

fn household(k: &Kept) -> Household {
    k.state.server.household()
}

fn new_page(k: &Kept, j: Joined) -> Page {
    let h = household(k);
    let p = &k.state.prefs;
    let mut months: Vec<(Value, String)> = Vec::new();
    if j.joined {
        months.push((
            Value::Int(warranty::settings::HOUSEHOLD_MONTHS),
            fill(
                "wr_s_length_household",
                &[&months_words(h.default_months.unwrap_or(12))],
            ),
        ));
    }
    for m in LENGTH_CHOICES {
        months.push((Value::Int(m), months_words(m)));
    }
    let own = p.own_months();
    if own > 0 && !LENGTH_CHOICES.contains(&own) {
        months.push((Value::Int(own), months_words(own)));
    }
    let chosen = if !j.joined && own == warranty::settings::HOUSEHOLD_MONTHS {
        12
    } else {
        own
    };
    let mut rows = vec![make::choice(
        &w("wr_s_length"),
        Some(&w("wr_s_length_info")),
        "default_months",
        months,
        Value::Int(chosen),
    )];
    if j.joined {
        rows.push(make::choice(
            &w("wr_s_place"),
            Some(&w("wr_s_place_info")),
            "new_place",
            PLACES
                .iter()
                .map(|x| (Value::Text((*x).into()), place_words(x)))
                .collect(),
            Value::Text(p.new_place(&h)),
        ));
    }
    let mut sections = vec![make::section(None, rows)];
    if j.joined && j.admin {
        sections.push(make::section(
            Some(&w("wr_section_household")),
            vec![
                make::note(&w("wr_household_new_note")),
                make::choice(
                    &w("wr_s_length"),
                    Some(&w("wr_household_length_info")),
                    "hh_default_months",
                    LENGTH_CHOICES
                        .iter()
                        .filter(|m| **m > 0)
                        .map(|m| (Value::Int(*m), months_words(*m)))
                        .collect(),
                    Value::Int(h.default_months.unwrap_or(12)),
                ),
                make::choice(
                    &w("wr_s_place"),
                    Some(&w("wr_household_place_info")),
                    "hh_new_place",
                    ["private", "household"]
                        .iter()
                        .map(|x| (Value::Text((*x).into()), place_words(x)))
                        .collect(),
                    Value::Text(h.new_place.clone()),
                ),
            ],
        ));
    }
    make::page(NEW, &w("wr_s_new"), &w("wr_s_new_desc"), sections)
}

fn soon_choices() -> Vec<(Value, String)> {
    SOON_CHOICES
        .iter()
        .map(|d| (Value::Int(*d), warranty::words::count("wr_days", *d)))
        .collect()
}

fn list_page(k: &Kept, j: Joined) -> Page {
    let h = household(k);
    let p = &k.state.prefs;
    let mut sections = vec![make::section(
        None,
        vec![
            make::choice(
                &w("wr_s_sort"),
                None,
                "sort",
                SORTS
                    .iter()
                    .map(|s| (Value::Text((*s).into()), warranty::views::sort_name(s)))
                    .collect(),
                Value::Text(p.sort()),
            ),
            make::choice(
                &w("wr_s_soon"),
                Some(&w("wr_s_soon_info")),
                "soon_days",
                soon_choices(),
                Value::Int(p.soon_days(&h)),
            ),
        ],
    )];
    if j.joined && j.admin {
        sections.push(make::section(
            Some(&w("wr_section_household")),
            vec![
                make::note(&w("wr_household_soon_note")),
                make::choice(
                    &w("wr_s_list_household_soon"),
                    None,
                    "hh_soon_days",
                    soon_choices(),
                    Value::Int(h.soon_days),
                ),
            ],
        ));
    }
    make::page(LIST, &w("wr_s_list"), &w("wr_s_list_desc"), sections)
}

fn receipts_page(k: &Kept) -> Page {
    let p = &k.state.prefs;
    make::page(
        RECEIPTS,
        &w("wr_s_receipts"),
        &w("wr_s_receipts_desc"),
        vec![make::section(
            None,
            vec![
                make::choice(
                    &w("wr_s_scan_as"),
                    Some(&w("wr_s_scan_as_info")),
                    "scan_as",
                    vec![
                        (Value::Text("pdf".into()), w("wr_s_scan_as_pdf")),
                        (Value::Text("jpeg".into()), w("wr_s_scan_as_jpeg")),
                    ],
                    Value::Text(p.scan_as()),
                ),
                make::toggle(
                    &w("wr_s_scan_edges"),
                    Some(&w("wr_s_scan_edges_info")),
                    "scan_edges",
                    p.scan_edges(),
                    None,
                ),
                make::note(&w("wr_s_receipts_note")),
            ],
        )],
    )
}

fn remind_rows(
    prefix: &'static [&'static str; 5],
    days: &[i64],
    hour: i64,
    expired: bool,
    claim: i64,
) -> Vec<Row> {
    let [k_days, k_hour, k_expired, k_claim, _] = *prefix;
    vec![
        make::choice(
            &w("wr_n_days"),
            Some(&w("wr_n_days_info")),
            k_days,
            REMIND_ME
                .iter()
                .map(|d| (Value::Text(list_text(d)), days_words(d)))
                .collect(),
            Value::Text(list_text(days)),
        ),
        make::choice(
            &w("wr_n_hour"),
            Some(&w("wr_n_hour_info")),
            k_hour,
            (6..=21)
                .map(|h| {
                    let shown = match h {
                        12 => "12:00 pm".to_string(),
                        h if h > 12 => format!("{}:00 pm", h - 12),
                        h => format!("{h}:00 am"),
                    };
                    (Value::Int(h), shown)
                })
                .collect(),
            Value::Int(hour),
        ),
        make::toggle(
            &w("wr_n_expired"),
            Some(&w("wr_n_expired_info")),
            k_expired,
            expired,
            None,
        ),
        make::choice(
            &w("wr_n_claims"),
            Some(&w("wr_n_claims_info")),
            k_claim,
            warranty::remind::CLAIM_CHOICES
                .iter()
                .map(|d| {
                    (
                        Value::Int(*d),
                        if *d == 0 {
                            w("wr_never")
                        } else {
                            warranty::words::count("wr_every_days", *d)
                        },
                    )
                })
                .collect(),
            Value::Int(claim),
        ),
    ]
}

const OWN_KEYS: [&str; 5] = [
    "remind_days",
    "remind_hour",
    "remind_expired",
    "claim_days",
    "",
];
const HH_KEYS: [&str; 5] = [
    "hh_remind_days",
    "hh_remind_hour",
    "hh_remind_expired",
    "hh_claim_days",
    "",
];

fn notifications_page(k: &Kept, a: Allowed, j: Joined) -> Page {
    let h = household(k);
    let p = &k.state.prefs;
    let mut rows = Vec::new();
    if j.joined && !p.own_reminders() {
        rows.push(make::note(&w("wr_using_household")));
    }
    if !a.notifications {
        rows.push(make::action(
            &w("plenty_core_allow_notifications"),
            Some(&w("wr_perm_notifications_why")),
            "notifications",
            None,
            false,
        ));
    }
    rows.extend(remind_rows(
        &OWN_KEYS,
        &p.remind_days(&h),
        p.remind_hour(&h),
        p.remind_expired(&h),
        p.claim_days(&h),
    ));
    if j.joined {
        rows.push(make::choice(
            &w("wr_n_whose"),
            Some(&w("wr_n_whose_info")),
            "remind_whose",
            vec![
                (Value::Text("mine".into()), w("wr_n_whose_mine")),
                (Value::Text("all".into()), w("wr_n_whose_all")),
            ],
            Value::Text(p.remind_whose()),
        ));
        if p.own_reminders() {
            rows.push(make::action(
                &w("wr_n_use_household"),
                Some(&w("wr_n_use_household_info")),
                "wr_use_household",
                None,
                false,
            ));
        }
    }
    rows.push(make::note(&w("wr_own_reminders_note")));
    let mut own = vec![Section {
        label: Some(w("wr_section_reminders")),
        rows,
    }];
    if j.joined && j.admin {
        let mut hh = vec![make::note(&w("wr_household_note"))];
        hh.extend(remind_rows(
            &HH_KEYS,
            &h.remind,
            h.hour,
            h.expired,
            h.claim_days,
        ));
        own.push(make::section(Some(&w("wr_section_household")), hh));
    }
    let mut page = plenty_ui::settings::notifications(own, true);
    page.description = w("wr_notify_desc");
    page
}

/// One of Warranty's own pages, or one of the shared pages Warranty fills (Notifications, Permissions).
pub fn page(k: &Kept, id: &str, a: Allowed, j: Joined) -> Option<Page> {
    match id {
        NEW => Some(new_page(k, j)),
        LIST => Some(list_page(k, j)),
        RECEIPTS => Some(receipts_page(k)),
        plenty_ui::settings::ids::NOTIFICATIONS => Some(notifications_page(k, a, j)),
        plenty_ui::settings::ids::PERMISSIONS => Some(plenty_ui::settings::permissions_grouped(
            &[NeedGroup {
                label: w("app_home_name"),
                needs: vec![
                    Need {
                        id: "notifications",
                        title: w("plenty_perm_notifications"),
                        why: w("wr_perm_notifications_why"),
                        allowed: a.notifications,
                    },
                    Need {
                        id: "camera",
                        title: w("plenty_perm_camera"),
                        why: w("wr_perm_camera_why"),
                        allowed: a.camera,
                    },
                ],
            }],
            None,
        )),
        _ => None,
    }
}

/// Your data's own parts (handover §7.5): Bring in (From a Warracker server, a spreadsheet, a backup) and Save out
/// (a spreadsheet, a backup, the list on paper).
pub fn your_data() -> Vec<Section> {
    vec![
        make::section(
            Some(&w("wr_section_bring_in")),
            vec![
                make::chooser_row(
                    &w("wr_from_warracker"),
                    &w("wr_from_warracker_info"),
                    "import",
                    "wr_from_warracker",
                ),
                make::chooser_row(
                    &w("wr_from_sheet"),
                    &w("wr_from_sheet_info"),
                    "import",
                    "wr_from_sheet",
                ),
                make::chooser_row(
                    &w("wr_from_backup"),
                    &w("wr_from_backup_info"),
                    "import",
                    "wr_from_backup",
                ),
            ],
        ),
        make::section(
            Some(&w("wr_section_save_out")),
            vec![
                make::chooser_row(
                    &w("wr_to_sheet"),
                    &w("wr_to_sheet_info"),
                    "export",
                    "wr_to_sheet",
                ),
                make::chooser_row(
                    &w("wr_to_backup"),
                    &w("wr_to_backup_info"),
                    "export",
                    "wr_to_backup",
                ),
                make::chooser_row(&w("wr_to_pdf"), &w("wr_to_pdf_info"), "export", "wr_to_pdf"),
            ],
        ),
    ]
}

/// Privacy and security: Plenty Core's page, then **What leaves this phone** (0.20.4's words, naming the scanner).
pub fn privacy(k: &Kept, online: &[Row]) -> Page {
    privacy_on(
        k,
        plenty_ui::settings::privacy(
            k.state.lock.on,
            k.state.lock.after_ms,
            k.state.shared.hide_screens,
            online,
        ),
    )
}

/// Warranty's What leaves your phone added to Plenty Core's Privacy and security page, which already holds the
/// privacy round's rows Warranty turns on ([`pieces`]).
pub fn privacy_on(_k: &Kept, mut p: Page) -> Page {
    p.sections.push(Section {
        label: Some(w("wr_section_leaves")),
        rows: vec![make::note(&w("wr_privacy"))],
    });
    p
}

/// The privacy round's pieces Warranty turns on (Plenty Core's docs/PRIVACY-ROUND.md): Share privately and plain
/// file names for receipts, photos and documents shared, and, as Warranty goes online for Find my product, offline
/// mode, a proxy or Tor, and What this app sent. Not Lock exports: backups already take the backup password.
pub fn pieces() -> plenty_ui::privacy::Pieces {
    plenty_ui::privacy::Pieces {
        share_privately: true,
        plain_names: true,
        offline: true,
        proxy: true,
        sent: true,
        ..Default::default()
    }
}

/// Privacy's Going online rows: each address the app can reach (handover §3), and what for.
pub fn online() -> Vec<Row> {
    vec![
        make::note(&w("wr_online_connect")),
        make::note(&w("wr_online_find")),
        make::note(&w("wr_online_warracker")),
    ]
}

/// What this app sends, for Plenty Connect's page: (kind, words, on).
pub fn kinds(k: &Kept) -> Vec<(String, String, bool)> {
    vec![
        (
            "warranties".into(),
            w("wr_sync_kind"),
            k.state.own.send_warranties,
        ),
        (
            "settings".into(),
            w("wr_section_reminders"),
            k.state.own.send_settings,
        ),
    ]
}

/// What happened when a setting was set from a page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Set {
    /// Not Warranty's (a shared setting).
    NotMine,
    /// Saved here.
    Saved,
    /// The household's: the app sends `household` (its JSON) to the server.
    Household(serde_json::Value),
}

fn as_json(v: &Value) -> serde_json::Value {
    match v {
        Value::Bool(b) => serde_json::json!(b),
        Value::Int(i) => serde_json::json!(i),
        Value::Text(s) => serde_json::json!(s),
    }
}

/// Sets one of Warranty's own settings from a page (reminder ones turn on your own reminders).
pub fn set(k: &mut Kept, key: &str, v: &Value, now_ms: i64) -> Set {
    if let Some(hk) = key.strip_prefix("hh_") {
        let mut h = household(k);
        match (hk, v) {
            ("default_months", Value::Int(m)) => h.default_months = Some(*m),
            ("new_place", Value::Text(s)) => h.new_place = s.clone(),
            ("soon_days", Value::Int(d)) => h.soon_days = *d,
            ("remind_days", Value::Text(s)) => {
                h.remind = warranty::remind::parse(Some(s.as_str())).unwrap_or_default()
            }
            ("remind_hour", Value::Int(x)) => h.hour = *x,
            ("remind_expired", Value::Bool(b)) => h.expired = *b,
            ("claim_days", Value::Int(d)) => h.claim_days = *d,
            _ => return Set::NotMine,
        }
        let json = h.to_json();
        k.state.server.household_defaults = Some(json.to_string());
        let _ = k.save_state();
        return Set::Household(json);
    }
    if !warranty::settings::defaults()
        .iter()
        .any(|(d, _)| *d == key)
    {
        return Set::NotMine;
    }
    let reminders = warranty::settings::REMINDER_KEYS.contains(&key);
    if reminders && !k.state.prefs.own_reminders() {
        // the first change of your own starts from the household's, as 0.20.4
        let h = household(k);
        let current = k.state.prefs.reminders_json(&h);
        if let Some(o) = current.as_object() {
            k.state.prefs.take_reminders(o);
        }
        k.state
            .prefs
            .values
            .insert("own_reminders".into(), serde_json::json!(true));
    }
    k.state.prefs.values.insert(key.into(), as_json(v));
    if reminders {
        k.state.prefs.touch_reminders(now_ms);
    }
    let _ = k.save_state();
    Set::Saved
}

/// Use the household's settings again.
pub fn use_household(k: &mut Kept, now_ms: i64) {
    k.state.prefs.use_household();
    k.state.prefs.touch_reminders(now_ms);
    let _ = k.save_state();
}

/// Reset all settings: Warranty's back to their defaults (warranties stay).
pub fn reset(k: &mut Kept) {
    k.state.prefs = warranty::settings::Prefs::new(serde_json::Map::new());
    k.state.shared = plenty_ui::shared::Shared::default();
    let _ = k.save_state();
}

#[cfg(test)]
mod tests {
    use super::*;

    fn titles(p: &Page) -> Vec<String> {
        p.sections
            .iter()
            .flat_map(|s| &s.rows)
            .map(|r| r.title().to_string())
            .collect()
    }

    #[test]
    fn the_privacy_pieces_warranty_turns_on() {
        let p = pieces();
        assert!(p.share_privately && p.plain_names && p.offline && p.proxy && p.sent);
        assert!(!p.clipboard && !p.rough_location && !p.private_notifications);
        assert!(!app().export.connect);
    }

    #[test]
    fn the_main_page_and_own_pages() {
        let main = plenty_ui::settings::main(&app());
        let t = titles(&main);
        let at = |x: &str| t.iter().position(|y| y == x).unwrap();
        assert!(at("Your data") < at("New warranties"));
        assert!(at("New warranties") < at("Warranty list"));
        assert!(at("Warranty list") < at("Receipts"));
        let dir = tempfile::tempdir().unwrap();
        let mut k = Kept::open(dir.path()).unwrap();
        let j = Joined::default();
        let n = page(&k, NEW, Allowed::default(), j).unwrap();
        assert!(titles(&n).iter().any(|x| x == "Usual warranty"));
        assert!(!titles(&n).iter().any(|x| x == "New warranties go"));
        let r = page(&k, RECEIPTS, Allowed::default(), j).unwrap();
        assert!(titles(&r).iter().any(|x| x == "Find the edges"));
        assert_eq!(
            set(&mut k, "scan_as", &Value::Text("jpeg".into()), 1),
            Set::Saved
        );
        assert_eq!(k.state.prefs.scan_as(), "jpeg");
        assert_eq!(set(&mut k, "remind_hour", &Value::Int(8), 1), Set::Saved);
        assert!(k.state.prefs.own_reminders());
        assert_eq!(
            set(&mut k, "plenty_bold", &Value::Bool(true), 1),
            Set::NotMine
        );
        assert!(matches!(
            set(&mut k, "hh_soon_days", &Value::Int(14), 1),
            Set::Household(_)
        ));
        assert_eq!(k.state.server.household().soon_days, 14);
    }
}
