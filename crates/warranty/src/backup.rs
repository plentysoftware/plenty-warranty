//! Plenty Warranty's own backup (handover §9.4): one `.zip` with `warranties.json` (everything, in 0.20.4's shape),
//! each file under `files/`, and a new `receipts.json` for receipts on their own (0.20.4 ignores it). Reading one
//! adds only what isn't here; zip entries are size-checked (no zip bombs), and nothing is held whole in memory but
//! the JSON.

use std::collections::HashSet;
use std::io::{Read, Seek, Write};

use serde_json::{json, Map, Value};

use crate::json::{self as j, Obj};
use crate::record::{ext, Attachment, Ctx, Receipt, Warranty};
use crate::words::w;

/// The warranties' entry.
pub const JSON: &str = "warranties.json";
/// The receipts' entry (new).
pub const RECEIPTS: &str = "receipts.json";
/// The most one file may be (50 MB).
pub const MAX_FILE: u64 = 50 * 1024 * 1024;
/// The most the JSON may be.
pub const MAX_JSON: u64 = 64 * 1024 * 1024;
/// The most entries read.
pub const MAX_ENTRIES: usize = 50_000;
/// The recycle bin's key in `warranties.json` (17 Dec): each `{"collection", "id", "at", "data"}` as this phone kept
/// it. 0.20.4 and the first Rust builds read only `warranties`, so they leave it.
pub const BIN_KEY: &str = "bin";
/// Where a file only something in the bin names goes in the zip: `files/bin/<its hash>`.
pub const BIN_FILES: &str = "files/bin/";

/// A file's path in a backup: `files/<its id>.<ending>`.
pub fn path(a: &Attachment) -> String {
    let id: String = j::take(&a.id, 36)
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-')
        .collect();
    format!("files/{id}.{}", ext(&a.mime, &a.name))
}

fn with_paths(files: &[Attachment]) -> Value {
    Value::Array(
        files
            .iter()
            .map(|a| {
                let mut v = a.to_json(false);
                if let Some(o) = v.as_object_mut() {
                    o.insert("path".into(), json!(path(a)));
                }
                v
            })
            .collect(),
    )
}

/// One warranty as a backup holds it.
pub fn warranty_json(x: &Warranty) -> Value {
    let mut o = x.data(false);
    o.insert("id".into(), json!(x.id));
    o.insert("share".into(), json!(x.place.share));
    o.insert("phoneOnly".into(), json!(x.place.phone_only));
    o.insert("files".into(), with_paths(&x.files));
    o.insert(
        "claims".into(),
        Value::Array(
            x.claims
                .iter()
                .map(|c| {
                    let mut v = c.to_json(false);
                    if let Some(co) = v.as_object_mut() {
                        co.insert("files".into(), with_paths(&c.files));
                    }
                    v
                })
                .collect(),
        ),
    );
    Value::Object(o)
}

/// One receipt as a backup holds it.
pub fn receipt_json(r: &Receipt) -> Value {
    let mut o = r.data(false);
    o.insert("id".into(), json!(r.id));
    o.insert("share".into(), json!(r.place.share));
    o.insert("phoneOnly".into(), json!(r.place.phone_only));
    let mut f = r.file.to_json(false);
    if let Some(fo) = f.as_object_mut() {
        fo.insert("path".into(), json!(path(&r.file)));
    }
    o.insert("file".into(), f);
    Value::Object(o)
}

/// The text of `warranties.json` (0.20.4's, indented by two).
pub fn warranties_text(list: &[&Warranty]) -> String {
    text_with_bin(list, &[])
}

fn text_with_bin(list: &[&Warranty], bin: &[Value]) -> String {
    let mut v = json!({
        "app": "warranty",
        "version": 1,
        "warranties": list.iter().map(|x| warranty_json(x)).collect::<Vec<_>>(),
    });
    if let (false, Some(o)) = (bin.is_empty(), v.as_object_mut()) {
        o.insert(BIN_KEY.into(), Value::Array(bin.to_vec()));
    }
    serde_json::to_string_pretty(&v).unwrap_or_default()
}

