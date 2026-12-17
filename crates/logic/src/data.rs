//! Your data (handover §7.5): bring in a Plenty Warranty backup (.zip, with its files) or any spreadsheet of
//! warranties (.csv, Warracker's included); save out a spreadsheet in Warracker's columns, a backup with every file,
//! or the list on paper (an A4 PDF); Backups (Plenty Core's schedule, the files included); the settings file; What's
//! stored. Everything is read and written through the engine, so 0.20.4 reads what this writes and the other way.

use std::collections::HashMap;
use std::io::{Cursor, Read};

use plenty_backup::schedule::{self, Every};
use serde_json::{json, Map, Value};
use warranty::record::{kind_of, Attachment, Place, Receipt, Warranty};
use warranty::sync::COLLECTION;

use crate::keep::{Kept, BIN};
use crate::phone::{ctx, Phone};
use crate::{count, fill, w};

/// Format's money and dates, as the files need them.
#[derive(Debug, Clone, Default)]
pub struct Money {
    /// Format's currency ("AUD").
    pub home: String,
    /// Thousands marks.
    pub marks: bool,
    /// Typed and imported dates read month first.
    pub month_first: bool,
}

/// Settings as a settings file (`plenty_settings`): the shared ones and Warranty's.
pub fn settings_json(k: &Kept) -> Value {
    let mut o = Map::new();
    o.insert("plenty_settings".into(), json!(1));
    o.insert("app".into(), json!(crate::APP_ID));
    o.insert("Prefs".into(), Value::Object(k.state.shared.to_prefs()));
    o.insert(
        warranty::settings::FILE.into(),
        Value::Object(k.state.prefs.values.clone()),
    );
    Value::Object(o)
}

/// Takes settings from a settings file or another device's copy: every shared one but this phone's screenshots, and
/// every Warranty one the engine's checks accept. Returns how many.
pub fn take_settings(k: &mut Kept, v: &Value) -> usize {
    let Some(o) = v.as_object() else { return 0 };
    let mut n = 0;
    if let Some(p) = o.get("Prefs").and_then(Value::as_object) {
        for (key, val) in p {
            let value = match val {
                Value::Bool(b) => plenty_ui::settings::Value::Bool(*b),
                Value::Number(x) => plenty_ui::settings::Value::Int(x.as_i64().unwrap_or(0)),
                Value::String(s) => plenty_ui::settings::Value::Text(s.clone()),
                _ => continue,
            };
            if key == "plenty_secure_screen" || key == "plenty_screenshots_asked" {
                continue;
            }
            if k.state.shared.set(key, &value) {
                n += 1;
            }
        }
    }
    if let Some(m) = o.get(warranty::settings::FILE).and_then(Value::as_object) {
        for (key, val) in warranty::settings::checked(m) {
            k.state.prefs.values.insert(key, val);
            n += 1;
        }
    }
    let _ = k.save_state();
    n
}

fn yours(k: &Kept, phone: &dyn Phone) -> (Vec<Warranty>, Vec<Receipt>) {
    let c = ctx(phone);
    let mine = |p: &warranty::record::Place| !p.view_only;
    (
        k.warranties(&c)
            .into_iter()
            .filter(|x| mine(&x.place))
            .collect(),
        k.receipts(&c)
            .into_iter()
            .filter(|r| mine(&r.place))
            .collect(),
    )
}

fn opener(k: &Kept) -> impl FnMut(&Attachment) -> Option<Box<dyn Read>> + '_ {
    move |a: &Attachment| {
        let h = plenty_model::source::FileHash::parse(&a.hash)?;
        let f = k.store.open_kept(&h).ok()?;
        Some(Box::new(f) as Box<dyn Read>)
    }
}

/// How long the bin keeps things (30 days, ms).
const BIN_KEEP_MS: i64 = 30 * 86_400_000;

/// The recycle bin for a backup (17 Dec, Declan: every backup carries the bin): each warranty, receipt, claim and
/// file waiting there, `{"collection", "id", "at", "data"}`, but ones shared with you to see only.
fn bin_for_backup(k: &Kept) -> Vec<Value> {
    let mut out = Vec::new();
    for coll in [COLLECTION, BIN] {
        for s in k.store.bin(coll).unwrap_or_default() {
            if s.data.get("viewOnly").and_then(Value::as_bool) == Some(true) {
                continue;
            }
            out.push(json!({"collection": coll, "id": s.id, "at": s.deleted_at.unwrap_or(0), "data": s.data}));
        }
    }
    out
}

