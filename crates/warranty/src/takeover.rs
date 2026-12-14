//! The takeover of 0.20.4's files (handover §9.1): read once, checked, and moved into Plenty Core's store by the app
//! logic. The old files are only read, never changed; damaged copies (`warranties.damaged.*.json`) are never read.
//!
//! - `files/warranties.json`: every warranty, every field kept.
//! - `files/attachments/<8 characters of id>.<ext>`: the files, moved into the store by hash (SHA-256, base64url).
//! - `files/warranty_remote_deletes.txt`: server deletes not yet sent (sent on the first sync).
//! - `shared_prefs/warranty_prefs.xml`: the settings (the same keys), with 0.20.0's move of server keys honoured.
//! - `shared_prefs/warranty_server.xml`: this phone's server state and the Warracker address.
//! - `shared_prefs/warranty_uploads.xml`: file hashes still to send.
//! - `shared_prefs/warranty_told.xml`: the reminders already said, so nobody hears one twice.
//! - the recycle bin's `warranty` entries: brought back as 0.20.4 brought them back.

use std::collections::HashSet;

use serde_json::{Map, Value};

use crate::record::{Ctx, Warranty};
use crate::settings::{self, Server};

/// 0.20.4's warranties file, in the app's `files` folder.
pub const WARRANTIES_FILE: &str = "warranties.json";
/// 0.20.4's files folder, in the app's `files` folder.
pub const ATTACHMENTS: &str = "attachments";
/// Deletes still to send.
pub const REMOTE_DELETES: &str = "warranty_remote_deletes.txt";
/// The bin kind 0.20.4 used (kept, so old entries can be brought back).
pub const BIN_KIND: &str = "warranty";
/// The new bin kinds (handover §4 #9).
pub const BIN_CLAIM: &str = "warranty_claim";
/// A file in the bin.
pub const BIN_FILE: &str = "warranty_file";
/// The most the warranties file may be.
pub const MAX_JSON: usize = 64 * 1024 * 1024;

/// The warranties in 0.20.4's file. `None` when it's damaged (left as it is: nothing is taken, and it's never
/// written over).
pub fn warranties(text: &str, ctx: &Ctx) -> Option<Vec<Warranty>> {
    if text.len() > MAX_JSON {
        return None;
    }
    let v: Value = serde_json::from_str(text).ok()?;
    let a = v.as_array()?;
    Some(
        a.iter()
            .filter_map(Value::as_object)
            .map(|o| Warranty::from_json(o, ctx))
            .collect(),
    )
}

/// Each file to move into the store: the warranty, the file's id, and its name in `attachments/` (only names that
/// are safe, never a path).
pub fn files_to_move(list: &[Warranty]) -> Vec<(String, String, String)> {
    let mut out = Vec::new();
    for x in list {
        for a in x.all_files() {
            if !a.file.is_empty()
                && !a.file.contains(['/', '\\'])
                && a.file != "."
                && a.file != ".."
            {
                out.push((x.id.clone(), a.id.clone(), a.file.clone()));
            }
        }
    }
    out
}

/// Gives each file its hash once moved (`hash_of(file name)`: the store's hash of what was in it, or `None` when
/// the file wasn't there). A file only on the server keeps the hash it had.
pub fn set_hashes(list: &mut [Warranty], hash_of: &dyn Fn(&str) -> Option<String>) {
    for x in list.iter_mut() {
        let set = |a: &mut crate::record::Attachment| {
            if a.file.is_empty() {
                return;
            }
            if let Some(h) = hash_of(&a.file) {
                a.hash = h;
            }
        };
        x.files.iter_mut().for_each(set);
        for c in &mut x.claims {
            c.files.iter_mut().for_each(set);
        }
    }
}

/// The server deletes still to send.
pub fn remote_deletes(text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for l in text.lines().map(str::trim).filter(|l| !l.is_empty()) {
        if !out.iter().any(|x| x == l) {
            out.push(l.to_string());
        }
    }
    out
}

