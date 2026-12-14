//! What's kept, once for the whole process: the screens, the reminder check, the notification buttons, the widget,
//! files handed in and the background jobs all share one copy behind a lock, so a change in one is never lost to
//! another. A hook that changes something asks the open screen (if any) to show it again.

use std::cell::RefCell;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock};

use plenty_sync::Client;
use serde_json::Value;
use warranty_logic::connect::{self, Server};
use warranty_logic::keep::Kept;
use warranty_logic::phone::Phone;

static KEPT: OnceLock<Arc<Mutex<Kept>>> = OnceLock::new();

/// Where it's kept: `files/warranty` (beside 0.20.4's files, which stay untouched), or a folder of its own on a
/// computer.
fn dir_of(files: Option<&Path>) -> PathBuf {
    match files {
        Some(f) => f.join("warranty"),
        None => std::env::temp_dir().join("plenty-warranty-computer"),
    }
}

/// The process's copy of what's kept, opened (and taken over from 0.20.4) the first time.
pub fn kept(files: Option<&Path>, phone: &dyn Phone) -> Arc<Mutex<Kept>> {
    KEPT.get_or_init(|| {
        let dir = dir_of(files);
        let mut k = match Kept::open(&dir) {
            Ok(k) => k,
            Err(_) => {
                // a store that can't be opened (a full phone): a fresh one beside it, the old one left alone
                let spare = dir.with_extension("spare");
                match Kept::open(&spare) {
                    Ok(k) => k,
                    Err(_) => {
                        phone.log("kept: nothing could be opened");
                        std::process::abort();
                    }
                }
            }
        };
        if let Err(p) = warranty_logic::takeover::run(&mut k, phone) {
            phone.log(&format!("takeover: stopped ({} words)", p.0.len()));
        }
        Arc::new(Mutex::new(k))
    })
    .clone()
}

/// Locks it (a lock poisoned by a crash elsewhere is still used: what's in it is whole).
pub fn lock(k: &Mutex<Kept>) -> MutexGuard<'_, Kept> {
    k.lock().unwrap_or_else(|e| e.into_inner())
}

thread_local! {
    static HOOKED: RefCell<Option<Box<dyn Fn()>>> = const { RefCell::new(None) };
}

/// The open screen's way of showing what a hook changed (set by `run`).
pub fn on_hooked(f: Box<dyn Fn()>) {
    HOOKED.with(|h| *h.borrow_mut() = Some(f));
}

/// Something changed away from the screen: show it again, if the app is open.
pub fn refresh_ui() {
    let _ = slint::invoke_from_event_loop(|| {
        HOOKED.with(|h| {
            if let Some(f) = h.borrow().as_ref() {
                f();
            }
        });
    });
}

/// A phone for work away from the screen that needs only the time (leaving the server).
pub struct Quiet {
    /// The phone's zone.
    pub zone: String,
    /// Now (ms).
    pub now: i64,
}

impl Phone for Quiet {
    fn now(&self) -> i64 {
        self.now
    }
    fn zone(&self) -> String {
        self.zone.clone()
    }
    fn seed(&self) -> u64 {
        self.now as u64
    }
    fn app_dir(&self) -> Option<PathBuf> {
        None
    }
}

/// plenty-sync's client as a round's server.
pub struct ClientServer<'a>(pub &'a Client);

impl Server for ClientServer<'_> {
    fn call(&self, method: &str, path: &str, body: Option<&Value>) -> Result<Value, String> {
        self.0.call(method, path, body).map_err(|e| e.message)
    }
    fn upload(&self, path: &str, bytes: &[u8], mime: &str) -> Result<Value, String> {
        self.0.upload(path, bytes, mime).map_err(|e| e.message)
    }
    fn download(&self, path: &str) -> Result<Vec<u8>, String> {
        self.0.download(path).map_err(|e| e.message)
    }
    fn person(&self) -> Option<String> {
        self.0.person_id()
    }
    fn prefix(&self) -> Option<String> {
        self.0.prefix()
    }
    fn names(&self) -> HashMap<String, String> {
        self.0.people().into_iter().collect()
    }
    fn is_admin(&self) -> bool {
        // who you are on the server now: an admin sets the household's starting point (0.20.4's `hello` read)
        self.0
            .hello()
            .ok()
            .and_then(|o| o.pointer("/you/person/admin").and_then(Value::as_bool))
            .unwrap_or(false)
    }
}

/// Warranty's settings as the settings copy on Plenty Connect sees them.
struct SettingsCopy(Arc<Mutex<Kept>>);

impl plenty_sync::settings_copy::SettingsFile for SettingsCopy {
    fn settings_json(&self) -> Value {
        warranty_logic::data::settings_json(&lock(&self.0))
    }
    fn take_copy(&self, settings: &Value) {
        let mut t = lock(&self.0);
        warranty_logic::data::take_settings(&mut t, settings);
    }
}

/// One whole sync with Plenty Connect: the round, the settings copy, then the widget and the reminder check.
/// Returns the problem in words, if any.
pub fn sync(phone: &dyn Phone, client: &Client, k: &Arc<Mutex<Kept>>) -> Option<String> {
    if !client.is_joined() {
        return None;
    }
    let result = {
        let mut t = lock(k);
        connect::round(&mut t, phone, &ClientServer(client))
    };
    if result.is_ok() && lock(k).state.own.send_settings {
        let copy = SettingsCopy(k.clone());
        let _ = client.settings_copy(&copy);
    }
    let mut t = lock(k);
    let problem = match result {
        Ok(p) => {
            t.state.own.last_sync = phone.now();
            p
        }
        Err(e) => Some(e),
    };
    t.state.own.last_problem = problem.clone();
    let _ = t.save_state();
    let _ = warranty_logic::remind::check(&mut t, phone);
    drop(t);
    warranty_logic::widgets::changed(phone);
    problem
}
