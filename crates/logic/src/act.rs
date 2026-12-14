//! The changes people make (handover §4 #9, §5.2, §6.3): each saved, then the widget drawn again and a sync soon.
//! Deleting never asks (family answer 36): a warranty, a claim, a file or a receipt goes to the bin for 30 days with
//! "Moved to the bin · Undo", and comes back whole. Putting a receipt on a warranty is a move, not a delete.

use serde_json::{json, Value};
use warranty::record::{Attachment, Claim, Ctx, Receipt, Warranty};
use warranty::sync::COLLECTION;
use warranty::takeover::{BIN_CLAIM, BIN_FILE};
use warranty::words::{fill, w};

use crate::keep::{Kept, Problem, BIN};
use crate::phone::{ctx, jobs, Phone};

fn changed(phone: &dyn Phone, sync: bool) {
    phone.widgets_changed();
    if sync {
        phone.run_job(jobs::SYNC, true);
    }
}

/// Saves a change made here: marked changed (it goes to the server next sync when it's there already).
pub fn save(k: &Kept, phone: &dyn Phone, x: &Warranty) -> Result<(), Problem> {
    let mut x = x.clone();
    x.updated = phone.now();
    x.place.dirty = !x.place.remote.is_empty() && !x.place.view_only;
    k.save_warranty(&x, phone.now())?;
    changed(phone, !x.place.phone_only);
    Ok(())
}

/// Saves a change to a receipt on its own.
pub fn save_receipt(k: &Kept, phone: &dyn Phone, r: &Receipt) -> Result<(), Problem> {
    let mut r = r.clone();
    r.updated = phone.now();
    r.place.dirty = !r.place.remote.is_empty() && !r.place.view_only;
    k.save_receipt(&r, phone.now())?;
    changed(phone, !r.place.phone_only);
    Ok(())
}

/// Archive (or Back in the list).
pub fn archive(k: &mut Kept, phone: &dyn Phone, id: &str, on: bool) -> Result<(), Problem> {
    let c = ctx(phone);
    let Some(mut x) = k.warranty(id, &c) else {
        return Ok(());
    };
    x.archived = on;
    save(k, phone, &x)
}

/// "Moved to the bin" (the app adds Undo).
pub fn moved_words(n: usize) -> String {
    if n == 1 {
        w("wr_moved_to_bin")
    } else {
        warranty::words::count("wr_moved_to_bin_n", i64::try_from(n).unwrap_or(0))
    }
}

/// Deletes warranties or receipts on their own: into the bin, and off the server at the next sync (yours, or ones
/// shared with you to change).
pub fn delete(k: &mut Kept, phone: &dyn Phone, ids: &[String]) -> Result<String, Problem> {
    let c = ctx(phone);
    for id in ids {
        let remote = k
            .warranty(id, &c)
            .map(|x| x.place)
            .or_else(|| k.receipt(id, &c).map(|r| r.place));
        let Some(place) = remote else { continue };
        if !place.remote.is_empty() && !place.view_only && !k.state.deletes.contains(&place.remote)
        {
            k.state.deletes.push(place.remote.clone());
        }
        k.store.delete(COLLECTION, id, phone.now())?;
    }
    k.save_state()?;
    changed(phone, true);
    Ok(moved_words(ids.len()))
}

/// Undo (or Bring it back): back from the bin, its server delete no longer sent.
pub fn undo_delete(k: &mut Kept, phone: &dyn Phone, ids: &[String]) -> Result<(), Problem> {
    let c = ctx(phone);
    for id in ids {
        k.store.put_back(COLLECTION, id)?;
        let place = k
            .warranty(id, &c)
            .map(|x| x.place)
            .or_else(|| k.receipt(id, &c).map(|r| r.place));
        if let Some(p) = place {
            k.state.deletes.retain(|d| *d != p.remote);
        }
    }
    k.save_state()?;
    changed(phone, true);
    Ok(())
}

