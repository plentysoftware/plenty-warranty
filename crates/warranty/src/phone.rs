//! Other ways to sync (handover §3, §6.3): your warranties and receipts on their own kept in step with your other
//! device (paired by QR code, over Wi-Fi) or through a folder, with every file named by its hash, as 0.20.4 sent
//! them (`uid` and `share` added to the record). Left out (never sent, and never deleted on the other device
//! either): This phone only, and what other people share with you.

use serde_json::{json, Map, Value};

use crate::json::{self as j, Obj};
use crate::record::{is_hash, kind_of, Attachment, Ctx, Place, Receipt, Warranty};

const UID: &str = "uid";
const SHARE: &str = "share";

/// Whether a record may go to your other device: yours, and not kept on this phone only.
pub fn allowed(place: &Place) -> bool {
    place.is_mine() && !place.view_only && !place.phone_only
}

/// A warranty as your other device gets it.
pub fn warranty_data(x: &Warranty) -> Map<String, Value> {
    let mut o = x.data(false);
    o.insert(UID.into(), json!(x.id));
    o.insert(SHARE.into(), json!(x.place.share));
    o
}

/// A receipt as your other device gets it.
pub fn receipt_data(r: &Receipt) -> Map<String, Value> {
    let mut o = r.data(false);
    o.insert(UID.into(), json!(r.id));
    o.insert(SHARE.into(), json!(r.place.share));
    o
}

/// When it last changed, for the newer-wins rule.
pub fn changed_of(data: &Obj) -> Option<i64> {
    data.get("updated").and_then(Value::as_i64)
}

fn uid_of(o: &Obj) -> Option<String> {
    let u = j::opt_string(o, UID);
    let ok = !u.trim().is_empty()
        && u.chars().count() <= 100
        && !u.chars().any(|c| c == '/' || c == '\\' || c.is_control());
    ok.then_some(u)
}

/// What writing a record from the other device does.
#[derive(Debug, Clone, PartialEq)]
pub enum Write<T> {
    /// Not taken (someone else's, This phone only, or not this app's kind).
    Skip,
    /// Save it, under this id.
    Save(T),
}

/// A warranty from your other device. `find(id)`: the one here with that id. Its files keep the hash they're known
/// by; how it lives on Plenty Connect stays this phone's own.
pub fn write_warranty(
    local_id: Option<&str>,
    data: &Obj,
    find: &dyn Fn(&str) -> Option<Warranty>,
    ctx: &Ctx,
) -> Write<Warranty> {
    if kind_of(data) != "warranty" {
        return Write::Skip;
    }
    let uid = uid_of(data);
    let here = local_id
        .map(String::from)
        .or_else(|| uid.clone())
        .and_then(|id| find(&id));
    if here.as_ref().is_some_and(|h| !allowed(&h.place)) {
        return Write::Skip;
    }
    let id = match (&here, &uid) {
        (Some(h), _) => h.id.clone(),
        (None, Some(u)) if find(u).is_none() => u.clone(),
        _ => ctx.new_id(),
    };
    let mut x = Warranty::from_json(data, ctx);
    x.id = id;
    let share = j::opt_string(data, SHARE);
    x.place = Place {
        remote: here
            .as_ref()
            .map(|h| h.place.remote.clone())
            .unwrap_or_default(),
        rev: here.as_ref().map_or(0, |h| h.place.rev),
        dirty: here.as_ref().is_some_and(|h| !h.place.remote.is_empty()),
        owner: String::new(),
        owner_id: here
            .as_ref()
            .map(|h| h.place.owner_id.clone())
            .unwrap_or_default(),
        share: if !share.is_empty() && share.chars().count() <= 2000 {
            share
        } else {
            here.as_ref()
                .map_or_else(|| "private".into(), |h| h.place.share.clone())
        },
        view_only: false,
        phone_only: false,
    };
    Write::Save(x)
}

/// A receipt on its own from your other device (the same rules).
pub fn write_receipt(
    local_id: Option<&str>,
    data: &Obj,
    find: &dyn Fn(&str) -> Option<Receipt>,
    ctx: &Ctx,
) -> Write<Receipt> {
    if kind_of(data) != "receipt" {
        return Write::Skip;
    }
    let uid = uid_of(data);
    let here = local_id
        .map(String::from)
        .or_else(|| uid.clone())
        .and_then(|id| find(&id));
    if here.as_ref().is_some_and(|h| !allowed(&h.place)) {
        return Write::Skip;
    }
    let id = match (&here, &uid) {
        (Some(h), _) => h.id.clone(),
        (None, Some(u)) if find(u).is_none() => u.clone(),
        _ => ctx.new_id(),
    };
    let mut r = Receipt::from_json(data, ctx);
    r.id = id;
    let share = j::opt_string(data, SHARE);
    r.place = Place {
        remote: here
            .as_ref()
            .map(|h| h.place.remote.clone())
            .unwrap_or_default(),
        rev: here.as_ref().map_or(0, |h| h.place.rev),
        dirty: here.as_ref().is_some_and(|h| !h.place.remote.is_empty()),
        owner_id: here
            .as_ref()
            .map(|h| h.place.owner_id.clone())
            .unwrap_or_default(),
        share: if share.is_empty() {
            "private".into()
        } else {
            share
        },
        ..Place::default()
    };
    Write::Save(r)
}

