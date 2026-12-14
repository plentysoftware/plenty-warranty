//! Sync with another device and Sync through a folder for Warranty (0.20.4's `WarrantySyncSource`), through Plenty
//! Core's runner (`plenty_sync::phone::runner`): your warranties and receipts on their own with every file, named by
//! its SHA-256. A record keeps one id everywhere (`uid`), so Kotlin and Rust phones pair both ways. Left out both
//! ways: "This phone only", and what other people share with you.

use std::io::Read;
use std::sync::{Mutex, MutexGuard};

use plenty_sync::phone::core::{FileRef, Records, Store as SyncStore};
use serde_json::{Map, Value};
use warranty::phone::{self as rules, Write};
use warranty::sync::COLLECTION;

use crate::keep::Kept;
use crate::phone::Phone;

/// The app's key, as other phones know it.
pub const APP: &str = "warranty";
/// The background job that syncs with your other devices and the folder.
pub const JOB: &str = crate::phone::jobs::OTHER;

/// Warranty's records for the runner.
pub struct WarrantyRecords<'a> {
    kept: &'a Mutex<Kept>,
    today: jiff::civil::Date,
    now: i64,
    seed: u64,
    changed: Mutex<bool>,
}

impl<'a> WarrantyRecords<'a> {
    /// Warranty's records now.
    pub fn new(kept: &'a Mutex<Kept>, phone: &dyn Phone) -> WarrantyRecords<'a> {
        WarrantyRecords {
            kept,
            today: crate::phone::today(phone),
            now: phone.now(),
            seed: phone.seed(),
            changed: Mutex::new(false),
        }
    }

    fn ctx(&self) -> warranty::record::Ctx {
        warranty::record::Ctx::new(self.today, self.now, self.seed)
    }

    fn t(&self) -> MutexGuard<'_, Kept> {
        self.kept.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn mark(&self) {
        *self.changed.lock().unwrap_or_else(|e| e.into_inner()) = true;
    }

    /// Whether anything changed here.
    pub fn did_change(&self) -> bool {
        *self.changed.lock().unwrap_or_else(|e| e.into_inner())
    }
}

impl SyncStore for WarrantyRecords<'_> {
    fn records(&self, collection: &str) -> Result<Records, String> {
        if collection != COLLECTION {
            return Ok(Vec::new());
        }
        let t = self.t();
        let c = self.ctx();
        let mut out: Records = t
            .warranties(&c)
            .iter()
            .filter(|x| rules::allowed(&x.place))
            .map(|x| (x.id.clone(), rules::warranty_data(x)))
            .collect();
        out.extend(
            t.receipts(&c)
                .iter()
                .filter(|r| rules::allowed(&r.place))
                .map(|r| (r.id.clone(), rules::receipt_data(r))),
        );
        Ok(out)
    }

    fn changed_of(&self, _collection: &str, data: &Map<String, Value>) -> Option<i64> {
        rules::changed_of(data)
    }

    fn shared_id_of(&self, _c: &str, local: &str, _data: &Map<String, Value>) -> Option<String> {
        Some(local.to_string())
    }

    fn write(
        &self,
        collection: &str,
        local: Option<&str>,
        data: &Map<String, Value>,
    ) -> Result<Option<String>, String> {
        if collection != COLLECTION {
            return Ok(None);
        }
        let t = self.t();
        let c = self.ctx();
        let now = self.now;
        let saved = match warranty::record::kind_of(data).as_str() {
            "receipt" => match rules::write_receipt(local, data, &|id| t.receipt(id, &c), &c) {
                Write::Save(r) => t.save_receipt(&r, now).map(|_| Some(r.id)),
                Write::Skip => Ok(None),
            },
            _ => match rules::write_warranty(local, data, &|id| t.warranty(id, &c), &c) {
                Write::Save(x) => t.save_warranty(&x, now).map(|_| Some(x.id)),
                Write::Skip => Ok(None),
            },
        }
        .map_err(|p| p.0)?;
        if saved.is_some() {
            self.mark();
        }
        Ok(saved)
    }

    fn delete(&self, collection: &str, local: &str) -> Result<(), String> {
        if collection != COLLECTION {
            return Ok(());
        }
        let t = self.t();
        let c = self.ctx();
        let mine = t
            .warranty(local, &c)
            .map(|x| x.place)
            .or_else(|| t.receipt(local, &c).map(|r| r.place))
            .is_some_and(|p| rules::allowed(&p));
        if mine {
            t.store
                .delete(COLLECTION, local, self.now)
                .map_err(|e| e.to_string())?;
            self.mark();
        }
        Ok(())
    }

    fn files(&self, _collection: &str, data: &Map<String, Value>) -> Vec<FileRef> {
        rules::files(data)
            .into_iter()
            .map(|f| FileRef {
                hash: f.hash,
                size: f.size,
                name: f.mime,
            })
            .collect()
    }