fn to_bin(k: &Kept, phone: &dyn Phone, id: &str, data: Value) -> Result<(), Problem> {
    k.store.put(BIN, id, data, phone.now())?;
    k.store.set_here_only(BIN, id, true)?;
    k.store.delete(BIN, id, phone.now())?;
    Ok(())
}

/// Deletes a claim (handover §4 #9): off its warranty, into the bin with its documents. Returns the bin id for Undo.
pub fn delete_claim(
    k: &Kept,
    phone: &dyn Phone,
    warranty_id: &str,
    claim_id: &str,
) -> Result<String, Problem> {
    let c = ctx(phone);
    let Some(mut x) = k.warranty(warranty_id, &c) else {
        return Err(Problem(w("wr_went_wrong")));
    };
    let Some(pos) = x.claims.iter().position(|cl| cl.id == claim_id) else {
        return Err(Problem(w("wr_went_wrong")));
    };
    let claim = x.claims.remove(pos);
    let bin_id = format!("claim-{claim_id}");
    to_bin(
        k,
        phone,
        &bin_id,
        json!({"kind": BIN_CLAIM, "warranty": warranty_id, "name": warranty::say::name_of(&x),
            "title": fill("wr_bin_claim", &[&warranty::say::name_of(&x)]), "claim": claim.to_json(false)}),
    )?;
    save(k, phone, &x)?;
    Ok(bin_id)
}

/// Removes a file from a warranty or one of its claims: into the bin. Returns the bin id for Undo.
pub fn remove_file(
    k: &Kept,
    phone: &dyn Phone,
    warranty_id: &str,
    file_id: &str,
) -> Result<String, Problem> {
    let c = ctx(phone);
    let Some(mut x) = k.warranty(warranty_id, &c) else {
        return Err(Problem(w("wr_went_wrong")));
    };
    let mut found: Option<(Attachment, String)> = None;
    if let Some(p) = x.files.iter().position(|a| a.id == file_id) {
        found = Some((x.files.remove(p), String::new()));
        if x.cover == file_id {
            x.cover.clear();
        }
    } else {
        for cl in &mut x.claims {
            if let Some(p) = cl.files.iter().position(|a| a.id == file_id) {
                found = Some((cl.files.remove(p), cl.id.clone()));
                break;
            }
        }
    }
    let Some((file, claim)) = found else {
        return Err(Problem(w("wr_went_wrong")));
    };
    let bin_id = format!("file-{file_id}");
    let name = warranty::say::name_of(&x);
    to_bin(
        k,
        phone,
        &bin_id,
        json!({"kind": BIN_FILE, "warranty": warranty_id, "claim": claim, "name": name,
            "title": fill("wr_bin_file", &[&file.name, &name]), "file": file.to_json(false)}),
    )?;
    save(k, phone, &x)?;
    Ok(bin_id)
}

/// What bringing a part back did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Back {
    /// Back on its warranty.
    OnWarranty(String),
    /// Its warranty is gone, so a file came back as a receipt on its own.
    AsReceipt(String),
    /// Not in the bin any more.
    Gone,
}