/// Every file hash a binned thing names, once each.
fn bin_hashes(v: &Value, out: &mut std::collections::BTreeSet<String>) {
    match v {
        Value::Object(o) => {
            if let Some(Value::String(h)) = o.get("hash") {
                if crate::record::is_hash(h) {
                    out.insert(h.clone());
                }
            }
            o.values().for_each(|x| bin_hashes(x, out));
        }
        Value::Array(a) => a.iter().for_each(|x| bin_hashes(x, out)),
        _ => {}
    }
}

/// The text of `receipts.json`.
pub fn receipts_text(list: &[&Receipt]) -> String {
    let v = json!({
        "app": "warranty",
        "version": 1,
        "receipts": list.iter().map(|r| receipt_json(r)).collect::<Vec<_>>(),
    });
    serde_json::to_string_pretty(&v).unwrap_or_default()
}

/// A file to put in the zip: where it goes and its bytes (a piece at a time).
pub type Opener<'a> = dyn FnMut(&Attachment) -> Option<Box<dyn Read>> + 'a;

/// Writes the zip. `open` gives each file's bytes on this phone (or nothing when it's only on the server: it's left
/// out). A file kept in two places is written once.
pub fn write<W: Write + Seek>(
    out: W,
    list: &[&Warranty],
    receipts: &[&Receipt],
    open: &mut Opener<'_>,
) -> std::io::Result<()> {
    write_with_bin(out, list, receipts, &[], open)
}

/// [`write`], with the recycle bin under [`BIN_KEY`] and the files only it names under [`BIN_FILES`] (a file a
/// warranty here names too goes once, with the warranty).
pub fn write_with_bin<W: Write + Seek>(
    out: W,
    list: &[&Warranty],
    receipts: &[&Receipt],
    bin: &[Value],
    open: &mut Opener<'_>,
) -> std::io::Result<()> {
    let mut zip = zip::ZipWriter::new(out);
    let opts = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated)
        .large_file(true);
    let err = |e: zip::result::ZipError| std::io::Error::other(e.to_string());
    zip.start_file(JSON, opts).map_err(err)?;
    zip.write_all(text_with_bin(list, bin).as_bytes())?;
    if !receipts.is_empty() {
        zip.start_file(RECEIPTS, opts).map_err(err)?;
        zip.write_all(receipts_text(receipts).as_bytes())?;
    }
    let mut done = HashSet::new();
    let mut sent: HashSet<String> = HashSet::new();
    let files = list
        .iter()
        .flat_map(|x| x.all_files())
        .chain(receipts.iter().map(|r| &r.file));
    for a in files {
        let p = path(a);
        if !done.insert(p.clone()) {
            continue;
        }
        let Some(mut input) = open(a) else { continue };
        zip.start_file(p, opts).map_err(err)?;
        std::io::copy(&mut input, &mut zip)?;
        sent.insert(a.hash.clone());
    }
    let mut hashes = std::collections::BTreeSet::new();
    bin.iter().for_each(|v| bin_hashes(v, &mut hashes));
    for h in hashes {
        if sent.contains(&h) {
            continue;
        }
        let mut a = Attachment::new(
            &h,
            "file",
            crate::record::OTHER,
            "application/octet-stream",
            0,
        );
        a.hash = h.clone();
        let Some(mut input) = open(&a) else { continue };
        zip.start_file(format!("{BIN_FILES}{h}"), opts)
            .map_err(err)?;
        std::io::copy(&mut input, &mut zip)?;
    }
    zip.finish().map_err(err)?;
    Ok(())
}

/// What a backup held: the warranties and receipts, their files' `file` field holding the path in the zip.
#[derive(Debug, Default)]
pub struct Contents {
    /// The warranties.
    pub warranties: Vec<Warranty>,
    /// The receipts on their own.
    pub receipts: Vec<Receipt>,
    /// What waited in the recycle bin ([`BIN_KEY`]), as written.
    pub bin: Vec<Value>,
}

fn take_path(a: &mut Attachment, o: &Obj) {
    a.file = j::opt_string(o, "path");
}

