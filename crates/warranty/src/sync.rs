//! Plenty Connect (protocol v1 unchanged, handover §9.3): the `warranties` collection's records told apart by `kind`
//! (`warranty`, the new `receipt`, your `prefs`, the household's `defaults`), the ids, what goes up (0.20.4's
//! `data()`, `price` and `remind` as `null` when empty), what comes down and how it's kept, the server's answers,
//! restore onto this phone's name, and the server's refusals in plain words. The rounds themselves are Plenty Core's
//! (`plenty-sync`), run by the app logic.

use std::collections::HashMap;

use base64::Engine;
use serde_json::{json, Map, Value};
use sha2::{Digest, Sha256};

use crate::json::{self as j, Obj};
use crate::record::{kind_of, Attachment, Ctx, Place, Receipt, Warranty};
use crate::settings::HOUSEHOLD_ID;
use crate::words::{fill, w};

/// The collection.
pub const COLLECTION: &str = "warranties";
/// 0.20.4's pull marker (Plenty Core's shared takeover keeps it).
pub const PULL: &str = "warranties-v1";
/// This phone's reminder settings record is `<this phone's prefix>reminders`.
pub const REMINDERS_LOCAL_ID: &str = "reminders";
/// Changes go up in batches of this many.
pub const BATCH: usize = 200;

/// What a record from the server is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Kind {
    /// A warranty.
    Warranty,
    /// A receipt on its own (new).
    Receipt,
    /// Someone's reminder settings.
    Prefs,
    /// The household's settings.
    Defaults,
    /// Something this version doesn't know: left alone.
    Other(String),
}

/// A record's kind from its id and data (missing data: a delete).
pub fn kind(id: &str, data: Option<&Obj>) -> Kind {
    if id == HOUSEHOLD_ID {
        return Kind::Defaults;
    }
    if is_reminders(id, data) {
        return Kind::Prefs;
    }
    match data.map(kind_of).as_deref() {
        None | Some("warranty") => Kind::Warranty,
        Some("receipt") => Kind::Receipt,
        Some("prefs") => Kind::Prefs,
        Some("defaults") => Kind::Defaults,
        Some(k) => Kind::Other(k.to_string()),
    }
}

/// Whether a record is someone's reminder settings (not a warranty, and not the household's).
pub fn is_reminders(id: &str, data: Option<&Obj>) -> bool {
    id != HOUSEHOLD_ID
        && id.ends_with(&format!(".{REMINDERS_LOCAL_ID}"))
        && data.is_none_or(|d| j::opt_string(d, "kind") == "prefs")
}

/// The local id for a server id: this phone's own part, or `s` and 22 characters of its hash.
pub fn local_id_of(server_id: &str, my_prefix: &str) -> String {
    if let Some(rest) = server_id.strip_prefix(my_prefix) {
        return rest.to_string();
    }
    let h = Sha256::digest(server_id.as_bytes());
    let b = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(h);
    format!("s{}", b.get(..22).unwrap_or(&b))
}

/// The id a record goes up as: its server id, or this phone's prefix and its own id (110 at most).
pub fn remote_id(place: &Place, id: &str, my_prefix: &str) -> String {
    if place.remote.is_empty() {
        format!("{my_prefix}{}", j::take(id, 110))
    } else {
        place.remote.clone()
    }
}

/// Whether a share is more than private.
pub fn is_shared(share: &str) -> bool {
    !share.is_empty() && share != "private"
}

/// Who it's shared with, as the owner says it (only the owner says).
pub fn share_of(place: &Place) -> String {
    if place.is_mine() && is_shared(&place.share) {
        place.share.clone()
    } else {
        "private".into()
    }
}

/// Whether a record goes up: not This phone only, not view only, and new or changed.
pub fn goes_up(place: &Place) -> bool {
    !place.phone_only && !place.view_only && (place.remote.is_empty() || place.dirty)
}

fn change(id: &str, base: i64, share: Option<String>, data: Map<String, Value>) -> Value {
    let mut o = Map::new();
    o.insert("c".into(), json!(COLLECTION));
    o.insert("id".into(), json!(id));
    o.insert("base".into(), json!(base));
    if let Some(s) = share {
        o.insert("share".into(), json!(s));
    }
    o.insert("deleted".into(), json!(false));
    o.insert("data".into(), Value::Object(data));
    Value::Object(o)
}