/// Brings a claim or a file back from the bin (Undo, or Bring it back): onto its warranty, bringing the warranty back
/// too when it's in the bin; a file whose warranty is gone for good comes back as a receipt on its own.
pub fn bring_back(k: &mut Kept, phone: &dyn Phone, bin_id: &str) -> Result<Back, Problem> {
    let c = ctx(phone);
    let Some(entry) = k.store.bin(BIN)?.into_iter().find(|s| s.id == bin_id) else {
        return Ok(Back::Gone);
    };
    let d = entry.data;
    let wid = d
        .get("warranty")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    if k.warranty(&wid, &c).is_none() && k.store.bin(COLLECTION)?.iter().any(|s| s.id == wid) {
        undo_delete(k, phone, std::slice::from_ref(&wid))?;
    }
    let kind = d.get("kind").and_then(Value::as_str).unwrap_or("");
    let back = match (k.warranty(&wid, &c), kind) {
        (Some(mut x), BIN_CLAIM) => {
            if let Some(o) = d.get("claim").and_then(Value::as_object) {
                x.claims.push(Claim::from_json(o, &c));
            }
            save(k, phone, &x)?;
            Back::OnWarranty(wid)
        }
        (Some(mut x), _) => {
            let file = d
                .get("file")
                .and_then(Value::as_object)
                .map(|o| Attachment::from_json(o, &c));
            let claim = d.get("claim").and_then(Value::as_str).unwrap_or("");
            if let Some(f) = file {
                match x
                    .claims
                    .iter_mut()
                    .find(|cl| !claim.is_empty() && cl.id == claim)
                {
                    Some(cl) => cl.files.push(f),
                    None => x.files.push(f),
                }
            }
            save(k, phone, &x)?;
            Back::OnWarranty(wid)
        }
        (None, BIN_FILE) => {
            let Some(mut f) = d
                .get("file")
                .and_then(Value::as_object)
                .map(|o| Attachment::from_json(o, &c))
            else {
                return Ok(Back::Gone);
            };
            f.kind = warranty::record::RECEIPT.into();
            let r = Receipt::new(&c.new_id(), f, c.today, &c);
            save_receipt(k, phone, &r)?;
            Back::AsReceipt(r.id)
        }
        _ => Back::Gone,
    };
    k.store.forget(BIN, bin_id)?;
    Ok(back)
}

/// Puts a receipt on its own on a warranty (handover §6.3): onto `onto`, or a new warranty filled from it. The
/// file moves; the receipt record goes (from the server too); nothing goes to the bin. Returns the warranty's id
/// and "Put on Washing machine".
pub fn put_on(
    k: &mut Kept,
    phone: &dyn Phone,
    receipt_id: &str,
    onto: Option<&str>,
) -> Result<(String, String), Problem> {
    let c: Ctx = ctx(phone);
    let Some(r) = k.receipt(receipt_id, &c) else {
        return Err(Problem(w("wr_went_wrong")));
    };
    let x = match onto.and_then(|id| k.warranty(id, &c)) {
        Some(mut x) => {
            x.files.push(r.file.clone());
            x
        }
        None => {
            let mut x = r.into_new_warranty(&c.new_id(), &c);
            let place = k.state.prefs.new_place(&k.state.server.household());
            x.place.share = if place == "household" {
                "household".into()
            } else {
                "private".into()
            };
            x.place.phone_only = r.place.phone_only || place == "phone";
            x
        }
    };
    save(k, phone, &x)?;
    if !r.place.remote.is_empty() && !r.place.view_only {
        k.state.deletes.push(r.place.remote.clone());
        k.save_state()?;
    }
    k.forget(receipt_id)?;
    Ok((
        x.id.clone(),
        fill("wr_put_on", &[&warranty::say::name_of(&x)]),
    ))
}