fn warranties_of(o: &Obj, ctx: &Ctx) -> Vec<Warranty> {
    j::objects(o, "warranties")
        .into_iter()
        .take(10_000)
        .map(|wo| {
            let mut x = Warranty::from_json(wo, ctx);
            for (a, fo) in x.files.iter_mut().zip(j::objects(wo, "files")) {
                take_path(a, fo);
            }
            for (c, co) in x.claims.iter_mut().zip(j::objects(wo, "claims")) {
                for (a, fo) in c.files.iter_mut().zip(j::objects(co, "files")) {
                    take_path(a, fo);
                }
            }
            x
        })
        .collect()
}

fn receipts_of(o: &Obj, ctx: &Ctx) -> Vec<Receipt> {
    j::objects(o, "receipts")
        .into_iter()
        .take(10_000)
        .map(|ro| {
            let mut r = Receipt::from_json(ro, ctx);
            if let Some(fo) = ro.get("file").and_then(Value::as_object) {
                take_path(&mut r.file, fo);
            }
            r
        })
        .collect()
}

/// Reads a backup's `warranties.json` (or a JSON file with receipts) text.
pub fn parse(text: &str, ctx: &Ctx) -> Result<Contents, String> {
    let t = text.strip_prefix('\u{feff}').unwrap_or(text);
    let v: Value = serde_json::from_str(t).map_err(|_| w("wr_import_not_backup"))?;
    let o = v.as_object().ok_or_else(|| w("wr_import_not_backup"))?;
    if j::opt_string(o, "app") != "warranty" {
        return Err(w("wr_import_not_backup"));
    }
    Ok(Contents {
        warranties: warranties_of(o, ctx),
        receipts: receipts_of(o, ctx),
        bin: o
            .get(BIN_KEY)
            .and_then(Value::as_array)
            .map(|a| {
                a.iter()
                    .filter(|v| v.is_object())
                    .take(10_000)
                    .cloned()
                    .collect()
            })
            .unwrap_or_default(),
    })
}

/// Whether bytes start like a zip.
pub fn is_zip(head: &[u8]) -> bool {
    head.starts_with(b"PK")
}

/// Reads a backup zip a piece at a time. Each file under `files/` (at most `max_file`) goes to `keep` with its path
/// and its bytes as a stream; bigger or odd entries are left out.
pub fn read_zip<R: Read + Seek>(
    input: R,
    max_file: u64,
    ctx: &Ctx,
    keep: &mut dyn FnMut(&str, &mut dyn Read) -> std::io::Result<()>,
) -> Result<Contents, String> {
    let not = || w("wr_import_not_backup");
    let mut zip = zip::ZipArchive::new(input).map_err(|_| not())?;
    let mut json_text: Option<String> = None;
    let mut receipts_text: Option<String> = None;
    for i in 0..zip.len().min(MAX_ENTRIES) {
        let Ok(mut e) = zip.by_index(i) else { continue };
        if e.is_dir() {
            continue;
        }
        let Ok(name) = e.name().map(|n| n.to_string()) else {
            continue;
        };
        if name.contains("..") || name.starts_with('/') || name.contains('\\') {
            continue;
        }
        if name == JSON || name == RECEIPTS {
            if e.size() > MAX_JSON {
                return Err(not());
            }
            let mut s = String::new();
            (&mut e)
                .take(MAX_JSON + 1)
                .read_to_string(&mut s)
                .map_err(|_| not())?;
            if s.len() as u64 > MAX_JSON {
                return Err(not());
            }
            if name == JSON {
                json_text = Some(s);
            } else {
                receipts_text = Some(s);
            }
        } else if name.starts_with("files/") && e.size() <= max_file {
            let mut limited = Limited {
                inner: &mut e,
                left: max_file,
            };
            // a file that turns out bigger than it said is left out, the rest carries on
            let _ = keep(&name, &mut limited);
        }
    }
    let mut out = parse(&json_text.ok_or_else(not)?, ctx)?;
    if let Some(r) = receipts_text {
        if let Ok(more) = parse(&r, ctx) {
            out.receipts.extend(more.receipts);
        }
    }
    Ok(out)
}

/// Lets at most so many bytes through; more is an error (an entry that says it's small but isn't).
pub struct Limited<'a> {
    inner: &'a mut dyn Read,
    left: u64,
}