/// A file a record names: its hash, size (-1 when not known) and kind.
#[derive(Debug, Clone, PartialEq)]
pub struct FileRef {
    /// SHA-256, base64url.
    pub hash: String,
    /// Size in bytes, or -1.
    pub size: i64,
    /// Kind of file.
    pub mime: String,
}

fn refs_of(list: Option<&Value>, out: &mut Vec<FileRef>) {
    let Some(Value::Array(a)) = list else { return };
    for f in a.iter().filter_map(Value::as_object) {
        let hash = j::opt_string(f, "hash");
        if !is_hash(&hash) || out.iter().any(|r| r.hash == hash) {
            continue;
        }
        let size = f
            .get("size")
            .and_then(Value::as_i64)
            .filter(|s| *s > 0)
            .unwrap_or(-1);
        let mime = f
            .get("mime")
            .and_then(Value::as_str)
            .unwrap_or("application/octet-stream")
            .to_string();
        out.push(FileRef { hash, size, mime });
    }
}

/// Every file a record names (its own, its claims', a receipt's), once each.
pub fn files(data: &Obj) -> Vec<FileRef> {
    let mut out = Vec::new();
    refs_of(data.get("files"), &mut out);
    if let Some(Value::Array(claims)) = data.get("claims") {
        for c in claims.iter().filter_map(Value::as_object) {
            refs_of(c.get("files"), &mut out);
        }
    }
    if let Some(f) = data.get("file") {
        refs_of(Some(&Value::Array(vec![f.clone()])), &mut out);
    }
    out
}

/// Whether a file may be handed to the other device: it belongs to a record that may go there.
pub fn may_send(hash: &str, warranties: &[Warranty], receipts: &[Receipt]) -> bool {
    let named = |a: &Attachment| a.hash == hash;
    warranties
        .iter()
        .filter(|x| allowed(&x.place))
        .any(|x| x.all_files().any(named))
        || receipts
            .iter()
            .filter(|r| allowed(&r.place))
            .any(|r| named(&r.file))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::record::RECEIPT;
    use jiff::civil::Date;

    fn ctx() -> Ctx {
        Ctx::new(Date::new(2026, 12, 5).unwrap(), 0, 12)
    }

    #[test]
    fn what_goes_and_what_comes() {
        let c = ctx();
        let mut x = Warranty::new("w1", &c);
        x.name = "TV".into();
        let mut a = Attachment::new("f", "r.pdf", RECEIPT, "application/pdf", 10);
        a.hash = "a".repeat(43);
        x.files.push(a);
        x.place.share = "household".into();
        let data = warranty_data(&x);
        assert_eq!(data["uid"], "w1");
        assert_eq!(files(&data).len(), 1);
        assert!(allowed(&x.place));
        // a new one here keeps its id from the other device
        let Write::Save(y) = write_warranty(None, &data, &|_| None, &c) else {
            panic!()
        };
        assert_eq!(y.id, "w1");
        assert_eq!(y.place.share, "household");
        assert!(!y.place.dirty);
        // one here on the server: this phone sends the change too
        let mut here = x.clone();
        here.place.remote = "dev_a.w1".into();
        let Write::Save(z) = write_warranty(Some("w1"), &data, &|_| Some(here.clone()), &c) else {
            panic!()
        };
        assert!(z.place.dirty);
        assert_eq!(z.place.remote, "dev_a.w1");
        // someone else's, or This phone only, is never changed from another device
        let mut theirs = x.clone();
        theirs.place.phone_only = true;
        assert_eq!(
            write_warranty(Some("w1"), &data, &|_| Some(theirs.clone()), &c),
            Write::Skip
        );
        assert_eq!(
            write_warranty(
                None,
                &receipt_data(&Receipt::new(
                    "r",
                    Attachment::new("g", "a", RECEIPT, "x", 1),
                    c.today,
                    &c
                )),
                &|_| None,
                &c
            ),
            Write::Skip
        );
        assert!(may_send(&"a".repeat(43), std::slice::from_ref(&x), &[]));
        assert!(!may_send(&"b".repeat(43), &[x], &[]));
    }

    #[test]
    fn receipts_too() {
        let c = ctx();
        let mut f = Attachment::new("g", "a.pdf", RECEIPT, "application/pdf", 3);
        f.hash = "c".repeat(43);
        let r = Receipt::new("r9", f, c.today, &c);
        let data = receipt_data(&r);
        assert_eq!(files(&data)[0].size, 3);
        let Write::Save(back) = write_receipt(None, &data, &|_| None, &c) else {
            panic!()
        };
        assert_eq!(back.id, "r9");
    }
}