/// A binned warranty or receipt from a backup made yours, as a restored one is: off any server, never view only.
fn as_yours(p: &mut Place) {
    p.remote.clear();
    p.rev = 0;
    p.dirty = false;
    p.owner.clear();
    p.owner_id.clear();
    p.view_only = false;
    let household = p
        .share
        .split(';')
        .next()
        .unwrap_or("")
        .starts_with("household");
    p.share = if household { "household" } else { "private" }.into();
}

/// Puts what a backup's bin held back into the bin, each with the time it went in: never live, never over anything
/// here with its id (live or binned), and nothing that has waited 30 days. A binned claim's or file's warranty is
/// taken by `ids` to the one it came back as. Returns how many went in.
fn bin_back(k: &Kept, phone: &dyn Phone, bin: &[Value], ids: &HashMap<String, String>) -> usize {
    let c = ctx(phone);
    let now = phone.now();
    let mut n = 0;
    for e in bin {
        let Some(o) = e.as_object() else { continue };
        let coll = match o.get("collection").and_then(Value::as_str) {
            Some(COLLECTION) => COLLECTION,
            Some(BIN) => BIN,
            _ => continue,
        };
        let id = o.get("id").and_then(Value::as_str).unwrap_or("");
        let at = o.get("at").and_then(Value::as_i64).unwrap_or(0);
        let Some(data) = o.get("data").and_then(Value::as_object) else {
            continue;
        };
        if id.is_empty() || id.len() > 200 || at <= 0 || now.saturating_sub(at) >= BIN_KEEP_MS {
            continue;
        }
        if !matches!(k.store.get(coll, id), Ok(None)) {
            continue;
        }
        let (value, here_only) = if coll == BIN {
            let mut d = data.clone();
            let moved = d
                .get("warranty")
                .and_then(Value::as_str)
                .and_then(|w| ids.get(w))
                .cloned();
            if let Some(w) = moved {
                d.insert("warranty".into(), json!(w));
            }
            (Value::Object(d), true)
        } else if kind_of(data) == "receipt" {
            let mut r = Receipt::from_json(data, &c);
            r.id = id.to_string();
            as_yours(&mut r.place);
            (r.to_json(), r.place.phone_only)
        } else {
            let mut x = Warranty::from_json(data, &c);
            x.id = id.to_string();
            as_yours(&mut x.place);
            (x.to_json(), x.place.phone_only)
        };
        if k.store.put(coll, id, value, now).is_err() {
            continue;
        }
        let _ = k.store.set_here_only(coll, id, here_only);
        if k.store.delete(coll, id, at).is_ok() {
            n += 1;
        } else {
            // never left live
            let _ = k.store.forget(coll, id);
        }
    }
    n
}

/// The backup's warranties a binned claim or file belongs to, kept before they're brought in (for [`bin_owners`]).
fn bin_linked(backed: &[Warranty], bin: &[Value]) -> Vec<Warranty> {
    let wanted: std::collections::HashSet<&str> = bin
        .iter()
        .filter(|e| e.get("collection").and_then(Value::as_str) == Some(BIN))
        .filter_map(|e| e.get("data")?.get("warranty")?.as_str())
        .collect();
    backed
        .iter()
        .filter(|x| wanted.contains(x.id.as_str()) && !x.name.trim().is_empty())
        .cloned()
        .collect()
}

/// Where each of those warranties is here now (its id in the backup to its id here), for [`bin_back`].
fn bin_owners(k: &Kept, phone: &dyn Phone, linked: &[Warranty]) -> HashMap<String, String> {
    if linked.is_empty() {
        return HashMap::new();
    }
    let here = k.warranties(&ctx(phone));
    linked
        .iter()
        .filter_map(|x| {
            here.iter()
                .find(|h| warranty::backup::same(h, x))
                .map(|h| (x.id.clone(), h.id.clone()))
        })
        .collect()
}

/// A backup (.zip): every warranty and receipt you can change, with every file on this phone, the recycle bin (with
/// its files), and its name.
pub fn backup(k: &Kept, phone: &dyn Phone) -> Option<(String, Vec<u8>)> {
    let (list, receipts) = yours(k, phone);
    let refs: Vec<&Warranty> = list.iter().collect();
    let rrefs: Vec<&Receipt> = receipts.iter().collect();
    let bin = bin_for_backup(k);
    let mut out = Cursor::new(Vec::new());
    let mut open = opener(k);
    warranty::backup::write_with_bin(&mut out, &refs, &rrefs, &bin, &mut open).ok()?;
    Some((
        warranty::paper::backup_name(crate::phone::today(phone)),
        out.into_inner(),
    ))
}

