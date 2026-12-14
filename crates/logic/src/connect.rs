//! One round with Plenty Connect (protocol v1, collection `warranties`, 0.20.4's `Sync.kt`): the files of what goes
//! up first (by their hash), then your warranties, receipts on their own, deletes and reminder settings in batches
//! of 200, then everyone else's changes down (warranties, receipts, your reminder settings from your other devices,
//! the household's starting point), then the files the records here don't have yet. Every refusal is named per
//! warranty in 0.20.4's words. The network is reached only through [`Server`]; "This phone only" never goes.

use std::collections::{HashMap, HashSet};

use serde_json::Value;
use warranty::record::{Attachment, Place};
use warranty::sync::{self as rules, Act, Answer, Down, Kind};

use crate::keep::{Kept, Problem};
use crate::phone::{ctx, Phone};

/// The server, as a round needs it (plenty-sync's `Client` on the phone, a fake in tests).
pub trait Server {
    /// A signed call.
    fn call(&self, method: &str, path: &str, body: Option<&Value>) -> Result<Value, String>;
    /// Sends a file (`/api/v1/files`).
    fn upload(&self, path: &str, bytes: &[u8], mime: &str) -> Result<Value, String>;
    /// Fetches a file.
    fn download(&self, path: &str) -> Result<Vec<u8>, String>;
    /// Your person id.
    fn person(&self) -> Option<String>;
    /// This install's prefix for record ids.
    fn prefix(&self) -> Option<String>;
    /// The people on the server: (id, name).
    fn names(&self) -> HashMap<String, String> {
        HashMap::new()
    }
    /// Whether you're an admin of the household.
    fn is_admin(&self) -> bool {
        false
    }
}

/// The most pages one pull takes.
pub const MAX_PAGES: usize = 50;

fn kept_err(p: Problem) -> String {
    p.0
}

/// Sends the files of what goes up, and those another device left to send.
fn files_up(k: &mut Kept, phone: &dyn Phone, server: &dyn Server) -> Result<(), String> {
    let c = ctx(phone);
    let up: Vec<_> = k
        .warranties(&c)
        .into_iter()
        .filter(|x| rules::goes_up(&x.place))
        .collect();
    let rup: Vec<_> = k
        .receipts(&c)
        .into_iter()
        .filter(|r| rules::goes_up(&r.place))
        .collect();
    let mut sent: HashSet<String> = HashSet::new();
    let mut list: Vec<Attachment> = rules::files_to_send(&up, &rup, &|_| false)
        .into_iter()
        .cloned()
        .collect();
    for h in k.state.uploads.clone() {
        if !list.iter().any(|a| a.hash == h) {
            let mut a = Attachment::new("", "file", "other", "application/octet-stream", -1);
            a.hash = h;
            list.push(a);
        }
    }
    for a in list {
        if !sent.insert(a.hash.clone()) || !k.has_file(&a) {
            continue;
        }
        let Some(h) = plenty_model::source::FileHash::parse(&a.hash) else {
            continue;
        };
        let Ok(mut f) = k.store.open_kept(&h) else {
            continue;
        };
        let mut bytes = Vec::new();
        if std::io::Read::read_to_end(&mut f, &mut bytes).is_err() {
            continue;
        }
        server.upload("/api/v1/files", &bytes, &a.mime)?;
        k.state.uploads.retain(|u| *u != a.hash);
    }
    k.save_state().map_err(kept_err)
}

enum Sent {
    Warranty(String),
    Receipt(String),
    Delete(String),
    Prefs,
}

fn place_after(
    place: &mut Place,
    answer: Answer,
    remote: &str,
    name: &str,
    refused: &mut Vec<(String, String)>,
) {
    match answer {
        Answer::Ok { rev, share } => rules::sent(place, remote, rev, share, false),
        Answer::ViewOnly => {
            place.view_only = true;
            place.dirty = false;
        }
        Answer::Refused(why) => refused.push((name.to_string(), why)),
        Answer::Taken | Answer::Missing => {}
    }
}

