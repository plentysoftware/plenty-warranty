//! The takeover of 0.20.4 (handover §9.1), run once on the first start of 0.21.0: its warranties with every field,
//! their files moved into the store by hash (no file fetched again from the server), the deletes still to send,
//! the settings (the same keys), this phone's server state, the file hashes still to send, the reminders already
//! said (nobody hears one twice) and the bin's `warranty` entries. The old files are only read, never changed or
//! deleted (the Standard keeps them 30 days); a damaged `warranties.json` is left as it is and nothing is taken from
//! it. Plenty Core's shared takeover (Plenty Connect, pairing, folder sync, backups, App lock) runs beside this.

use std::collections::HashMap;
use std::fs;
use std::path::Path;

use plenty_store::takeover::{read_bin, read_prefs, Pref};
use serde_json::{Map, Value};
use warranty::takeover as old;

use crate::keep::{Kept, Problem};
use crate::phone::{ctx, Phone};

/// What the takeover found.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Report {
    /// Warranties taken over.
    pub warranties: usize,
    /// Files moved into the store.
    pub files: usize,
    /// Files named but not on the phone (only on the server: fetched by the next sync).
    pub missing: usize,
    /// Bin entries brought across.
    pub bin: usize,
    /// Whether `warranties.json` was there but couldn't be read.
    pub damaged: bool,
}

fn prefs(dir: &Path, name: &str) -> Map<String, Value> {
    fs::read_to_string(dir.join("shared_prefs").join(format!("{name}.xml")))
        .ok()
        .and_then(|x| read_prefs(&x).ok())
        .map(|m| m.into_iter().map(|(k, v)| (k, v.plain())).collect())
        .unwrap_or_default()
}

/// Runs the takeover once, if 0.20.4 left anything. Safe to call on every start.
pub fn run(k: &mut Kept, phone: &dyn Phone) -> Result<Report, Problem> {
    let mut report = Report::default();
    if k.state.took_over {
        return Ok(report);
    }
    let Some(dir) = phone.app_dir() else {
        return Ok(report);
    };
    let c = ctx(phone);
    let files = dir.join("files");
    if let Ok(text) = fs::read_to_string(files.join(old::WARRANTIES_FILE)) {
        match old::warranties(&text, &c) {
            None => report.damaged = true,
            Some(mut list) => {
                let mut hashes: HashMap<String, String> = HashMap::new();
                for (_, _, name) in old::files_to_move(&list) {
                    if hashes.contains_key(&name) {
                        continue;
                    }
                    match fs::File::open(files.join(old::ATTACHMENTS).join(&name)) {
                        Ok(mut f) => {
                            let (hash, _) = k.store.keep_file(&mut f, crate::MAX_FILE)?;
                            hashes.insert(name, hash.as_str().to_string());
                            report.files += 1;
                        }
                        Err(_) => report.missing += 1,
                    }
                }
                old::set_hashes(&mut list, &|name| hashes.get(name).cloned());
                for x in list.iter_mut() {
                    // the folder name means nothing now: the store knows each file by its hash
                    for a in x.files.iter_mut() {
                        a.file.clear();
                    }
                    for cl in x.claims.iter_mut() {
                        for a in cl.files.iter_mut() {
                            a.file.clear();
                        }
                    }
                    k.save_warranty(x, phone.now())?;
                }
                report.warranties = list.len();
            }
        }
    }
    if let Ok(text) = fs::read_to_string(files.join(old::REMOTE_DELETES)) {
        for d in old::remote_deletes(&text) {
            if !k.state.deletes.contains(&d) {
                k.state.deletes.push(d);
            }
        }
    }
    let p = prefs(&dir, warranty::settings::FILE);
    for (key, v) in old::settings_values(&p) {
        k.state.prefs.values.insert(key, v);
    }
    k.state.server = old::server(&prefs(&dir, warranty::settings::SERVER_FILE), &p);
    k.state.uploads = old::uploads(&prefs(&dir, warranty::settings::UPLOADS_FILE));
    if let Some(Value::Array(keys)) = prefs(&dir, warranty::settings::TOLD_FILE).get("keys") {
        let keys: Vec<String> = keys
            .iter()
            .filter_map(|x| x.as_str().map(String::from))
            .collect();
        k.state.told.extend(old::told(&keys));
    }
    if let Ok(text) = fs::read_to_string(files.join(plenty_store::takeover::BIN_FILE)) {
        for e in read_bin(&text).unwrap_or_default() {
            if e.kind != old::BIN_KIND {
                continue;
            }
            let here = |id: &str| k.warranty(id, &c).is_some();
            if let Some(x) = old::from_bin(&e.data, &here, &c) {
                k.save_warranty(&x, phone.now())?;
                k.store.delete(warranty::sync::COLLECTION, &x.id, e.at)?;
                report.bin += 1;
            }
        }
    }
    // the shared settings (look, region, screenshots, the bin) and App lock, as Plenty Core reads them for every app;
    // someone who had App lock on stays locked
    let main = prefs(&dir, plenty_store::takeover::MAIN_PREFS);
    if !main.is_empty() {
        k.state.shared = plenty_ui::shared::Shared::from_prefs(&main);
        k.state.lock = plenty_ui::lock::Lock::from_prefs(&main);
    }
    // someone updating from 0.20.4 has seen first open already
    k.state.own.welcomed =
        k.state.own.welcomed || report.warranties > 0 || !p.is_empty() || !main.is_empty();
    k.state.took_over = true;
    k.save_state()?;
    phone.log(&format!(
        "takeover: {} warranties, {} files, {} not here, {} in the bin{}",
        report.warranties,
        report.files,
        report.missing,
        report.bin,
        if report.damaged {
            ", warranties.json damaged"
        } else {
            ""
        }
    ));
    Ok(report)
}