/// A warranty's change.
pub fn warranty_change(x: &Warranty, my_prefix: &str) -> Value {
    change(
        &remote_id(&x.place, &x.id, my_prefix),
        x.place.rev,
        x.is_mine().then(|| share_of(&x.place)),
        x.data(false),
    )
}

/// A receipt's change.
pub fn receipt_change(r: &Receipt, my_prefix: &str) -> Value {
    change(
        &remote_id(&r.place, &r.id, my_prefix),
        r.place.rev,
        r.place.is_mine().then(|| share_of(&r.place)),
        r.data(false),
    )
}

/// Your reminder settings' change (private, on this phone's name).
pub fn prefs_change(reminders: &Value, my_prefix: &str) -> Value {
    let data = reminders.as_object().cloned().unwrap_or_default();
    change(
        &format!("{my_prefix}{REMINDERS_LOCAL_ID}"),
        0,
        Some("private".into()),
        data,
    )
}

/// The household's settings (admins only): owned by the household, everyone sees them.
pub fn household_change(defaults: &Value) -> Value {
    let mut c = change(
        HOUSEHOLD_ID,
        0,
        Some("household:view".into()),
        defaults.as_object().cloned().unwrap_or_default(),
    );
    if let Some(o) = c.as_object_mut() {
        o.insert("owner".into(), json!("household"));
    }
    c
}

/// A delete waiting to be sent (0.20.4 kept these in `warranty_remote_deletes.txt`).
pub fn delete_change(server_id: &str) -> Value {
    json!({"c": COLLECTION, "id": server_id, "base": 0, "deleted": true})
}

/// The sync body (`lastWins`, the changes).
pub fn body(changes: Vec<Value>) -> Value {
    json!({"lastWins": true, "changes": changes})
}

/// A pulled change as the app needs it.
#[derive(Debug, Clone, PartialEq)]
pub struct Down {
    /// The server id.
    pub id: String,
    /// Its rev.
    pub rev: i64,
    /// Whose (a person id, or "household").
    pub owner: String,
    /// Who it's shared with.
    pub share: String,
    /// Deleted (or no longer shared with this person).
    pub deleted: bool,
    /// Its data.
    pub data: Option<Obj>,
}

/// Whose it is, in words: "" for yours, "Household", their name, or "Someone".
pub fn owner_words(owner: &str, me: &str, names: &HashMap<String, String>) -> String {
    if owner == me {
        String::new()
    } else if owner == "household" {
        w("wr_household")
    } else {
        names.get(owner).cloned().unwrap_or_else(|| w("wr_someone"))
    }
}

/// What to do with a pulled warranty or receipt.
#[derive(Debug, Clone, PartialEq)]
pub enum Act<T> {
    /// Take it off this phone without the bin (it went from the server).
    Forget(String),
    /// Leave this phone's (a change still waiting to go up wins; or nothing new).
    Keep,
    /// Save it.
    Save(T),
}

fn place_down(ch: &Down, me: &str, can_edit: bool, names: &HashMap<String, String>) -> Place {
    Place {
        remote: ch.id.clone(),
        rev: ch.rev,
        dirty: false,
        owner: owner_words(&ch.owner, me, names),
        owner_id: ch.owner.clone(),
        share: ch.share.clone(),
        view_only: ch.owner != me && !can_edit,
        phone_only: false,
    }
}

fn keep_files(theirs: &mut [Attachment], here: &HashMap<String, String>) {
    for a in theirs {
        let key = if a.hash.is_empty() {
            a.id.clone()
        } else {
            a.hash.clone()
        };
        a.file = here.get(&key).cloned().unwrap_or_default();
    }
}