/// 0.20.4's settings as the settings file's values (typed, as read by Plenty Core's prefs reader): its own keys only,
/// each of its kind; server keys and the old Warranty currency left out (0.20.0 moved them).
pub fn settings_values(prefs: &Map<String, Value>) -> Map<String, Value> {
    settings::checked(prefs)
        .into_iter()
        .filter(|(k, _)| !matches!(k.as_str(), "scan_as" | "scan_edges"))
        .collect()
}

/// The old Warranty currency (before 0.20.0), when it's to become Format's currency choice.
pub fn old_currency(prefs: &Map<String, Value>) -> Option<String> {
    let c = crate::money::code(prefs.get("currency")?.as_str()?);
    (!c.is_empty()).then_some(c)
}

/// This phone's server state: `warranty_server`, plus any server keys still in `warranty_prefs` from before 0.20.0.
pub fn server(server: &Map<String, Value>, prefs: &Map<String, Value>) -> Server {
    let get = |k: &str| server.get(k).or_else(|| prefs.get(k));
    let text = |k: &str| get(k).and_then(Value::as_str).map(String::from);
    Server {
        household_defaults: text("household_defaults"),
        is_admin: get("is_admin").and_then(Value::as_bool).unwrap_or(false),
        warracker_url: text("warracker_url").unwrap_or_default(),
        warracker_user: text("warracker_user").unwrap_or_default(),
    }
}

/// The reminders already said (`warranty_told`'s `keys` string set).
pub fn told(keys: &[String]) -> HashSet<String> {
    keys.iter().cloned().collect()
}

/// File hashes still to send (`warranty_uploads`: each hash set to true).
pub fn uploads(prefs: &Map<String, Value>) -> Vec<String> {
    prefs
        .iter()
        .filter(|(k, v)| crate::record::is_hash(k) && v.as_bool() == Some(true))
        .map(|(k, _)| k.clone())
        .collect()
}

/// A warranty brought back from the recycle bin (0.20.4's `restore`): as a new one of yours (the server's copy went
/// when it was deleted), with a new id if one with its id is here.
pub fn from_bin(data: &str, here: &dyn Fn(&str) -> bool, ctx: &Ctx) -> Option<Warranty> {
    let v: Value = serde_json::from_str(data).ok()?;
    let mut x = Warranty::from_json(v.as_object()?, ctx);
    let mine = x.is_mine();
    x.place.remote.clear();
    x.place.rev = 0;
    x.place.dirty = false;
    x.place.owner.clear();
    x.place.owner_id.clear();
    x.place.view_only = false;
    if !mine {
        x.place.share = "private".into();
    }
    if here(&x.id) {
        x.id = ctx.new_id();
    }
    Some(x)
}

/// What a bin entry is called (0.20.4's: the name, then brand and model).
pub fn bin_words(x: &Warranty) -> (String, String) {
    let sub = [x.brand.as_str(), x.model.as_str()]
        .iter()
        .filter(|s| !s.is_empty())
        .copied()
        .collect::<Vec<_>>()
        .join(" ");
    (crate::say::name_of(x), sub)
}

