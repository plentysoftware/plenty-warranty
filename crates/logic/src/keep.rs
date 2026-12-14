//! What's kept (handover §9.1, §9.2): warranties and receipts on their own in Plenty Core's store (collection
//! `warranties`, each record's data in 0.20.4's shape with where it lives), files by hash with the 50 MB limit,
//! claims and files waiting in the bin (collection `warranty_bin`, kept on this phone only), and the app's own state
//! beside the store (`warranty-app.json`: settings, this phone's server state, the reminders already said, deletes
//! still to send, file hashes still to send, whether the takeover ran).
//!
//! Records go to Plenty Connect through the engine's `sync` (0.20.4's shapes), never straight from the store.

use std::collections::HashSet;
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};

use plenty_model::source::FileHash;
use plenty_store::{Store, StoreError};
use serde_json::{json, Map, Value};
use warranty::record::{kind_of, Attachment, Ctx, Receipt, Warranty};
use warranty::settings::{Prefs, Server};
use warranty::sync::COLLECTION;

/// The bin's own collection (claims and files waiting there; never synced).
pub const BIN: &str = "warranty_bin";
/// The app's state file, beside the store.
pub const STATE_FILE: &str = "warranty-app.json";

/// The app's own state.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct State {
    /// The settings (the settings file's keys).
    pub prefs: Prefs,
    /// This phone's server state and the Warracker address.
    pub server: Server,
    /// The reminders already said.
    pub told: HashSet<String>,
    /// Server deletes still to send.
    pub deletes: Vec<String>,
    /// File hashes still to send (they came from another device of yours).
    pub uploads: Vec<String>,
    /// Whether 0.20.4's files were taken over.
    pub took_over: bool,
}

impl State {
    fn to_json(&self) -> Value {
        let mut told: Vec<&String> = self.told.iter().collect();
        told.sort();
        json!({
            "prefs": Value::Object(self.prefs.values.clone()),
            "server": {
                "household_defaults": self.server.household_defaults,
                "is_admin": self.server.is_admin,
                "warracker_url": self.server.warracker_url,
                "warracker_user": self.server.warracker_user,
            },
            "told": told,
            "deletes": self.deletes,
            "uploads": self.uploads,
            "tookOver": self.took_over,
        })
    }

    fn from_json(v: &Value) -> State {
        let texts = |k: &str| -> Vec<String> {
            v.get(k)
                .and_then(Value::as_array)
                .map(|a| {
                    a.iter()
                        .filter_map(|x| x.as_str().map(String::from))
                        .collect()
                })
                .unwrap_or_default()
        };
        let s = v.get("server").cloned().unwrap_or_default();
        State {
            prefs: Prefs::new(
                v.get("prefs")
                    .and_then(Value::as_object)
                    .cloned()
                    .unwrap_or_default(),
            ),
            server: Server {
                household_defaults: s
                    .get("household_defaults")
                    .and_then(Value::as_str)
                    .map(String::from),
                is_admin: s.get("is_admin").and_then(Value::as_bool).unwrap_or(false),
                warracker_url: s
                    .get("warracker_url")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .into(),
                warracker_user: s
                    .get("warracker_user")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .into(),
            },
            told: texts("told").into_iter().collect(),
            deletes: texts("deletes"),
            uploads: texts("uploads"),
            took_over: v.get("tookOver").and_then(Value::as_bool).unwrap_or(false),
        }
    }
}

/// Something went wrong keeping things, in plain words.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Problem(pub String);

impl From<StoreError> for Problem {
    fn from(e: StoreError) -> Problem {
        match e {
            StoreError::TooBig => Problem(warranty::words::w("wr_file_too_big")),
            _ => Problem(warranty::words::w("wr_went_wrong")),
        }
    }
}

impl From<std::io::Error> for Problem {
    fn from(_: std::io::Error) -> Problem {
        Problem(warranty::words::w("wr_file_unreadable"))
    }
}

/// Everything kept.
pub struct Kept {
    /// Plenty Core's store.
    pub store: Store,
    dir: PathBuf,
    /// The app's own state.
    pub state: State,
}

impl Kept {
    /// Opens (or makes) what's kept in `dir`.
    pub fn open(dir: &Path) -> Result<Kept, Problem> {
        fs::create_dir_all(dir)?;
        let store = Store::open(&dir.join("store"))?;
        let state = fs::read_to_string(dir.join(STATE_FILE))
            .ok()
            .and_then(|t| serde_json::from_str::<Value>(&t).ok())
            .map(|v| State::from_json(&v))
            .unwrap_or_default();
        Ok(Kept {
            store,
            dir: dir.to_path_buf(),
            state,
        })
    }

    /// Writes the app's state (whole, then moved into place).
    pub fn save_state(&self) -> Result<(), Problem> {
        let tmp = self.dir.join(format!("{STATE_FILE}.tmp"));
        fs::write(&tmp, self.state.to_json().to_string())?;
        fs::rename(tmp, self.dir.join(STATE_FILE))?;
        Ok(())
    }

    fn records(&self, kind: &str) -> Vec<Map<String, Value>> {
        self.store
            .list(COLLECTION)
            .unwrap_or_default()
            .into_iter()
            .filter(|s| !s.deleted)
            .filter_map(|s| s.data.as_object().cloned())
            .filter(|o| kind_of(o) == kind)
            .collect()
    }

    /// Every warranty here.
    pub fn warranties(&self, ctx: &Ctx) -> Vec<Warranty> {
        self.records("warranty")
            .iter()
            .map(|o| Warranty::from_json(o, ctx))
            .collect()
    }