/// A spreadsheet in Warracker's columns: (name, bytes).
pub fn sheet(k: &Kept, phone: &dyn Phone) -> (String, Vec<u8>) {
    let (list, _) = yours(k, phone);
    let refs: Vec<&Warranty> = list.iter().collect();
    (
        warranty::paper::sheet_name(crate::phone::today(phone)),
        warranty::sheet::write(&refs).into_bytes(),
    )
}

/// The list on paper (an A4 PDF): (name, bytes).
pub fn paper(k: &Kept, phone: &dyn Phone, m: &Money) -> (String, Vec<u8>) {
    let c = ctx(phone);
    let all = k.warranties(&c);
    let p = warranty::paper::paper(&all, c.today, &m.home, m.marks);
    let table = plenty_pdf::Table {
        title: p.title,
        subtitle: p.made,
        columns: vec![40.0, 230.0, 305.0, 405.0, 485.0],
        heads: p.heads.to_vec(),
        rows: p
            .rows
            .into_iter()
            .map(|r| plenty_pdf::Row {
                cells: r.cells.to_vec(),
                extra: r.extra,
            })
            .collect(),
    };
    (
        warranty::paper::pdf_name(c.today),
        plenty_pdf::table(&table),
    )
}

/// Saves warranties brought in (each new, where new warranties go), their files from `hashes` (a path in the file
/// to the hash it was kept by).
fn add_all(
    k: &Kept,
    phone: &dyn Phone,
    list: Vec<Warranty>,
    receipts: Vec<Receipt>,
    hashes: &HashMap<String, String>,
    m: &Money,
) -> usize {
    let c = ctx(phone);
    let have = k.warranties(&c);
    let place = k.state.prefs.new_place(&k.state.server.household());
    let mut ready = warranty::backup::prepare(&have, list, &place, &m.home, &c);
    let fix = |a: &mut Attachment| {
        if let Some(h) = hashes.get(&a.file) {
            a.hash = h.clone();
        }
        a.file.clear();
    };
    for x in ready.iter_mut() {
        x.files.iter_mut().for_each(fix);
        for cl in x.claims.iter_mut() {
            cl.files.iter_mut().for_each(fix);
        }
        x.files.retain(|a| !a.hash.is_empty());
        warranty::backup::fix_cover(x);
    }
    let n = ready.len();
    for x in &ready {
        let _ = crate::act::save(k, phone, x);
    }
    let here = k.receipts(&c);
    for mut r in receipts {
        if here.iter().any(|h| warranty::backup::same_receipt(h, &r)) {
            continue;
        }
        fix(&mut r.file);
        if r.file.hash.is_empty() {
            continue;
        }
        r.id = c.new_id();
        r.place = warranty::record::Place::default();
        let _ = crate::act::save_receipt(k, phone, &r);
    }
    n
}

/// Brings in a file: a Plenty Warranty backup (.zip) or a spreadsheet (.csv). Returns what to say.
pub fn bring_in(k: &Kept, phone: &dyn Phone, bytes: &[u8], m: &Money) -> Result<String, String> {
    let c = ctx(phone);
    if warranty::backup::is_zip(bytes) {
        let mut hashes: HashMap<String, String> = HashMap::new();
        let contents = warranty::backup::read_zip(
            Cursor::new(bytes),
            crate::MAX_FILE,
            &c,
            &mut |path, data| {
                let (h, _) = k
                    .store
                    .keep_file(data, crate::MAX_FILE)
                    .map_err(|e| std::io::Error::other(e.to_string()))?;
                hashes.insert(path.to_string(), h.as_str().to_string());
                Ok(())
            },
        )?;
        let linked = bin_linked(&contents.warranties, &contents.bin);
        let n = add_all(k, phone, contents.warranties, contents.receipts, &hashes, m);
        let owners = bin_owners(k, phone, &linked);
        bin_back(k, phone, &contents.bin, &owners);
        return Ok(count("wr_imported", n as i64));
    }
    let text = String::from_utf8_lossy(bytes);
    if text.trim_start().starts_with('{') {
        let contents = warranty::backup::parse(&text, &c)?;
        let n = add_all(
            k,
            phone,
            contents.warranties,
            contents.receipts,
            &HashMap::new(),
            m,
        );
        return Ok(count("wr_imported", n as i64));
    }
    let read = warranty::sheet::read(&text, &m.home, m.month_first, &c)?;
    let n = add_all(k, phone, read.warranties, Vec::new(), &HashMap::new(), m);
    Ok(count("wr_imported", n as i64))
}