/// The kind of value a 0.20.4 setting had (for tests and readers).
pub fn plain(p: &Pref) -> Value {
    p.plain()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fake::Fake;

    const OLD: &str = include_str!("../../warranty/tests/vectors/warranties-0.20.4.json");

    #[test]
    fn takes_over_0_20_4_once() {
        let app = tempfile::tempdir().unwrap();
        let files = app.path().join("files");
        fs::create_dir_all(files.join("attachments")).unwrap();
        fs::create_dir_all(app.path().join("shared_prefs")).unwrap();
        fs::write(files.join("warranties.json"), OLD).unwrap();
        fs::write(files.join("attachments/3f1c2a9b.pdf"), b"%PDF-1.4 receipt").unwrap();
        fs::write(files.join("attachments/77aa01cc.jpg"), b"leak photo").unwrap();
        fs::write(
            files.join("warranty_remote_deletes.txt"),
            "dev_IeapgNCy.gone\n",
        )
        .unwrap();
        fs::write(
            app.path().join("shared_prefs/warranty_prefs.xml"),
            r#"<?xml version='1.0' encoding='utf-8' standalone='yes' ?>
<map>
    <string name="sort">name</string>
    <string name="remind_days">60,14</string>
    <boolean name="own_reminders" value="true" />
    <int name="remind_hour" value="8" />
</map>"#,
        )
        .unwrap();
        fs::write(
            app.path().join("shared_prefs/warranty_server.xml"),
            r#"<?xml version='1.0' encoding='utf-8' standalone='yes' ?>
<map>
    <boolean name="is_admin" value="true" />
    <string name="warracker_url">https://w.lan</string>
</map>"#,
        )
        .unwrap();
        fs::write(
            app.path().join("shared_prefs/warranty_told.xml"),
            r#"<?xml version='1.0' encoding='utf-8' standalone='yes' ?>
<map>
    <set name="keys">
        <string>3f1c2a9b-0000-4000-8000-000000000001:2026-12-24:30</string>
    </set>
</map>"#,
        )
        .unwrap();
        let before = fs::read(files.join("warranties.json")).unwrap();
        let kept = tempfile::tempdir().unwrap();
        let mut k = Kept::open(kept.path()).unwrap();
        let f = Fake::new(1_765_800_000_000, Some(app.path().to_path_buf()));
        let r = run(&mut k, &f).unwrap();
        assert_eq!(
            (r.warranties, r.files, r.missing, r.damaged),
            (3, 2, 1, false)
        );
        let c = ctx(&f);
        let list = k.warranties(&c);
        let wm = list.iter().find(|x| x.name == "Washing machine").unwrap();
        assert!(k.has_file(&wm.files[0]));
        assert!(k.has_file(&wm.claims[0].files[0]));
        assert_eq!(
            wm.place.remote,
            "dev_IeapgNCy.3f1c2a9b-0000-4000-8000-000000000001"
        );
        // the file only on the server keeps its hash, to be fetched
        let mower = list.iter().find(|x| x.name == "Lawn mower").unwrap();
        assert_eq!(
            mower.files[0].hash,
            "Zm9vYmFyZm9vYmFyZm9vYmFyZm9vYmFyZm9vYmFyZm8"
        );
        assert!(!k.has_file(&mower.files[0]));
        assert_eq!(k.state.prefs.sort(), "name");
        assert_eq!(k.state.prefs.remind_hour(&k.state.server.household()), 8);
        assert!(k.state.server.is_admin);
        assert_eq!(k.state.server.warracker_url, "https://w.lan");
        assert_eq!(k.state.deletes, ["dev_IeapgNCy.gone"]);
        assert!(k
            .state
            .told
            .contains("3f1c2a9b-0000-4000-8000-000000000001:2026-12-24:30"));
        // the old files are never changed
        assert_eq!(fs::read(files.join("warranties.json")).unwrap(), before);
        assert!(files.join("attachments/3f1c2a9b.pdf").exists());
        // once only
        assert_eq!(run(&mut k, &f).unwrap(), Report::default());
    }

    #[test]
    fn a_damaged_file_is_left_alone() {
        let app = tempfile::tempdir().unwrap();
        fs::create_dir_all(app.path().join("files")).unwrap();
        fs::write(app.path().join("files/warranties.json"), "[{\"name\": ").unwrap();
        let kept = tempfile::tempdir().unwrap();
        let mut k = Kept::open(kept.path()).unwrap();
        let f = Fake::new(1_765_800_000_000, Some(app.path().to_path_buf()));
        let r = run(&mut k, &f).unwrap();
        assert!(r.damaged);
        assert!(k.warranties(&ctx(&f)).is_empty());
        assert_eq!(
            fs::read_to_string(app.path().join("files/warranties.json")).unwrap(),
            "[{\"name\": "
        );
    }
}