/// Everything of yours that goes up, in batches.
fn send(
    k: &mut Kept,
    phone: &dyn Phone,
    server: &dyn Server,
    prefix: &str,
) -> Result<Option<String>, String> {
    let c = ctx(phone);
    let mut changes: Vec<(Value, Sent)> = Vec::new();
    for x in k.warranties(&c).iter().filter(|x| rules::goes_up(&x.place)) {
        changes.push((
            rules::warranty_change(x, prefix),
            Sent::Warranty(x.id.clone()),
        ));
    }
    for r in k.receipts(&c).iter().filter(|r| rules::goes_up(&r.place)) {
        changes.push((
            rules::receipt_change(r, prefix),
            Sent::Receipt(r.id.clone()),
        ));
    }
    for d in &k.state.deletes {
        changes.push((rules::delete_change(d), Sent::Delete(d.clone())));
    }
    if k.state.own.send_settings && k.state.prefs.own_reminders() {
        let h = k.state.server.household();
        changes.push((
            rules::prefs_change(&k.state.prefs.reminders_json(&h), prefix),
            Sent::Prefs,
        ));
    }
    let mut refused: Vec<(String, String)> = Vec::new();
    let mut batch_start = 0;
    while batch_start < changes.len() {
        let end = (batch_start + rules::BATCH).min(changes.len());
        let Some(part) = changes.get(batch_start..end) else {
            break;
        };
        let body = rules::body(part.iter().map(|(v, _)| v.clone()).collect());
        let answer = server.call("POST", "/api/v1/sync", Some(&body))?;
        let results = answer
            .get("results")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        for (i, (v, what)) in part.iter().enumerate() {
            let a = rules::answer(results.get(i));
            let remote = v.get("id").and_then(Value::as_str).unwrap_or("");
            match what {
                Sent::Warranty(id) => {
                    if let Some(mut x) = k.warranty(id, &c) {
                        let name = warranty::say::name_of(&x);
                        place_after(&mut x.place, a, remote, &name, &mut refused);
                        k.save_warranty(&x, phone.now()).map_err(kept_err)?;
                    }
                }
                Sent::Receipt(id) => {
                    if let Some(mut r) = k.receipt(id, &c) {
                        let name = r.shop.clone();
                        place_after(&mut r.place, a, remote, &name, &mut refused);
                        k.save_receipt(&r, phone.now()).map_err(kept_err)?;
                    }
                }
                Sent::Delete(d) => {
                    if matches!(a, Answer::Ok { .. } | Answer::ViewOnly | Answer::Missing) {
                        k.state.deletes.retain(|x| x != d);
                    }
                }
                Sent::Prefs => {}
            }
        }
        batch_start = end;
    }
    k.save_state().map_err(kept_err)?;
    Ok(rules::summary(&refused))
}

fn down_of(ch: &Value) -> Option<Down> {
    let o = ch.as_object()?;
    Some(Down {
        id: o.get("id")?.as_str()?.to_string(),
        rev: o.get("rev").and_then(Value::as_i64).unwrap_or(0),
        owner: o
            .get("owner")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string(),
        share: o
            .get("share")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string(),
        deleted: o.get("deleted").and_then(Value::as_bool).unwrap_or(false),
        data: o.get("data").and_then(Value::as_object).cloned(),
    })
}

fn can_edit(ch: &Down, me: &str) -> bool {
    ch.owner == me || ch.share.contains("edit")
}