/// Warranties brought across from a Warracker server, with each file fetched by `fetch` (its Warracker path).
pub fn bring_in_warracker(
    k: &Kept,
    phone: &dyn Phone,
    list: Vec<Warranty>,
    fetch: &mut dyn FnMut(&str) -> Option<Vec<u8>>,
    m: &Money,
) -> usize {
    let mut hashes = HashMap::new();
    for x in &list {
        for a in x.all_files() {
            if a.file.is_empty() || hashes.contains_key(&a.file) {
                continue;
            }
            if let Some(bytes) = fetch(&a.file) {
                if let Ok((h, _)) = k.store.keep_file(&mut bytes.as_slice(), crate::MAX_FILE) {
                    hashes.insert(a.file.clone(), h.as_str().to_string());
                }
            }
        }
    }
    add_all(k, phone, list, Vec::new(), &hashes, m)
}

/// Export everything and Transfer between devices: the backup zip (warranties, receipts, files).
pub fn export_everything(k: &Kept, phone: &dyn Phone) -> Option<(String, String, Vec<u8>)> {
    backup(k, phone).map(|(n, b)| (n, "application/zip".into(), b))
}

/// Backups: how often.
pub fn every(k: &Kept) -> Every {
    Every::from_name(&k.state.own.backup_every)
}

/// How many stay in the folder.
pub fn keep(k: &Kept) -> usize {
    schedule::default_keep(every(k), k.state.own.backup_keep)
}

/// Whether a scheduled backup is due now.
pub fn due(k: &Kept, joined: bool, now_ms: i64) -> bool {
    let o = &k.state.own;
    let somewhere = o.backup_folder.is_some() || (joined && o.backup_to_connect);
    somewhere && schedule::due(every(k), o.backup_last, now_ms)
}

/// Notes how a backup went.
pub fn noted(k: &mut Kept, made: &Result<(), String>, now_ms: i64) {
    match made {
        Ok(()) => {
            k.state.own.backup_last = now_ms;
            k.state.own.backup_problem = None;
        }
        Err(e) => k.state.own.backup_problem = Some(e.clone()),
    }
    let _ = k.save_state();
}

/// A picked folder's name from its address.
pub fn folder_name(tree: &str) -> String {
    let id = tree.rsplit('/').next().unwrap_or(tree);
    let id = id
        .replace("%3A", ":")
        .replace("%2F", "/")
        .replace("%20", " ");
    let name = id.rsplit(['/', ':']).find(|s| !s.is_empty()).unwrap_or("");
    if name.is_empty() || name == "primary" {
        "Phone storage".into()
    } else {
        name.to_string()
    }
}

/// The Backups page (Plenty Core's).
pub fn backups_page(
    k: &Kept,
    password: bool,
    joined: bool,
    now_ms: i64,
) -> plenty_ui::settings::Page {
    let o = &k.state.own;
    plenty_ui::settings::backups(&plenty_ui::settings::Backups {
        folder: o.backup_folder.as_deref().map(folder_name),
        every: o.backup_every.clone(),
        password,
        joined,
        to_connect: o.backup_to_connect,
        last: o.backup_last,
        now: now_ms,
        problem: o.backup_problem.clone(),
        keep: keep(k),
    })
}

/// What's stored, for its dialog.
pub fn whats_stored(k: &Kept, phone: &dyn Phone) -> String {
    let c = ctx(phone);
    let all = k.warranties(&c);
    let own = k.receipts(&c);
    let claims: usize = all.iter().map(|x| x.claims.len()).sum();
    let binned = k.store.bin(COLLECTION).map(|b| b.len()).unwrap_or(0)
        + k.store.bin(BIN).map(|b| b.len()).unwrap_or(0);
    format!(
        "{}\n{}\n{} {}\n{} · {}",
        count("wr_count", all.len() as i64),
        warranty::views::file_count(&all, &own),
        claims,
        w("wr_claims").to_lowercase(),
        w("plenty_bin"),
        binned
    )
}