/// A pulled warranty (0.20.4's `warrantyDown`). `known`: the one here with that server id (or yours not yet sent,
/// by its id); `can_edit`: whether the share lets this person change it.
pub fn warranty_down(
    known: Option<&Warranty>,
    ch: &Down,
    me: &str,
    my_prefix: &str,
    can_edit: bool,
    names: &HashMap<String, String>,
    ctx: &Ctx,
) -> Act<Warranty> {
    let Some(data) = ch.data.as_ref().filter(|_| !ch.deleted) else {
        return known.map_or(Act::Keep, |k| Act::Forget(k.id.clone()));
    };
    if let Some(k) = known {
        if k.place.dirty || (k.place.rev >= ch.rev && k.place.remote == ch.id) {
            return Act::Keep;
        }
    }
    let mut theirs = Warranty::from_json(data, ctx);
    let here: HashMap<String, String> = known
        .map(|k| {
            k.all_files()
                .map(|a| {
                    (
                        if a.hash.is_empty() {
                            a.id.clone()
                        } else {
                            a.hash.clone()
                        },
                        a.file.clone(),
                    )
                })
                .collect()
        })
        .unwrap_or_default();
    keep_files(&mut theirs.files, &here);
    for c in &mut theirs.claims {
        keep_files(&mut c.files, &here);
    }
    theirs.id = known.map_or_else(|| local_id_of(&ch.id, my_prefix), |k| k.id.clone());
    theirs.place = place_down(ch, me, can_edit, names);
    Act::Save(theirs)
}

/// A pulled receipt on its own: the same rules as a warranty.
pub fn receipt_down(
    known: Option<&Receipt>,
    ch: &Down,
    me: &str,
    my_prefix: &str,
    can_edit: bool,
    names: &HashMap<String, String>,
    ctx: &Ctx,
) -> Act<Receipt> {
    let Some(data) = ch.data.as_ref().filter(|_| !ch.deleted) else {
        return known.map_or(Act::Keep, |k| Act::Forget(k.id.clone()));
    };
    if let Some(k) = known {
        if k.place.dirty || (k.place.rev >= ch.rev && k.place.remote == ch.id) {
            return Act::Keep;
        }
    }
    let mut theirs = Receipt::from_json(data, ctx);
    if let Some(k) = known {
        if k.file.hash == theirs.file.hash {
            theirs.file.file = k.file.file.clone();
        }
    }
    theirs.id = known.map_or_else(|| local_id_of(&ch.id, my_prefix), |k| k.id.clone());
    theirs.place = place_down(ch, me, can_edit, names);
    Act::Save(theirs)
}

/// The server's answer for one change.
#[derive(Debug, Clone, PartialEq)]
pub enum Answer {
    /// Kept, at this rev (and the share it settled on).
    Ok {
        /// The new rev.
        rev: i64,
        /// The share the server kept, if it said.
        share: Option<String>,
    },
    /// It was made view only for you: the server's copy comes down again.
    ViewOnly,
    /// The id is someone else's (a copy from another server): it goes up as a new one of yours.
    Taken,
    /// Too big, full, not allowed…: kept here, tried again next time, with the reason in words.
    Refused(String),
    /// No answer for it.
    Missing,
}

/// The server's reason in plain words: its own message, or this app's words for the codes it knows.
pub fn refusal(code: &str, message: &str) -> String {
    if !message.trim().is_empty() {
        return message.to_string();
    }
    w(match code {
        "full" => "wr_sync_full",
        "too-big" => "wr_sync_too_big",
        "private-only" => "wr_sync_private_only",
        _ => "wr_sync_refused",
    })
}

/// One result read.
pub fn answer(r: Option<&Value>) -> Answer {
    let Some(o) = r.and_then(Value::as_object) else {
        return Answer::Missing;
    };
    if o.get("ok").and_then(Value::as_bool) == Some(true) {
        return Answer::Ok {
            rev: j::opt_long(o, "rev", 0),
            share: o.get("share").and_then(Value::as_str).map(String::from),
        };
    }
    match o.get("error").and_then(Value::as_str) {
        Some("view-only") => Answer::ViewOnly,
        Some("taken") => Answer::Taken,
        Some(code) => Answer::Refused(refusal(code, &j::opt_string(o, "message"))),
        None => Answer::Missing,
    }
}

/// Applies an Ok answer to what's here: the server id and rev; still dirty when it changed again while going up.
pub fn sent(place: &mut Place, remote: &str, rev: i64, share: Option<String>, changed_since: bool) {
    place.remote = remote.to_string();
    place.rev = rev;
    place.dirty = changed_since;
    if let Some(s) = share {
        place.share = s;
    }
}