fn pull(
    k: &mut Kept,
    phone: &dyn Phone,
    server: &dyn Server,
    me: &str,
    prefix: &str,
) -> Result<(), String> {
    let names = server.names();
    for _ in 0..MAX_PAGES {
        let since = k.state.own.since;
        let answer = server.call(
            "GET",
            &format!(
                "/api/v1/sync?c={}&since={since}&limit=1000",
                rules::COLLECTION
            ),
            None,
        )?;
        let changes = answer
            .get("changes")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        let c = ctx(phone);
        for ch in changes.iter().filter_map(down_of) {
            match rules::kind(&ch.id, ch.data.as_ref()) {
                Kind::Warranty => {
                    let all = k.warranties(&c);
                    let local = rules::local_id_of(&ch.id, prefix);
                    let known = all
                        .iter()
                        .find(|x| x.place.remote == ch.id || x.id == local);
                    match rules::warranty_down(
                        known,
                        &ch,
                        me,
                        prefix,
                        can_edit(&ch, me),
                        &names,
                        &c,
                    ) {
                        Act::Save(x) => k.save_warranty(&x, phone.now()).map_err(kept_err)?,
                        Act::Forget(id) => k.forget(&id).map_err(kept_err)?,
                        Act::Keep => {}
                    }
                }
                Kind::Receipt => {
                    let all = k.receipts(&c);
                    let local = rules::local_id_of(&ch.id, prefix);
                    let known = all
                        .iter()
                        .find(|r| r.place.remote == ch.id || r.id == local);
                    match rules::receipt_down(known, &ch, me, prefix, can_edit(&ch, me), &names, &c)
                    {
                        Act::Save(r) => k.save_receipt(&r, phone.now()).map_err(kept_err)?,
                        Act::Forget(id) => k.forget(&id).map_err(kept_err)?,
                        Act::Keep => {}
                    }
                }
                Kind::Prefs => {
                    if ch.owner == me && k.state.own.send_settings {
                        if let Some(d) = ch.data.as_ref() {
                            k.state.prefs.take_reminders(d);
                        }
                    }
                }
                Kind::Defaults => {
                    k.state.server.household_defaults = ch
                        .data
                        .as_ref()
                        .map(|d| Value::Object(d.clone()).to_string());
                }
                Kind::Other(_) => {}
            }
        }
        let until = answer.get("until").and_then(Value::as_i64).unwrap_or(since);
        k.state.own.since = until;
        k.save_state().map_err(kept_err)?;
        let more = answer.get("more").and_then(Value::as_bool) == Some(true) && until > since;
        if !more {
            return Ok(());
        }
    }
    Ok(())
}

/// Fetches the files the records here name but don't have yet (50 MB at most each).
fn files_down(k: &mut Kept, phone: &dyn Phone, server: &dyn Server) {
    let c = ctx(phone);
    let mut wanted: Vec<String> = Vec::new();
    let all = k.warranties(&c);
    let own = k.receipts(&c);
    for a in all
        .iter()
        .flat_map(|x| x.all_files())
        .chain(own.iter().map(|r| &r.file))
    {
        if warranty::record::is_hash(&a.hash) && !k.has_file(a) && !wanted.contains(&a.hash) {
            wanted.push(a.hash.clone());
        }
    }
    for h in wanted {
        if let Ok(bytes) = server.download(&format!("/api/v1/files/{h}")) {
            if bytes.len() as u64 <= crate::MAX_FILE {
                let _ = k.store.keep_file(&mut bytes.as_slice(), crate::MAX_FILE);
            }
        }
    }
}

/// One whole round. Returns the warranties the server turned down, in words (the rest still went).
pub fn round(
    k: &mut Kept,
    phone: &dyn Phone,
    server: &dyn Server,
) -> Result<Option<String>, String> {
    let Some(me) = server.person() else {
        return Ok(None);
    };
    let prefix = server.prefix().unwrap_or_else(|| format!("{me}."));
    k.state.own.person = Some(me.clone());
    k.state.server.is_admin = server.is_admin();
    if !k.state.own.send_warranties {
        pull(k, phone, server, &me, &prefix)?;
        return Ok(None);
    }
    files_up(k, phone, server)?;
    let problem = send(k, phone, server, &prefix)?;
    pull(k, phone, server, &me, &prefix)?;
    files_down(k, phone, server);
    k.save_state().map_err(kept_err)?;
    Ok(problem)
}

/// An admin saves the household's starting point (`household.warranty-defaults`).
pub fn save_household(server: &dyn Server, household: &Value) -> Result<(), String> {
    let body = rules::body(vec![rules::household_change(household)]);
    let answer = server.call("POST", "/api/v1/sync", Some(&body))?;
    let r = answer
        .get("results")
        .and_then(Value::as_array)
        .and_then(|a| a.first().cloned());
    match rules::answer(r.as_ref()) {
        Answer::Ok { .. } => Ok(()),
        Answer::Refused(why) => Err(why),
        _ => Err(crate::w("wr_household_not_saved")),
    }
}