/// Make a copy: another one the same (bought two), without serials, files or claims. Returns its id.
pub fn make_copy(k: &Kept, phone: &dyn Phone, id: &str) -> Result<String, Problem> {
    let c = ctx(phone);
    let Some(x) = k.warranty(id, &c) else {
        return Err(Problem(w("wr_went_wrong")));
    };
    let copy = x.copy_of(&c.new_id(), &c);
    save(k, phone, &copy)?;
    Ok(copy.id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fake::Fake;
    use warranty::record::RECEIPT;

    fn setup() -> (tempfile::TempDir, Kept, Fake) {
        let dir = tempfile::tempdir().unwrap();
        let k = Kept::open(dir.path()).unwrap();
        let f = Fake::new(1_765_800_000_000, None);
        (dir, k, f)
    }

    fn warranty_with_bits(k: &Kept, f: &Fake) -> Warranty {
        let c = ctx(f);
        let mut x = Warranty::new("w1", &c);
        x.name = "Washing machine".into();
        x.place.remote = "dev_a.w1".into();
        let a = k
            .keep_file(
                &mut &b"pdf"[..],
                "f1",
                "Receipt.pdf",
                RECEIPT,
                "application/pdf",
            )
            .unwrap();
        x.files.push(a);
        let mut cl = Claim::new("c1", &c);
        cl.number = "RY-55821".into();
        cl.files.push(
            k.keep_file(&mut &b"jpg"[..], "f2", "leak.jpg", "other", "image/jpeg")
                .unwrap(),
        );
        x.claims.push(cl);
        save(k, f, &x).unwrap();
        x
    }

    #[test]
    fn delete_and_undo_a_warranty() {
        let (_d, mut k, f) = setup();
        warranty_with_bits(&k, &f);
        assert_eq!(
            delete(&mut k, &f, &["w1".into()]).unwrap(),
            "Moved to the bin"
        );
        assert!(k.warranties(&ctx(&f)).is_empty());
        assert_eq!(k.state.deletes, ["dev_a.w1"]);
        undo_delete(&mut k, &f, &["w1".into()]).unwrap();
        assert_eq!(k.warranties(&ctx(&f)).len(), 1);
        assert!(k.state.deletes.is_empty());
        assert!(f.jobs.borrow().contains(&"sync".to_string()));
        assert_eq!(moved_words(2), "2 moved to the bin");
    }

    #[test]
    fn claims_and_files_to_the_bin_and_back() {
        let (_d, mut k, f) = setup();
        warranty_with_bits(&k, &f);
        let c = ctx(&f);
        let bin = delete_claim(&k, &f, "w1", "c1").unwrap();
        assert!(k.warranty("w1", &c).unwrap().claims.is_empty());
        // its files stay kept while it's in the bin
        assert_eq!(k.used_hashes().len(), 2);
        assert_eq!(
            bring_back(&mut k, &f, &bin).unwrap(),
            Back::OnWarranty("w1".into())
        );
        assert_eq!(k.warranty("w1", &c).unwrap().claims[0].number, "RY-55821");
        assert_eq!(bring_back(&mut k, &f, &bin).unwrap(), Back::Gone);
        let fb = remove_file(&k, &f, "w1", "f2").unwrap();
        assert!(k.warranty("w1", &c).unwrap().claims[0].files.is_empty());
        bring_back(&mut k, &f, &fb).unwrap();
        assert_eq!(k.warranty("w1", &c).unwrap().claims[0].files.len(), 1);
        // a file whose warranty is gone for good comes back as a receipt on its own
        let fb = remove_file(&k, &f, "w1", "f1").unwrap();
        k.store.forget(COLLECTION, "w1").unwrap();
        assert!(matches!(
            bring_back(&mut k, &f, &fb).unwrap(),
            Back::AsReceipt(_)
        ));
        assert_eq!(k.receipts(&c).len(), 1);
    }

    #[test]
    fn a_receipt_put_on_a_warranty_is_a_move() {
        let (_d, mut k, f) = setup();
        let c = ctx(&f);
        let file = k
            .keep_file(
                &mut &b"scan"[..],
                "s1",
                "Receipt.pdf",
                RECEIPT,
                "application/pdf",
            )
            .unwrap();
        let mut r = Receipt::new("r1", file, c.today, &c);
        r.shop = "The Good Guys".into();
        r.price = Some(114_900);
        r.place.remote = "dev_a.r1".into();
        save_receipt(&k, &f, &r).unwrap();
        let (id, said) = put_on(&mut k, &f, "r1", None).unwrap();
        let x = k.warranty(&id, &c).unwrap();
        assert_eq!(
            (x.vendor.as_str(), x.price),
            ("The Good Guys", Some(114_900))
        );
        assert_eq!(x.files.len(), 1);
        assert_eq!(said, "Put on Untitled");
        assert!(k.receipts(&c).is_empty());
        assert!(k.store.bin(COLLECTION).unwrap().is_empty());
        assert_eq!(k.state.deletes, ["dev_a.r1"]);
        let copy = make_copy(&k, &f, &id).unwrap();
        assert!(k.warranty(&copy, &c).unwrap().files.is_empty());
        archive(&mut k, &f, &id, true).unwrap();
        assert!(k.warranty(&id, &c).unwrap().archived);
    }
}