/// What to show for the warranties the server didn't keep: the first by name with its reason, and how many more.
pub fn summary(refused: &[(String, String)]) -> Option<String> {
    let (name, why) = refused.first()?;
    let first = if name.trim().is_empty() {
        fill("wr_sync_unnamed", &["", why])
    } else {
        fill("wr_sync_named", &[name.trim(), why])
    };
    let more = refused.len() - 1;
    if more == 0 {
        return Some(first);
    }
    let key = if more == 1 {
        "wr_sync_more#one"
    } else {
        "wr_sync_more#other"
    };
    Some(format!("{first} {}", fill(key, &[&more.to_string()])))
}

/// After leaving the server: what came from it and isn't yours goes; yours stay (now this phone's own).
pub fn after_leaving(list: Vec<Warranty>) -> Vec<Warranty> {
    list.into_iter()
        .filter(|x| x.place.remote.is_empty() || x.is_mine())
        .map(|mut x| {
            x.place.remote.clear();
            x.place.rev = 0;
            x.place.dirty = false;
            x
        })
        .collect()
}

/// Restore (Plenty Core's restore round): an old install's or old phone's warranty taken over as this phone's own,
/// named with this phone's prefix. `here`: the copy already here with that server id. Returns the local id and the
/// warranty to save.
pub fn restore_warranty(
    here: Option<&Warranty>,
    ch: &Down,
    own_prefix: &str,
    ctx: &Ctx,
) -> Option<(String, Warranty)> {
    let data = ch.data.as_ref()?;
    if kind(&ch.id, Some(data)) != Kind::Warranty {
        return None;
    }
    let local = here.map_or_else(|| local_id_of(&ch.id, own_prefix), |h| h.id.clone());
    let mut x = here
        .cloned()
        .unwrap_or_else(|| Warranty::from_json(data, ctx));
    x.id = local.clone();
    x.place = Place {
        remote: format!("{own_prefix}{local}"),
        rev: ch.rev,
        dirty: false,
        owner: String::new(),
        owner_id: ch.owner.clone(),
        share: ch.share.clone(),
        view_only: false,
        phone_only: false,
    };
    Some((local, x))
}

/// The same for a receipt on its own.
pub fn restore_receipt(
    here: Option<&Receipt>,
    ch: &Down,
    own_prefix: &str,
    ctx: &Ctx,
) -> Option<(String, Receipt)> {
    let data = ch.data.as_ref()?;
    if kind(&ch.id, Some(data)) != Kind::Receipt {
        return None;
    }
    let local = here.map_or_else(|| local_id_of(&ch.id, own_prefix), |h| h.id.clone());
    let mut r = here
        .cloned()
        .unwrap_or_else(|| Receipt::from_json(data, ctx));
    r.id = local.clone();
    r.place = Place {
        remote: format!("{own_prefix}{local}"),
        rev: ch.rev,
        dirty: false,
        owner: String::new(),
        owner_id: ch.owner.clone(),
        share: ch.share.clone(),
        view_only: false,
        phone_only: false,
    };
    Some((local, r))
}

