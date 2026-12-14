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
use plenty_ui::lock::Lock;
use plenty_ui::shared::Shared;
use serde_json::{json, Map, Value};
use warranty::record::{kind_of, Attachment, Ctx, Receipt, Warranty};
use warranty::settings::{Prefs, Server};
use warranty::sync::COLLECTION;

/// The bin's own collection (claims and files waiting there; never synced).
pub const BIN: &str = "warranty_bin";
/// The app's state file, beside the store.
pub const STATE_FILE: &str = "warranty-app.json";

/// This phone's own: never exported, never sent.
#[derive(Debug, Clone, PartialEq)]
pub struct Own {
    /// First open is done.
    pub welcomed: bool,
    /// The Claims page's chip (`open`, `closed`, `all`).
    pub claim_chip: String,
    /// The Receipts page's chip (`receipt`, `photo`, `manual`, `all`).
    pub file_chip: String,
    /// Where the last pull from Plenty Connect got to.
    pub since: i64,
    /// When the last sync finished (ms), or 0.
    pub last_sync: i64,
    /// The last sync's problem, in plain words.
    pub last_problem: Option<String>,
    /// How often to sync in the background (minutes).
    pub sync_minutes: i64,
    /// What this app sends: warranties (with receipts and claims), and the reminder settings.
    pub send_warranties: bool,
    /// What this app sends: your reminder settings.
    pub send_settings: bool,
    /// Backups: OFF, DAILY or WEEKLY (Plenty Core's page).
    pub backup_every: String,
    /// The folder backups go to (a tree address), if picked.
    pub backup_folder: Option<String>,
    /// A locked copy on Plenty Connect too.
    pub backup_to_connect: bool,
    /// When the last backup was made (ms).
    pub backup_last: i64,
    /// The last backup's problem.
    pub backup_problem: Option<String>,
    /// How many backups stay in the folder (the person's choice), else Plenty Core's.
    pub backup_keep: Option<usize>,
    /// Your person id on Plenty Connect, as last heard.
    pub person: Option<String>,
    /// When the daily reminder check last ran (ms).
    pub checked: i64,
}

impl Default for Own {
    fn default() -> Self {
        Own {
            welcomed: false,
            claim_chip: "open".into(),
            file_chip: "receipt".into(),
            since: 0,
            last_sync: 0,
            last_problem: None,
            sync_minutes: 15,
            send_warranties: true,
            send_settings: true,
            backup_every: "OFF".into(),
            backup_folder: None,
            backup_to_connect: false,
            backup_last: 0,
            backup_problem: None,
            backup_keep: None,
            person: None,
            checked: 0,
        }
    }
}

impl Own {
    fn to_json(&self) -> Value {
        json!({
            "welcomed": self.welcomed,
            "claim_chip": self.claim_chip,
            "file_chip": self.file_chip,
            "since": self.since,
            "last_sync": self.last_sync,
            "last_problem": self.last_problem,
            "sync_minutes": self.sync_minutes,
            "send_warranties": self.send_warranties,
            "send_settings": self.send_settings,
            "backup_every": self.backup_every,
            "backup_folder": self.backup_folder,
            "backup_to_connect": self.backup_to_connect,
            "backup_last": self.backup_last,
            "backup_problem": self.backup_problem,
            "backup_keep": self.backup_keep,
            "person": self.person,
            "checked": self.checked,
        })
    }

    fn from_json(p: &Value) -> Own {
        let d = Own::default();
        let b = |k: &str, v: bool| p.get(k).and_then(Value::as_bool).unwrap_or(v);
        let i = |k: &str, v: i64| p.get(k).and_then(Value::as_i64).unwrap_or(v);
        let s = |k: &str| {
            p.get(k)
                .and_then(Value::as_str)
                .filter(|v| !v.is_empty())
                .map(str::to_string)
        };
        Own {
            welcomed: b("welcomed", false),
            claim_chip: s("claim_chip").unwrap_or(d.claim_chip),
            file_chip: s("file_chip").unwrap_or(d.file_chip),
            since: i("since", 0),
            last_sync: i("last_sync", 0),
            last_problem: s("last_problem"),
            sync_minutes: i("sync_minutes", 15),
            send_warranties: b("send_warranties", true),
            send_settings: b("send_settings", true),
            backup_every: s("backup_every").unwrap_or(d.backup_every),
            backup_folder: s("backup_folder"),
            backup_to_connect: b("backup_to_connect", false),
            backup_last: i("backup_last", 0),
            backup_problem: s("backup_problem"),
            backup_keep: p
                .get("backup_keep")
                .and_then(Value::as_u64)
                .and_then(|n| usize::try_from(n).ok()),
            person: s("person"),
            checked: i("checked", 0),
        }
    }
}

/// The app's own state.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct State {
    /// The shared settings (look, accessibility, region, screenshots, the bin): Plenty Core's.
    pub shared: Shared,
    /// App lock.
    pub lock: Lock,
    /// This phone's own.
    pub own: Own,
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
            "Prefs": Value::Object(self.shared.to_prefs()),
            "lock": Value::Object(self.lock.to_prefs()),
            "phone": self.own.to_json(),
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
        let obj = |k: &str| {
            v.get(k)
                .and_then(Value::as_object)
                .cloned()
                .unwrap_or_default()
        };
        State {
            shared: Shared::from_prefs(&obj("Prefs")),
            lock: Lock::from_prefs(&obj("lock")),
            own: Own::from_json(&v.get("phone").cloned().unwrap_or_default()),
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

/// A row of the recycle bin: its id (`w:<id>` a warranty or receipt, `b:<id>` a claim or a file), its words and
/// when it went in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BinRow {
    /// Its id, for Bring it back.
    pub id: String,
    /// What it is.
    pub title: String,
    /// Its kind, in words.
    pub detail: String,
    /// When it went in (ms).
    pub at: i64,
}

impl Kept {
    /// The recycle bin, newest first.
    pub fn bin_rows(&self) -> Vec<BinRow> {
        let mut rows: Vec<BinRow> = Vec::new();
        for s in self.store.bin(COLLECTION).unwrap_or_default() {
            let o = s.data.as_object().cloned().unwrap_or_default();
            let receipt = kind_of(&o) == "receipt";
            let name = o
                .get(if receipt { "shop" } else { "name" })
                .and_then(Value::as_str)
                .filter(|n| !n.trim().is_empty())
                .map(str::to_string)
                .unwrap_or_else(|| {
                    warranty::words::w(if receipt {
                        "wr_receipt_title_default"
                    } else {
                        "wr_untitled"
                    })
                });
            rows.push(BinRow {
                id: format!("w:{}", s.id),
                title: name,
                detail: warranty::words::w(if receipt {
                    "wr_kind_receipt"
                } else {
                    "wr_tab_warranties"
                }),
                at: s.deleted_at.unwrap_or(0),
            });
        }
        for s in self.store.bin(BIN).unwrap_or_default() {
            rows.push(BinRow {
                id: format!("b:{}", s.id),
                title: s
                    .data
                    .get("title")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_string(),
                detail: String::new(),
                at: s.deleted_at.unwrap_or(0),
            });
        }
        rows.sort_by_key(|r| std::cmp::Reverse(r.at));
        rows
    }

    /// Lets go of what's been in the bin 30 days.
    pub fn tidy_bin(&self, now: i64) {
        let _ = self.store.empty_bin(now, false);
    }

    /// Empty bin: everything in it, now.
    pub fn empty_bin(&self, now: i64) {
        let _ = self.store.empty_bin(now, true);
    }

    /// Where it's all kept.
    pub fn dir(&self) -> &Path {
        &self.dir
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