/// Left the server: your warranties stay as your own (sent again on joining); everyone else's go from this phone.
pub fn left(k: &mut Kept, phone: &dyn Phone) {
    let c = ctx(phone);
    let all = k.warranties(&c);
    let ids: Vec<String> = all.iter().map(|x| x.id.clone()).collect();
    let kept = rules::after_leaving(all);
    for id in ids {
        if !kept.iter().any(|x| x.id == id) {
            let _ = k.forget(&id);
        }
    }
    for x in &kept {
        let _ = k.save_warranty(x, phone.now());
    }
    for mut r in k.receipts(&c) {
        if !r.place.remote.is_empty() && !r.place.is_mine() {
            let _ = k.forget(&r.id);
            continue;
        }
        r.place.remote.clear();
        r.place.rev = 0;
        r.place.dirty = false;
        let _ = k.save_receipt(&r, phone.now());
    }
    k.state.deletes.clear();
    k.state.own.since = 0;
    k.state.own.person = None;
    k.state.own.last_sync = 0;
    k.state.own.last_problem = None;
    k.state.server.is_admin = false;
    let _ = k.save_state();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fake::Fake;
    use serde_json::json;
    use std::cell::RefCell;
    use warranty::record::Warranty;

    struct FakeServer {
        posted: RefCell<Vec<Value>>,
    }

    impl Server for FakeServer {
        fn call(&self, method: &str, _path: &str, body: Option<&Value>) -> Result<Value, String> {
            if method == "POST" {
                let b = body.cloned().unwrap_or_default();
                let n = b["changes"].as_array().map_or(0, Vec::len);
                self.posted.borrow_mut().push(b);
                return Ok(json!({"results": vec![json!({"ok": true, "rev": 3}); n]}));
            }
            Ok(json!({"changes": [
                {"id": "p2.w9", "rev": 5, "owner": "p2", "share": "household:view",
                 "data": {"kind": "warranty", "name": "Fridge"}}
            ], "until": 7, "more": false}))
        }
        fn upload(&self, _p: &str, _b: &[u8], _m: &str) -> Result<Value, String> {
            Ok(json!({}))
        }
        fn download(&self, _p: &str) -> Result<Vec<u8>, String> {
            Err("none".into())
        }
        fn person(&self) -> Option<String> {
            Some("p1".into())
        }
        fn prefix(&self) -> Option<String> {
            Some("p1.".into())
        }
    }

    #[test]
    fn yours_go_up_and_theirs_come_down() {
        let dir = tempfile::tempdir().unwrap();
        let mut k = Kept::open(dir.path()).unwrap();
        let f = Fake::new(1_797_285_600_000, None);
        let c = ctx(&f);
        let mut x = Warranty::new("w1", &c);
        x.name = "Kettle".into();
        k.save_warranty(&x, 1).unwrap();
        let mut here = Warranty::new("w2", &c);
        here.name = "Secret".into();
        here.place.phone_only = true;
        k.save_warranty(&here, 1).unwrap();
        let s = FakeServer {
            posted: RefCell::new(Vec::new()),
        };
        assert_eq!(round(&mut k, &f, &s).unwrap(), None);
        let posted = s.posted.borrow();
        assert_eq!(posted[0]["changes"].as_array().unwrap().len(), 1);
        assert_eq!(posted[0]["changes"][0]["id"], "p1.w1");
        let w1 = k.warranty("w1", &c).unwrap();
        assert_eq!(w1.place.remote, "p1.w1");
        assert_eq!(w1.place.rev, 3);
        let all = k.warranties(&c);
        let fridge = all.iter().find(|x| x.name == "Fridge").unwrap();
        assert!(fridge.place.view_only);
        assert_eq!(k.state.own.since, 7);
    }
}