/// The words for a file saved out ("Saved").
pub fn saved() -> String {
    fill("wr_saved_file", &[])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fake::Fake;

    #[test]
    fn a_backup_comes_back_with_its_files_once() {
        let dir = tempfile::tempdir().unwrap();
        let k = Kept::open(dir.path()).unwrap();
        let f = Fake::new(1_797_285_600_000, None);
        let c = ctx(&f);
        let mut x = Warranty::new("w1", &c);
        x.name = "Kettle".into();
        let a = k
            .keep_file(
                &mut &b"receipt"[..],
                "f1",
                "Receipt.pdf",
                "receipt",
                "application/pdf",
            )
            .unwrap();
        x.files.push(a);
        crate::act::save(&k, &f, &x).unwrap();
        let (name, bytes) = backup(&k, &f).unwrap();
        assert!(name.starts_with("plenty-warranty-"));
        let dir2 = tempfile::tempdir().unwrap();
        let k2 = Kept::open(dir2.path()).unwrap();
        let m = Money {
            home: "AUD".into(),
            ..Money::default()
        };
        assert_eq!(bring_in(&k2, &f, &bytes, &m).unwrap(), "Added 1 warranty");
        let back = k2.warranties(&c);
        assert_eq!(back.len(), 1);
        assert!(k2.has_file(&back[0].files[0]));
        // not added twice
        assert_eq!(bring_in(&k2, &f, &bytes, &m).unwrap(), "Added 0 warranties");
        let (_, csv) = sheet(&k, &f);
        assert!(String::from_utf8_lossy(&csv).contains("Kettle"));
        let (pdf_name, pdf) = paper(&k, &f, &m);
        assert!(pdf_name.ends_with(".pdf"));
        assert!(pdf.starts_with(b"%PDF"));
    }

    #[test]
    fn the_bin_goes_in_the_backup_and_comes_back_to_the_bin() {
        let dir = tempfile::tempdir().unwrap();
        let mut k = Kept::open(dir.path()).unwrap();
        let f = Fake::new(1_797_285_600_000, None);
        let c = ctx(&f);
        let mut live = Warranty::new("w1", &c);
        live.name = "Kettle".into();
        live.claims.push(warranty::record::Claim::new("c1", &c));
        crate::act::save(&k, &f, &live).unwrap();
        let mut gone = Warranty::new("w2", &c);
        gone.name = "Toaster".into();
        let a = k
            .keep_file(
                &mut &b"toaster receipt"[..],
                "f2",
                "Toaster.pdf",
                "receipt",
                "application/pdf",
            )
            .unwrap();
        gone.files.push(a.clone());
        crate::act::save(&k, &f, &gone).unwrap();
        crate::act::delete(&mut k, &f, &["w2".into()]).unwrap();
        let claim = crate::act::delete_claim(&k, &f, "w1", "c1").unwrap();
        let at = k.store.get(COLLECTION, "w2").unwrap().unwrap().deleted_at;
        assert!(at.is_some());
        let (_, bytes) = backup(&k, &f).unwrap();

        let dir2 = tempfile::tempdir().unwrap();
        let k2 = Kept::open(dir2.path()).unwrap();
        let m = Money {
            home: "AUD".into(),
            ..Money::default()
        };
        assert_eq!(bring_in(&k2, &f, &bytes, &m).unwrap(), "Added 1 warranty");
        let here = k2.warranties(&c);
        assert_eq!(here.len(), 1);
        assert_eq!(here[0].name, "Kettle");
        let binned = k2.store.get(COLLECTION, "w2").unwrap().unwrap();
        assert!(binned.deleted);
        assert_eq!(binned.deleted_at, at);
        let back = Warranty::from_json(binned.data.as_object().unwrap(), &c);
        assert!(k2.has_file(&back.files[0]));
        let part = k2.store.get(BIN, &claim).unwrap().unwrap();
        assert!(part.deleted);
        assert_eq!(part.data["warranty"], json!(here[0].id));
        let rows = k2.bin_rows().len();
        assert_eq!(rows, 2);

        // again: nothing more, nothing live
        assert_eq!(bring_in(&k2, &f, &bytes, &m).unwrap(), "Added 0 warranties");
        assert_eq!(k2.bin_rows().len(), rows);
        assert_eq!(k2.warranties(&c).len(), 1);
        assert_eq!(
            k2.store.get(COLLECTION, "w2").unwrap().unwrap().deleted_at,
            at
        );
    }
}