/// The JSON of a kept record's text, for the bin (0.20.4 kept `toJson()`).
pub fn bin_data(x: &Warranty) -> String {
    x.to_json().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use jiff::civil::Date;
    use serde_json::json;

    fn ctx() -> Ctx {
        Ctx::new(Date::new(2026, 12, 15).unwrap(), 1_765_800_000_000, 13)
    }

    /// A warranties.json exactly as 0.20.4 wrote it (Android's org.json: `\/` for slashes, its key order).
    const OLD: &str = include_str!("../tests/vectors/warranties-0.20.4.json");

    #[test]
    fn reads_0_20_4s_file() {
        let c = ctx();
        let list = warranties(OLD, &c).unwrap();
        assert_eq!(list.len(), 3);
        let wm = &list[0];
        assert_eq!(wm.name, "Washing machine");
        assert_eq!(wm.price, Some(114_900));
        assert_eq!(wm.url, "https://www.thegoodguys.com.au/lg-wv9");
        assert_eq!(wm.files[0].mime, "application/pdf");
        assert_eq!(wm.files[0].file, "3f1c2a9b.pdf");
        assert_eq!(wm.claims[0].status, "In Progress");
        assert_eq!(wm.claims[0].follow_up, "");
        assert_eq!(wm.remind, None);
        assert_eq!(
            wm.place.remote,
            "dev_IeapgNCy.3f1c2a9b-0000-4000-8000-000000000001"
        );
        assert_eq!(wm.place.rev, 12);
        let pan = &list[1];
        assert!(pan.lifetime);
        assert!(pan.place.phone_only);
        assert_eq!(pan.remind, Some(vec![]));
        let theirs = &list[2];
        assert_eq!(theirs.place.owner, "Emily");
        assert!(theirs.place.view_only);
        assert_eq!(theirs.files[0].file, "");
        assert_eq!(
            theirs.files[0].hash,
            "Zm9vYmFyZm9vYmFyZm9vYmFyZm9vYmFyZm9vYmFyZm8"
        );
        // written back, every field is as it was (only the slashes are written plainly)
        for (x, o) in list.iter().zip(
            serde_json::from_str::<Value>(OLD)
                .unwrap()
                .as_array()
                .unwrap(),
        ) {
            let mut back = x.to_json();
            for c in back["claims"].as_array_mut().unwrap() {
                c.as_object_mut().unwrap().remove("followUp");
            }
            for (k, v) in o.as_object().unwrap() {
                assert_eq!(back.get(k), Some(v), "{k} of {}", x.name);
            }
        }
        assert!(warranties("[{\"name\": ", &c).is_none());
    }

    #[test]
    fn files_move_by_hash() {
        let c = ctx();
        let mut list = warranties(OLD, &c).unwrap();
        let moving = files_to_move(&list);
        assert_eq!(moving.len(), 3, "{moving:?}");
        set_hashes(&mut list, &|f| {
            (f == "3f1c2a9b.pdf").then(|| "h".repeat(43))
        });
        assert_eq!(list[0].files[0].hash, "h".repeat(43));
        assert_eq!(
            list[2].files[0].hash,
            "Zm9vYmFyZm9vYmFyZm9vYmFyZm9vYmFyZm9vYmFyZm8"
        );
    }

    #[test]
    fn settings_server_and_told() {
        let prefs = json!({"sort": "name", "remind_days": "60,14", "own_reminders": true, "remind_hour": 8,
            "currency": "NZD", "is_admin": true, "warracker_url": "https://w.lan", "bogus": 1});
        let prefs = prefs.as_object().unwrap();
        let s = settings_values(prefs);
        assert_eq!(s.len(), 4);
        assert_eq!(old_currency(prefs).as_deref(), Some("NZD"));
        let srv = server(
            json!({"household_defaults": "{\"hour\":18}"})
                .as_object()
                .unwrap(),
            prefs,
        );
        assert!(srv.is_admin);
        assert_eq!(srv.warracker_url, "https://w.lan");
        assert_eq!(srv.household().hour, 18);
        assert_eq!(remote_deletes("a\n\nb\na\n"), ["a", "b"]);
        let up = json!({"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa": true, "short": true});
        assert_eq!(uploads(up.as_object().unwrap()).len(), 1);
        assert!(told(&["w:2026-12-24:7".into()]).contains("w:2026-12-24:7"));
    }

    #[test]
    fn back_from_the_bin() {
        let c = ctx();
        let list = warranties(OLD, &c).unwrap();
        let data = bin_data(&list[2]);
        let back = from_bin(&data, &|id| id == list[2].id, &c).unwrap();
        assert_ne!(back.id, list[2].id);
        assert_eq!(back.place.owner, "");
        assert_eq!(back.place.share, "private");
        assert_eq!(back.place.remote, "");
        assert_eq!(
            bin_words(&list[0]),
            ("Washing machine".into(), "LG WV9".into())
        );
    }
}