    fn open_file(&self, _collection: &str, file: &FileRef) -> Option<Box<dyn Read>> {
        let t = self.t();
        let c = self.ctx();
        if !rules::may_send(&file.hash, &t.warranties(&c), &t.receipts(&c)) {
            return None;
        }
        let h = plenty_model::source::FileHash::parse(&file.hash)?;
        let f = t.store.open_kept(&h).ok()?;
        Some(Box::new(f))
    }

    fn save_file(&self, _collection: &str, file: &FileRef, path: &std::path::Path) -> bool {
        let Ok(mut f) = std::fs::File::open(path) else {
            return false;
        };
        let t = self.t();
        match t.store.keep_file(&mut f, crate::MAX_FILE) {
            Ok((h, _)) if h.as_str() == file.hash => {
                self.mark();
                true
            }
            _ => false,
        }
    }
}

/// Warranty's side of one sync with your other devices and the folder (Plenty Core's runner), away from the screen.
/// Afterwards, if anything changed here: the widget, and Plenty Connect told.
#[allow(clippy::too_many_arguments)]
pub fn run<'f>(
    phone: &dyn Phone,
    kept: &Mutex<Kept>,
    keep: &plenty_sync::phone::keep::Keep,
    nearby: &dyn plenty_sync::phone::runner::Nearby,
    open_folder: &dyn Fn(&str) -> Option<Box<dyn plenty_sync::phone::folder::Folder + 'f>>,
    backup_password: &dyn Fn() -> Option<String>,
    name: &str,
    joined: bool,
    listen_ms: i64,
    manual: bool,
) -> plenty_sync::phone::runner::Ran {
    use plenty_sync::phone::runner::{self, App};
    let now = phone.now();
    let store = WarrantyRecords::new(kept, phone);
    let app = App {
        app: APP,
        name,
        collections: vec![COLLECTION.to_string()],
        store: &store,
        phone: true,
        folder: true,
        files: true,
    };
    let clock = || {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| i64::try_from(d.as_millis()).unwrap_or(now))
            .unwrap_or(now)
    };
    let ran = runner::run(
        keep,
        &app,
        nearby,
        open_folder,
        backup_password,
        listen_ms,
        manual,
        &clock,
    );
    if ran.changed > 0 || store.did_change() {
        crate::widgets::changed(phone);
        if joined {
            phone.run_job(crate::phone::jobs::SYNC, true);
        }
    }
    phone.log(&format!("other sync: {} changed", ran.changed));
    ran
}

/// The next background round, at the next whole interval on the clock (so paired devices meet), if anything is
/// set up.
pub fn schedule(phone: &dyn Phone, keep: &plenty_sync::phone::keep::Keep, minutes: i64) {
    if keep.is_set_up(phone.now()) {
        let ms = plenty_sync::phone::runner::delay_to_slot(phone.now(), minutes.max(15));
        phone.run_later(JOB, ms / 1000);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fake::Fake;
    use warranty::record::Warranty;

    #[test]
    fn yours_go_to_the_other_device_with_their_files() {
        let a_dir = tempfile::tempdir().unwrap();
        let b_dir = tempfile::tempdir().unwrap();
        let f = Fake::new(1_797_285_600_000, None);
        let c = crate::phone::ctx(&f);
        let a = Kept::open(a_dir.path()).unwrap();
        let mut x = Warranty::new("w1", &c);
        x.name = "Kettle".into();
        x.files.push(
            a.keep_file(&mut &b"photo"[..], "f1", "p.jpg", "photo", "image/jpeg")
                .unwrap(),
        );
        a.save_warranty(&x, 1).unwrap();
        let mut only = Warranty::new("w2", &c);
        only.place.phone_only = true;
        a.save_warranty(&only, 1).unwrap();
        let a = Mutex::new(a);
        let b = Mutex::new(Kept::open(b_dir.path()).unwrap());
        let ra = WarrantyRecords::new(&a, &f);
        let rb = WarrantyRecords::new(&b, &f);
        let recs = ra.records(COLLECTION).unwrap();
        assert_eq!(recs.len(), 1, "This phone only stays out");
        let (_, data) = &recs[0];
        assert_eq!(
            rb.write(COLLECTION, None, data).unwrap().as_deref(),
            Some("w1")
        );
        let files = ra.files(COLLECTION, data);
        assert_eq!(files.len(), 1);
        let mut bytes = Vec::new();
        ra.open_file(COLLECTION, &files[0])
            .unwrap()
            .read_to_end(&mut bytes)
            .unwrap();
        let tmp = b_dir.path().join("part");
        std::fs::write(&tmp, &bytes).unwrap();
        assert!(rb.save_file(COLLECTION, &files[0], &tmp));
        let got = b.lock().unwrap().warranty("w1", &c).unwrap();
        assert!(b.lock().unwrap().has_file(&got.files[0]));
    }
}