impl<'a> Limited<'a> {
    /// At most `max` bytes of `inner`.
    pub fn new(inner: &'a mut dyn Read, max: u64) -> Limited<'a> {
        Limited { inner, left: max }
    }
}

impl Read for Limited<'_> {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        let n = self.inner.read(buf)?;
        let n64 = n as u64;
        if n64 > self.left {
            return Err(std::io::Error::other("too big"));
        }
        self.left -= n64;
        Ok(n)
    }
}

/// The same warranty already here (an earlier import of this file): not added twice.
pub fn same(a: &Warranty, b: &Warranty) -> bool {
    let set = |x: &Warranty| x.serials.iter().cloned().collect::<HashSet<_>>();
    a.id == b.id
        || (a.name.trim().to_lowercase() == b.name.trim().to_lowercase()
            && a.purchase_date == b.purchase_date
            && set(a) == set(b))
}

/// The same receipt already here.
pub fn same_receipt(a: &Receipt, b: &Receipt) -> bool {
    a.id == b.id || (!a.file.hash.is_empty() && a.file.hash == b.file.hash)
}

/// Warranties brought in, made ready to add as new ones of yours (0.20.4's `Importer.add`): ones already here and
/// ones without a name are skipped; each gets a new id, comes off any server, and goes where new warranties go
/// (shared with the household stays so; shared with people of another server can't be). Their files still hold the
/// path to take them in from; [`fix_cover`] once they're taken.
pub fn prepare(
    have: &[Warranty],
    list: Vec<Warranty>,
    new_place: &str,
    currency: &str,
    ctx: &Ctx,
) -> Vec<Warranty> {
    let mut out: Vec<Warranty> = Vec::new();
    for mut x in list {
        if x.name.trim().is_empty() || have.iter().chain(out.iter()).any(|h| same(h, &x)) {
            continue;
        }
        x.id = ctx.new_id();
        let household = x
            .place
            .share
            .split(';')
            .next()
            .unwrap_or("")
            .starts_with("household");
        x.place.share = if new_place == "household" || household {
            "household".into()
        } else {
            "private".into()
        };
        x.place.remote.clear();
        x.place.rev = 0;
        x.place.dirty = false;
        x.place.owner.clear();
        x.place.owner_id.clear();
        x.place.view_only = false;
        x.place.phone_only = new_place == "phone";
        if x.currency.is_empty() {
            x.currency = currency.into();
        }
        out.push(x);
    }
    out
}

/// The picture is kept only when its file came in too.
pub fn fix_cover(x: &mut Warranty) {
    if !x.files.iter().any(|a| a.id == x.cover) {
        x.cover.clear();
    }
}