/// The hashes of files that need to go up: every file of a record that goes to the server, not yet known there.
pub fn files_to_send<'a>(
    warranties: &'a [Warranty],
    receipts: &'a [Receipt],
    on_server: &dyn Fn(&str) -> bool,
) -> Vec<&'a Attachment> {
    let mut out: Vec<&Attachment> = Vec::new();
    let files = warranties
        .iter()
        .filter(|x| !x.place.phone_only && !x.place.view_only)
        .flat_map(|x| x.all_files())
        .chain(
            receipts
                .iter()
                .filter(|r| !r.place.phone_only && !r.place.view_only)
                .map(|r| &r.file),
        );
    for a in files {
        if !a.hash.is_empty() && !on_server(&a.hash) && !out.iter().any(|o| o.hash == a.hash) {
            out.push(a);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::record::RECEIPT;
    use jiff::civil::Date;

    fn ctx() -> Ctx {
        Ctx::new(Date::new(2026, 12, 5).unwrap(), 0, 8)
    }
    fn o(v: Value) -> Obj {
        v.as_object().cloned().unwrap()
    }

    // 0.20.4's Warranty0201Test, as vectors
    #[test]
    fn reminder_settings_are_known_by_their_name() {
        let prefs = o(json!({"kind": "prefs", "own": false, "updated": 1}));
        assert!(is_reminders("dev_IeapgNCy.reminders", Some(&prefs)));
        assert!(is_reminders("dev_IeapgNCy.reminders", None));
        assert!(!is_reminders(
            "dev_IeapgNCy.w1",
            Some(&o(json!({"kind": "warranty"})))
        ));
        assert!(!is_reminders(
            HOUSEHOLD_ID,
            Some(&o(json!({"kind": "defaults"})))
        ));
        assert!(!is_reminders(
            "dev_IeapgNCy.reminders",
            Some(&o(json!({"kind": "warranty"})))
        ));
        assert_eq!(
            prefs_change(&json!({"kind": "prefs"}), "dev_EvO-MaJF.")["id"],
            "dev_EvO-MaJF.reminders"
        );
    }

    #[test]
    fn kinds_and_ids() {
        assert_eq!(
            kind("x.1", Some(&o(json!({"kind": "receipt"})))),
            Kind::Receipt
        );
        assert_eq!(kind("x.1", Some(&o(json!({"name": "TV"})))), Kind::Warranty);
        assert_eq!(
            kind("x.1", Some(&o(json!({"kind": "lamp"})))),
            Kind::Other("lamp".into())
        );
        assert_eq!(kind(HOUSEHOLD_ID, None), Kind::Defaults);
        assert_eq!(local_id_of("dev_a.w1", "dev_a."), "w1");
        let other = local_id_of("dev_b.w1", "dev_a.");
        assert!(other.starts_with('s'));
        assert_eq!(other.len(), 23);
        assert_eq!(local_id_of("dev_b.w1", "dev_c."), other);
    }

    #[test]
    fn what_goes_up() {
        let c = ctx();
        let mut x = Warranty::new("w1", &c);
        x.name = "Kettle".into();
        let ch = warranty_change(&x, "dev_a.");
        assert_eq!(ch["id"], "dev_a.w1");
        assert_eq!(ch["share"], "private");
        assert_eq!(ch["data"]["price"], Value::Null);
        assert_eq!(ch["data"]["remind"], Value::Null);
        assert_eq!(ch["data"]["kind"], "warranty");
        assert!(goes_up(&x.place));
        x.place.phone_only = true;
        assert!(!goes_up(&x.place));
        x.place.phone_only = false;
        x.place.owner = "Emily".into();
        x.place.remote = "dev_s.w9".into();
        x.place.dirty = true;
        let theirs = warranty_change(&x, "dev_a.");
        assert_eq!(theirs["id"], "dev_s.w9");
        assert!(theirs.get("share").is_none());
        let h = household_change(&json!({"kind": "defaults"}));
        assert_eq!(
            (h["owner"].as_str(), h["share"].as_str()),
            (Some("household"), Some("household:view"))
        );
        assert_eq!(delete_change("dev_a.w1")["deleted"], true);
        let r = Receipt::new(
            "r1",
            Attachment::new("f", "a.pdf", RECEIPT, "application/pdf", 1),
            c.today,
            &c,
        );
        assert_eq!(receipt_change(&r, "dev_a.")["data"]["kind"], "receipt");
    }

    #[test]
    fn what_comes_down() {
        let c = ctx();
        let names: HashMap<String, String> = [("p2".to_string(), "Emily".to_string())]
            .into_iter()
            .collect();
        let data = o(
            json!({"kind": "warranty", "name": "Fridge", "files": [{"id": "f", "name": "r.pdf", "hash": "a".repeat(43)}]}),
        );
        let ch = Down {
            id: "dev_s.w1".into(),
            rev: 3,
            owner: "p2".into(),
            share: "household:view".into(),
            deleted: false,
            data: Some(data),
        };
        let Act::Save(x) = warranty_down(None, &ch, "p1", "dev_a.", false, &names, &c) else {
            panic!()
        };
        assert_eq!(x.place.owner, "Emily");
        assert!(x.place.view_only);
        assert_eq!(x.place.remote, "dev_s.w1");
        // nothing new in what this phone already has
        assert_eq!(
            warranty_down(Some(&x), &ch, "p1", "dev_a.", false, &names, &c),
            Act::Keep
        );
        // a change waiting here wins
        let mut dirty = x.clone();
        dirty.place.dirty = true;
        dirty.place.rev = 1;
        assert_eq!(
            warranty_down(Some(&dirty), &ch, "p1", "dev_a.", false, &names, &c),
            Act::Keep
        );
        let gone = Down {
            deleted: true,
            data: None,
            ..ch.clone()
        };
        assert_eq!(
            warranty_down(Some(&x), &gone, "p1", "dev_a.", false, &names, &c),
            Act::Forget(x.id.clone())
        );
        let household = Down {
            owner: "household".into(),
            ..ch
        };
        let Act::Save(h) = warranty_down(None, &household, "p1", "dev_a.", true, &names, &c) else {
            panic!()
        };
        assert_eq!(h.place.owner, "Household");
        assert!(!h.place.view_only);
    }

    #[test]
    fn answers_and_refusals_in_words() {
        assert_eq!(
            answer(Some(&json!({"ok": true, "rev": 7}))),
            Answer::Ok {
                rev: 7,
                share: None
            }
        );
        assert_eq!(
            answer(Some(&json!({"error": "view-only"}))),
            Answer::ViewOnly
        );
        assert_eq!(answer(Some(&json!({"error": "taken"}))), Answer::Taken);
        assert_eq!(
            answer(Some(&json!({"error": "full"}))),
            Answer::Refused("Your space on your Plenty Connect server is full, so it couldn't be saved there. It's kept on this phone and goes up once there's room.".into())
        );
        assert_eq!(
            answer(Some(&json!({"error": "too-big", "message": "Over 2 MB."}))),
            Answer::Refused("Over 2 MB.".into())
        );
        assert_eq!(answer(None), Answer::Missing);
        let one = summary(&[("Kettle".into(), "Too big.".into())]).unwrap();
        assert_eq!(one, "“Kettle”: Too big.");
        let three = summary(&[
            ("Kettle".into(), "Too big.".into()),
            ("a".into(), "b".into()),
            ("c".into(), "d".into()),
        ])
        .unwrap();
        assert_eq!(
            three,
            "“Kettle”: Too big. (2 more warranties weren't kept either.)"
        );
        assert_eq!(
            summary(&[(" ".into(), "Full.".into())]).unwrap(),
            "A warranty wasn't kept: Full."
        );
        assert!(summary(&[]).is_none());
        let mut p = Place::default();
        sent(&mut p, "dev_a.w1", 4, Some("household".into()), false);
        assert_eq!((p.rev, p.share.as_str(), p.dirty), (4, "household", false));
    }

    #[test]
    fn restore_and_leaving() {
        let c = ctx();
        let ch = Down {
            id: "dev_old.w1".into(),
            rev: 9,
            owner: "p1".into(),
            share: "private".into(),
            deleted: false,
            data: Some(o(json!({"kind": "warranty", "name": "TV"}))),
        };
        let (local, x) = restore_warranty(None, &ch, "dev_new.", &c).unwrap();
        assert_eq!(x.place.remote, format!("dev_new.{local}"));
        assert_eq!(x.name, "TV");
        let prefs = Down {
            id: "dev_old.reminders".into(),
            data: Some(o(json!({"kind": "prefs"}))),
            ..ch.clone()
        };
        assert!(restore_warranty(None, &prefs, "dev_new.", &c).is_none());
        let rch = Down {
            data: Some(o(
                json!({"kind": "receipt", "file": {"id": "f", "name": "r.pdf"}}),
            )),
            ..ch
        };
        assert!(restore_receipt(None, &rch, "dev_new.", &c).is_some());
        let mut mine = x.clone();
        mine.place.dirty = true;
        let mut theirs = x;
        theirs.id = "t".into();
        theirs.place.owner = "Emily".into();
        let left = after_leaving(vec![mine, theirs]);
        assert_eq!(left.len(), 1);
        assert_eq!(left[0].place.remote, "");
    }

    #[test]
    fn files_go_up_once() {
        let c = ctx();
        let mut x = Warranty::new("w", &c);
        let mut a = Attachment::new("f", "r.pdf", RECEIPT, "application/pdf", 1);
        a.hash = "a".repeat(43);
        x.files.push(a.clone());
        x.files.push(a);
        let mut p = Warranty::new("p", &c);
        p.place.phone_only = true;
        let mut b = Attachment::new("g", "s.pdf", RECEIPT, "application/pdf", 1);
        b.hash = "b".repeat(43);
        p.files.push(b);
        let list = [x, p];
        assert_eq!(files_to_send(&list, &[], &|_| false).len(), 1);
        assert!(files_to_send(&list, &[], &|_| true).is_empty());
    }
}