    /// Every receipt on its own here.
    pub fn receipts(&self, ctx: &Ctx) -> Vec<Receipt> {
        self.records("receipt")
            .iter()
            .map(|o| Receipt::from_json(o, ctx))
            .collect()
    }

    /// One warranty.
    pub fn warranty(&self, id: &str, ctx: &Ctx) -> Option<Warranty> {
        let s = self.store.get(COLLECTION, id).ok().flatten()?;
        let o = s.data.as_object()?;
        (!s.deleted && kind_of(o) == "warranty").then(|| Warranty::from_json(o, ctx))
    }

    /// One receipt on its own.
    pub fn receipt(&self, id: &str, ctx: &Ctx) -> Option<Receipt> {
        let s = self.store.get(COLLECTION, id).ok().flatten()?;
        let o = s.data.as_object()?;
        (!s.deleted && kind_of(o) == "receipt").then(|| Receipt::from_json(o, ctx))
    }

    /// Saves a warranty as it is.
    pub fn save_warranty(&self, x: &Warranty, now: i64) -> Result<(), Problem> {
        self.store.put(COLLECTION, &x.id, x.to_json(), now)?;
        self.store
            .set_here_only(COLLECTION, &x.id, x.place.phone_only)?;
        Ok(())
    }

    /// Saves a receipt on its own as it is.
    pub fn save_receipt(&self, r: &Receipt, now: i64) -> Result<(), Problem> {
        self.store.put(COLLECTION, &r.id, r.to_json(), now)?;
        self.store
            .set_here_only(COLLECTION, &r.id, r.place.phone_only)?;
        Ok(())
    }

    /// Takes a record off this phone without the bin (it went from the server, or it's moved onto a warranty).
    pub fn forget(&self, id: &str) -> Result<(), Problem> {
        self.store.forget(COLLECTION, id)?;
        Ok(())
    }

    /// Keeps a file (a piece at a time, by its hash, 50 MB at most) and gives the attachment for it.
    pub fn keep_file(
        &self,
        data: &mut dyn Read,
        id: &str,
        name: &str,
        kind: &str,
        mime: &str,
    ) -> Result<Attachment, Problem> {
        let (hash, size) = self.store.keep_file(data, crate::MAX_FILE)?;
        let safe = warranty::record::safe_name(name);
        let mut a = Attachment::new(
            id,
            if safe.is_empty() { "file" } else { &safe },
            kind,
            mime,
            i64::try_from(size).unwrap_or(i64::MAX),
        );
        a.hash = hash.as_str().to_string();
        Ok(a)
    }

    /// Whether a file is on this phone (not only on the server).
    pub fn has_file(&self, a: &Attachment) -> bool {
        FileHash::parse(&a.hash).is_some_and(|h| self.store.has_file(&h))
    }

    /// Every hash something kept here names (records, the bin): what the store keeps when tidying.
    pub fn used_hashes(&self) -> HashSet<String> {
        let mut used = HashSet::new();
        let mut take = |v: &Value| collect_hashes(v, &mut used);
        for c in [COLLECTION, BIN] {
            for s in self.store.list(c).unwrap_or_default() {
                take(&s.data);
            }
            for s in self.store.bin(c).unwrap_or_default() {
                take(&s.data);
            }
        }
        used
    }

    /// Lets go of files nothing names any more (a day after they were kept).
    pub fn tidy_files(&self, now: i64) -> Result<usize, Problem> {
        Ok(self.store.tidy_files(&self.used_hashes(), now)?)
    }
}

fn collect_hashes(v: &Value, out: &mut HashSet<String>) {
    match v {
        Value::Object(o) => {
            if let Some(Value::String(h)) = o.get("hash") {
                if warranty::record::is_hash(h) {
                    out.insert(h.clone());
                }
            }
            o.values().for_each(|x| collect_hashes(x, out));
        }
        Value::Array(a) => a.iter().for_each(|x| collect_hashes(x, out)),
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use warranty::record::RECEIPT;

    #[test]
    fn records_files_and_state_kept() {
        let dir = tempfile::tempdir().unwrap();
        let ctx = Ctx::new(jiff::civil::date(2026, 12, 15), 1_000, 1);
        let k = Kept::open(dir.path()).unwrap();
        let mut x = Warranty::new("w1", &ctx);
        x.name = "Kettle".into();
        let a = k
            .keep_file(
                &mut &b"receipt bytes"[..],
                "f1",
                "../Receipt.pdf",
                RECEIPT,
                "application/pdf",
            )
            .unwrap();
        assert_eq!(a.name, "Receipt.pdf");
        assert_eq!(a.size, 13);
        assert!(k.has_file(&a));
        x.files.push(a.clone());
        k.save_warranty(&x, 1_000).unwrap();
        let r = Receipt::new("r1", a.clone(), ctx.today, &ctx);
        k.save_receipt(&r, 1_000).unwrap();
        assert_eq!(k.warranties(&ctx), [x.clone()]);
        assert_eq!(k.receipts(&ctx), [r]);
        assert!(k.warranty("r1", &ctx).is_none());
        assert!(k.used_hashes().contains(&a.hash));
        let mut k2 = Kept::open(dir.path()).unwrap();
        k2.state.told.insert("w1:2026-12-24:7".into());
        k2.state.prefs.values.insert("sort".into(), json!("name"));
        k2.save_state().unwrap();
        let k3 = Kept::open(dir.path()).unwrap();
        assert!(k3.state.told.contains("w1:2026-12-24:7"));
        assert_eq!(k3.state.prefs.sort(), "name");
        assert!(matches!(
            k3.keep_file(&mut std::io::repeat(0).take(crate::MAX_FILE + 1), "big", "big.bin", "other", "x"),
            Err(Problem(p)) if p.contains("50 MB")
        ));
    }
}