/// The JSON of a receipt list or warranty list, as an object map (for tests and readers).
pub fn object(text: &str) -> Option<Map<String, Value>> {
    serde_json::from_str::<Value>(text)
        .ok()?
        .as_object()
        .cloned()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::record::{Claim, OTHER, RECEIPT};
    use jiff::civil::Date;
    use std::collections::HashMap;
    use std::io::Cursor;

    fn ctx() -> Ctx {
        Ctx::new(Date::new(2026, 12, 5).unwrap(), 0, 11)
    }

    // 0.20.4's BackupTest, as vectors
    #[test]
    fn zip_round_trip_with_files() {
        let c = ctx();
        let a = Attachment::new(
            "11111111-2222-3333-4444-555555555555",
            "receipt.jpg",
            RECEIPT,
            "image/jpeg",
            3,
        );
        let mut x = Warranty::new("w", &c);
        x.name = "Camera".into();
        x.purchase_date = "2026-01-01".into();
        x.years = 1;
        x.files.push(a.clone());
        let mut k = Claim::new("k", &c);
        k.description = "Lens".into();
        let mut b = a.clone();
        b.id = "99999999-2222-3333-4444-555555555555".into();
        b.kind = OTHER.into();
        k.files.push(b);
        x.claims.push(k);
        let r = Receipt::new(
            "r",
            Attachment::new("r1", "scan.pdf", RECEIPT, "application/pdf", 3),
            Date::new(2026, 1, 2).unwrap(),
            &c,
        );
        let mut buf = Cursor::new(Vec::new());
        write(&mut buf, &[&x], &[&r], &mut |_a: &Attachment| {
            Some(Box::new(Cursor::new(b"abc".to_vec())) as Box<dyn Read>)
        })
        .unwrap();
        let mut got: HashMap<String, String> = HashMap::new();
        let back = read_zip(
            Cursor::new(buf.into_inner()),
            MAX_FILE,
            &c,
            &mut |p: &str, r: &mut dyn Read| {
                let mut s = String::new();
                r.read_to_string(&mut s)?;
                got.insert(p.into(), s);
                Ok(())
            },
        )
        .unwrap();
        assert_eq!(back.warranties.len(), 1);
        assert_eq!(back.warranties[0].name, "Camera");
        assert_eq!(back.warranties[0].files[0].file, path(&a));
        assert_eq!(got.get(&path(&a)).map(String::as_str), Some("abc"));
        assert_eq!(got.len(), 3);
        assert_eq!(back.warranties[0].claims[0].description, "Lens");
        assert_eq!(back.receipts.len(), 1);
        assert_eq!(back.receipts[0].file.file, "files/r1.pdf");
    }

    #[test]
    fn the_json_is_0_20_4s_shape() {
        let c = ctx();
        let mut x = Warranty::new("w", &c);
        x.name = "Fan".into();
        let t = warranties_text(&[&x]);
        assert!(t.starts_with("{\n  \"app\": \"warranty\",\n  \"version\": 1,"));
        let o = object(&t).unwrap();
        let first = &o["warranties"][0];
        assert_eq!(first["id"], "w");
        assert_eq!(first["share"], "private");
        assert_eq!(first["phoneOnly"], false);
        assert!(first.get("remote").is_none());
    }

    #[test]
    fn just_the_json_and_someone_elses() {
        let c = ctx();
        let back = parse(
            r#"{"app":"warranty","version":1,"warranties":[{"name":"Fan"}]}"#,
            &c,
        )
        .unwrap();
        assert_eq!(back.warranties[0].name, "Fan");
        assert_eq!(
            parse(r#"{"app":"recipes"}"#, &c).unwrap_err(),
            "That isn't a Plenty Warranty backup"
        );
        assert!(read_zip(
            Cursor::new(b"PK not really".to_vec()),
            MAX_FILE,
            &c,
            &mut |_: &str, _: &mut dyn Read| Ok(())
        )
        .is_err());
    }

    #[test]
    fn the_same_one_isnt_added_twice() {
        let c = ctx();
        let mk = |name: &str, date: &str| {
            let mut x = Warranty::new(&c.new_id(), &c);
            x.name = name.into();
            x.purchase_date = date.into();
            x.serials = vec!["1".into()];
            x
        };
        let a = mk("TV ", "2026-01-01");
        assert!(same(&a, &mk("tv", "2026-01-01")));
        assert!(!same(&a, &mk("tv", "2026-01-02")));
        let mut household = mk("Fridge", "2026-01-01");
        household.place.share = "household:view;p1".into();
        household.place.remote = "dev.x".into();
        let ready = prepare(
            std::slice::from_ref(&a),
            vec![mk("TV", "2026-01-01"), household, mk("", "")],
            "private",
            "AUD",
            &c,
        );
        assert_eq!(ready.len(), 1);
        assert_eq!(ready[0].place.share, "household");
        assert_eq!(ready[0].place.remote, "");
        assert_eq!(ready[0].currency, "AUD");
        let phone = prepare(&[], vec![mk("Kettle", "")], "phone", "AUD", &c);
        assert!(phone[0].place.phone_only);
    }

    #[test]
    fn a_big_file_is_stopped() {
        let data = vec![0u8; 100];
        let mut src: &[u8] = &data;
        let mut l = Limited::new(&mut src, 50);
        let mut out = Vec::new();
        assert!(l.read_to_end(&mut out).is_err());
        let mut src2: &[u8] = &data;
        let mut l2 = Limited::new(&mut src2, 100);
        assert!(l2.read_to_end(&mut Vec::new()).is_ok());
    }
}
