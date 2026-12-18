//! On Android: the app's start, the shell's hooks (the daily reminder check, notification buttons, the widget, the
//! family door, background jobs) and the phone's side of [`warranty_logic::phone::Phone`] and [`crate::AppPhone`],
//! all through Plenty Core's shell.

use std::path::PathBuf;
use std::rc::Rc;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, OnceLock};

use plenty_shell::phone::Phone as ShellPhone;
use plenty_sync::calendar_bridge::Zone as _;
use plenty_sync::{AppInfo, Client, SystemClock};
use warranty::remind::Notice;
use warranty_logic::phone::{jobs, Phone};

use crate::kept;
use crate::{Picked, WarrantyWindow};

/// The most read from one file handed in or picked (the 50 MB limit).
const MAX_FILE: u64 = warranty_logic::MAX_FILE;
/// The most pages of a PDF drawn in the viewer.
const MAX_PAGES: usize = 40;

/// Plenty Connect's client, made once.
static CLIENT: OnceLock<Option<Arc<Client>>> = OnceLock::new();

fn now() -> i64 {
    crate::now_ms()
}

/// The client: its details in a plenty-store in the app's own folder (`connect`), signing with the Keystore key
/// 0.20.4 made (`plenty-connect-warranty`), the same install and phone group as 0.20.4, so a joined phone stays
/// joined (Plenty Core's takeover reads 0.20.4's join details once).
fn client(p: &ShellPhone) -> Option<Arc<Client>> {
    CLIENT
        .get_or_init(|| {
            let files = p.files()?;
            let store = Arc::new(plenty_store::Store::open(&files.join("connect")).ok()?);
            if let Some(dir) = files.parent() {
                let left = plenty_store::takeover::read_left(dir, &["plenty_connect"]);
                if let Some(old) = left.prefs.get("plenty_connect") {
                    let old: std::collections::BTreeMap<String, serde_json::Value> =
                        old.iter().map(|(k, v)| (k.clone(), v.plain())).collect();
                    let n = plenty_sync::client::take_over(store.as_ref(), &old).unwrap_or(0);
                    p.log(&format!("connect: took over {n} details"));
                }
            }
            let key = plenty_shell::android::KeystoreKey::for_phone(
                p,
                &plenty_shell::key_alias(warranty_logic::APP),
            )
            .ok()?;
            let info = AppInfo {
                app: warranty_logic::APP.into(),
                version: warranty_logic::VERSION.into(),
                group: plenty_shell::phone::group(p),
                install: plenty_shell::phone::install(p),
            };
            Some(Arc::new(Client::new(
                info,
                Arc::new(plenty_sync::http::UreqHttp::new()),
                Arc::new(key),
                store,
                Arc::new(SystemClock),
            )))
        })
        .clone()
}

/// The shell's phone, as Warranty's screens and hooks ask of it.
struct Android<'a>(&'a ShellPhone);
use Android as Hook;

fn channels(p: &ShellPhone) {
    use warranty_logic::w;
    let _ = plenty_shell::notify::channel(
        p,
        warranty::remind::CHANNEL_ENDING,
        &w("wr_channel_ending"),
        true,
    );
    let _ = plenty_shell::notify::channel(
        p,
        warranty::remind::CHANNEL_CLAIMS,
        &w("wr_channel_claims"),
        false,
    );
}

impl Phone for Android<'_> {
    fn now(&self) -> i64 {
        now()
    }
    fn zone(&self) -> String {
        plenty_shell::zone::PhoneZone::new(self.0).id()
    }
    fn seed(&self) -> u64 {
        let mut b = [0u8; 8];
        let _ = getrandom_fill(&mut b);
        u64::from_le_bytes(b) ^ (now() as u64)
    }
    fn app_dir(&self) -> Option<PathBuf> {
        self.0.files().and_then(|f| f.parent().map(PathBuf::from))
    }
    fn show(&self, n: &Notice) {
        channels(self.0);
        let actions: Vec<(String, String)> = n
            .buttons
            .iter()
            .filter(|b| !b.opens && !b.action.starts_with("calendar:"))
            .map(|b| (b.action.clone(), b.label.clone()))
            .collect();
        let opens: Vec<(&str, &str)> = n
            .buttons
            .iter()
            .filter(|b| b.opens || b.action.starts_with("calendar:"))
            .map(|b| (b.label.as_str(), b.action.as_str()))
            .collect();
        let note = plenty_shell::notify::Note {
            id: n.id,
            channel: n.channel.to_string(),
            title: n.title.clone(),
            text: n.text.clone(),
            actions,
        };
        let _ = plenty_shell::notify::show_at(self.0, &note, Some(&n.opens), &opens);
    }
    fn notifications_allowed(&self) -> bool {
        plenty_shell::notify::allowed(self.0)
    }
    fn widgets_changed(&self) {
        // drawn by a background job, never here: drawing asks the widget hook, which reads what's kept
        let _ = plenty_shell::background::schedule(
            self.0,
            jobs::WIDGETS,
            plenty_shell::background::When::Once(0),
            false,
        );
    }
    fn run_job(&self, job: &str, network: bool) {
        let _ = plenty_shell::background::schedule(
            self.0,
            job,
            plenty_shell::background::When::Once(0),
            network,
        );
    }
    fn run_later(&self, job: &str, secs: i64) {
        let _ = plenty_shell::background::schedule(
            self.0,
            job,
            plenty_shell::background::When::Once(secs.max(0)),
            false,
        );
    }
    fn every(&self, job: &str, minutes: i64) {
        if minutes > 0 {
            let _ = plenty_shell::background::schedule(
                self.0,
                &format!("{job}_every"),
                plenty_shell::background::When::Every(minutes.max(15)),
                job == jobs::SYNC,
            );
        }
    }
    fn set_shortcuts(&self, list: &[plenty_shell::shortcut::Shortcut]) {
        let _ = plenty_shell::shortcut::set(self.0, list);
    }
    fn country(&self) -> String {
        plenty_shell::phone::country(self.0).unwrap_or_else(|| "AU".into())
    }
    fn phone_24(&self) -> Option<bool> {
        Some(plenty_shell::phone::uses_24_hour(self.0))
    }
    fn log(&self, line: &str) {
        self.0.log(line);
    }
}

/// Random bytes from the system (for new ids).
fn getrandom_fill(b: &mut [u8]) -> std::io::Result<()> {
    use std::io::Read;
    std::fs::File::open("/dev/urandom")?.read_exact(b)
}

fn backup_into(
    p: &ShellPhone,
    tree: &str,
    bytes: &[u8],
    name: &str,
    local: &str,
    keep: usize,
) -> Result<(), String> {
    use plenty_sync::phone::folder::Folder;
    let folder = plenty_shell::files::TreeFolder::new(p, tree);
    let password = plenty_shell::secret::backup_password(p);
    plenty_backup::schedule::run(
        bytes,
        "warranty",
        name,
        local,
        password.as_deref(),
        keep,
        |n| folder.write(None, n),
        || {
            folder
                .list(None)
                .map(|l| l.into_iter().map(|f| f.name).collect())
        },
        |n| folder.remove(None, n),
    )
    .map(|_| ())
    .map_err(|e| e.to_string())
}

/// A picked or handed-in file, read with the limit.
fn read_picked(p: &ShellPhone, address: &str) -> Option<Picked> {
    let bytes = plenty_shell::files::read(p, address).ok()?;
    if bytes.len() as u64 > MAX_FILE {
        return None;
    }
    let name = plenty_shell::files::display_name(p, address)
        .unwrap_or_else(|| plenty_shell::inbound::name_from_address(address));
    Some(Picked {
        bytes,
        mime: warranty::record::mime_of(&name).to_string(),
        name,
        address: address.to_string(),
    })
}

fn write_shared(p: &ShellPhone, name: &str, bytes: &[u8]) -> Result<PathBuf, String> {
    let path = plenty_shell::files::shared_file(p, name)
        .ok_or_else(|| warranty_logic::w("plenty_move_failed"))?;
    std::fs::write(&path, bytes).map_err(|_| warranty_logic::w("plenty_move_failed"))?;
    Ok(path)
}

impl crate::AppPhone for Android<'static> {
    fn open_link(&self, url: &str) {
        let _ = plenty_shell::files::open_link(self.0, url);
    }
    fn genuine(&self) -> Option<bool> {
        plenty_shell::privacy_round::genuine(self.0)
    }
    fn join_host(
        &self,
        syncs: Vec<String>,
        join: Box<dyn Fn(plenty_sync::link::JoinLink, bool) -> Result<(), String>>,
    ) -> Option<Rc<dyn plenty_ui::join_start::Host>> {
        let p: &'static ShellPhone = self.0;
        Some(Rc::new(
            plenty_shell::join::ShellJoin::new(
                p,
                &warranty_logic::w("app_name"),
                move || client(p).is_some_and(|c| c.is_joined() && !c.needs_rejoin()),
                join,
            )
            .with_syncs(syncs),
        ))
    }
    fn feedback_details(&self) -> String {
        let a = plenty_shell::crash::about(self.0);
        plenty_ui::feedback::details(
            &a.name,
            Some(&a.version),
            None,
            &a.android,
            a.api,
            &a.maker,
            &a.model,
        )
    }
    fn open_system(&self, page: &str) {
        let _ = plenty_shell::files::open_system(self.0, page);
    }
    fn secure_screen(&self, on: bool) {
        let _ = plenty_shell::files::secure_screen(self.0, on);
    }
    fn watch_screenshots(&self) {
        let _ = plenty_shell::files::watch_screenshots(self.0);
    }
    fn screenshot_tried(&self) -> bool {
        plenty_shell::files::screenshot_tried(self.0)
    }
    fn can_notice_screenshots(&self) -> bool {
        plenty_shell::files::can_notice_screenshots(self.0)
    }
    fn first_day(&self, country: Option<&str>) -> Option<i32> {
        plenty_shell::phone::first_day(self.0, country)
    }
    fn android(&self) -> String {
        format!("API {}", plenty_shell::phone::sdk(self.0))
    }
    fn copy(&self, text: &str) {
        let _ = plenty_shell::files::copy_text(self.0, "Plenty Warranty", text);
    }
    fn pasted(&self) -> Option<String> {
        plenty_shell::files::paste_text(self.0)
    }
    fn share_text(&self, title: &str, words: &str) {
        let _ = plenty_shell::files::share_text(self.0, title, words);
    }
    fn share_files(&self, files: &[(String, String, Vec<u8>)]) -> Result<(), String> {
        let mut paths = Vec::new();
        // Share privately and plain names: Plenty Core's share_files does them (0.33.0's privacy round)
        for (name, mime, bytes) in files {
            paths.push((write_shared(self.0, name, bytes)?, mime.clone()));
        }
        if paths.is_empty() {
            return Err(warranty_logic::w("wr_file_not_here_yet"));
        }
        plenty_shell::files::share_files(self.0, &paths, "Plenty Warranty")
    }
    fn open_elsewhere(&self, name: &str, mime: &str, bytes: &[u8]) -> Result<(), String> {
        let path = write_shared(self.0, name, bytes)?;
        plenty_shell::files::open_file(self.0, &path, mime)
            .map_err(|_| warranty_logic::w("wr_no_app"))
    }
    fn save_file(
        &self,
        name: &str,
        mime: &str,
        bytes: Vec<u8>,
        then: Box<dyn FnOnce(bool) + Send>,
    ) {
        let p = self.0;
        let pick = plenty_shell::files::Pick::Create(mime.into(), name.into());
        let _ = plenty_shell::files::pick(p, &pick, move |got| {
            then(
                got.is_some_and(|address| plenty_shell::files::write(p, &address, &bytes).is_ok()),
            );
        });
    }
    fn pick_file(&self, mime: &str, then: Box<dyn FnOnce(Option<Picked>) + Send>) {
        let p = self.0;
        // a photo only through Android's photo picker, never the file picker, whose Recents shows people's own file
        // names (Plenty Core 0.32.0)
        let pick = if mime.starts_with("image/") {
            plenty_shell::files::Pick::Image
        } else {
            plenty_shell::files::Pick::Open(mime.into())
        };
        let _ = plenty_shell::files::pick(p, &pick, move |got| {
            then(got.and_then(|address| read_picked(p, &address)));
        });
    }
    fn pick_files(&self, mime: &str, then: Box<dyn FnOnce(Vec<Picked>) + Send>) {
        let p = self.0;
        let _ = plenty_shell::files::pick(
            p,
            &plenty_shell::files::Pick::OpenMany(mime.into()),
            move |got| {
                let list = plenty_shell::files::many(got.as_deref());
                then(list.iter().filter_map(|a| read_picked(p, a)).collect());
            },
        );
    }
    fn take_photo(&self, then: Box<dyn FnOnce(Option<Vec<u8>>) + Send>) {
        let _ = plenty_shell::files::pick(self.0, &plenty_shell::files::Pick::Photo, move |got| {
            let bytes = got.as_deref().and_then(|path| {
                let b = std::fs::read(path).ok();
                let _ = std::fs::remove_file(path);
                b
            });
            then(bytes.filter(|b| !b.is_empty() && b.len() as u64 <= MAX_FILE));
        });
    }
    fn pick_folder(&self, then: crate::GotText) {
        let _ = plenty_shell::files::pick(self.0, &plenty_shell::files::Pick::Folder, then);
    }
    fn scan_code(&self, prompt: &str, then: crate::GotText) {
        let _ = plenty_shell::files::pick(
            self.0,
            &plenty_shell::files::Pick::Code(prompt.into()),
            then,
        );
    }
    fn pdf_first_page(
        &self,
        path: PathBuf,
        width: u32,
        then: Box<dyn FnOnce(Option<crate::PagePicture>) + Send>,
    ) {
        let p = self.0;
        std::thread::spawn(move || {
            // a path in the app's own files: the shell opens it as it is (no copy)
            let address = path.display().to_string();
            let got = plenty_shell::pdf::sizes(p, &address)
                .ok()
                .filter(|s| !s.is_empty())
                .and_then(|_| plenty_shell::pdf::page(p, &address, 0, width).ok())
                .map(|pic| (pic.width, pic.height, pic.pixels));
            then(got);
        });
    }
    fn pdf_pages(
        &self,
        bytes: Vec<u8>,
        width: u32,
        then: Box<dyn FnOnce(Result<Vec<crate::PagePicture>, String>) + Send>,
    ) {
        let p = self.0;
        std::thread::spawn(move || {
            let path = match write_shared(p, "viewing.pdf", &bytes) {
                Ok(path) => path,
                Err(e) => {
                    then(Err(e));
                    return;
                }
            };
            let address = format!("file://{}", path.display());
            let sizes = match plenty_shell::pdf::sizes(p, &address) {
                Ok(s) => s,
                Err(e) => {
                    then(Err(e.words().to_string()));
                    return;
                }
            };
            let mut out = Vec::new();
            for i in 0..sizes.len().min(MAX_PAGES) {
                match plenty_shell::pdf::page(p, &address, i, width) {
                    Ok(pic) => out.push((pic.width, pic.height, pic.pixels)),
                    Err(e) => {
                        then(Err(e.words().to_string()));
                        return;
                    }
                }
            }
            then(Ok(out));
        });
    }
    fn ask_fingerprint(&self, then: Box<dyn FnOnce(i32) + Send>) {
        let title = plenty_ui::words::word("plenty_core_lock_fingerprint").to_string();
        let cancel = plenty_ui::words::word("cancel").to_string();
        let _ = plenty_shell::biometric::ask(self.0, &title, &cancel, move |a| {
            then(match a {
                plenty_shell::biometric::Answer::Yes => 1,
                plenty_shell::biometric::Answer::No => 0,
                plenty_shell::biometric::Answer::NotHere => -1,
            });
        });
    }
    fn ask(&self, permission: &str) {
        let p = match permission {
            "notifications" => plenty_shell::permission::NOTIFICATIONS,
            "camera" => plenty_shell::permission::CAMERA,
            _ => return,
        };
        let _ = plenty_shell::permission::ask(self.0, &[p]);
    }
    fn camera_allowed(&self) -> bool {
        plenty_shell::permission::has(self.0, plenty_shell::permission::CAMERA)
    }
    fn add_widget(&self) -> bool {
        plenty_shell::widget::can_pin(self.0)
            && plenty_shell::widget::request_pin(self.0, warranty_logic::widgets::CLASS)
    }
    fn calendar_chooser(&self, e: &plenty_shell::calendar::NewEvent, title: &str) -> bool {
        plenty_shell::calendar::add_with_chooser(self.0, e, title).is_ok()
    }
    fn calendar_on_server(&self, e: &plenty_sync::calendar_bridge::Event) -> bool {
        let Some(c) = client(self.0).filter(|c| c.is_joined()) else {
            return false;
        };
        let zone = plenty_shell::zone::PhoneZone::new(self.0);
        plenty_sync::calendar_bridge::add(&c, e, &zone, None)
    }
    fn handed(&self) -> Vec<Picked> {
        let all = plenty_shell::inbound::handed(self.0);
        self.0.log(&format!("handed: {} in", all.len()));
        all.into_iter()
            .filter_map(|h| {
                let bytes = plenty_shell::inbound::read_handed(self.0, &h, MAX_FILE).ok()?;
                Some(Picked {
                    bytes,
                    name: h.name,
                    mime: h.mime,
                    address: h.address,
                })
            })
            .collect()
    }
    fn handed_text(&self) -> Option<String> {
        plenty_shell::widget::opened_text(self.0)
    }
    fn new_opening(&self) -> Option<Option<String>> {
        plenty_shell::widget::took_new_intent(self.0).then(|| opened_place(self.0))
    }
    fn has_backup_password(&self) -> bool {
        plenty_shell::secret::has_backup_password(self.0)
    }
    fn set_backup_password(&self, password: Option<&str>) -> Result<(), String> {
        plenty_shell::secret::set_backup_password(self.0, password)
    }
    fn backup_into(
        &self,
        tree: &str,
        bytes: &[u8],
        name: &str,
        local: &str,
        keep: usize,
    ) -> Result<(), String> {
        backup_into(self.0, tree, bytes, name, local, keep)
    }
    fn nearby(&self) -> Option<(String, String)> {
        let host = plenty_shell::net::local_address(self.0)?.to_string();
        Some((host, plenty_shell::phone::package(self.0)?))
    }
    fn device_name(&self) -> String {
        plenty_shell::phone::device_name(self.0)
    }
    fn client(&self) -> Option<Arc<Client>> {
        client(self.0)
    }
    fn joined_here(&self) -> Option<(String, plenty_sync::family::Status)> {
        plenty_shell::family::joined_here(self.0)
    }
    fn code_from(&self, package: &str) -> Result<plenty_sync::link::JoinLink, String> {
        let answer = plenty_shell::family::ask(self.0, package, "code", None, None);
        plenty_sync::family::code_from(answer.as_ref())
    }
    fn sync_keep(&self) -> Option<Arc<plenty_sync::phone::keep::Keep>> {
        sync_keep(self.0)
    }
    fn other_sync(
        &self,
        listen_ms: i64,
        manual: bool,
        then: Box<dyn FnOnce(plenty_sync::phone::runner::Ran) + Send>,
    ) {
        let p = self.0;
        std::thread::spawn(move || then(other_sync_here(p, listen_ms, manual)));
    }
    fn pair(
        &self,
        scanned: Option<String>,
        show: Box<dyn Fn(String) + Send + Sync>,
        check: Box<dyn Fn(String, String) -> bool + Send + Sync>,
        stop: Arc<AtomicBool>,
        then: Box<dyn FnOnce(Result<String, plenty_sync::phone::runner::PairProblem>) + Send>,
    ) {
        use plenty_sync::phone::runner::{pair_scan, pair_show, PairProblem};
        let p = self.0;
        std::thread::spawn(move || {
            let (Some(keep), Ok(wifi)) = (sync_keep(p), plenty_shell::nearby::Wifi::new(p)) else {
                then(Err(PairProblem::NoWifi));
                return;
            };
            let name = plenty_shell::phone::device_name(p);
            let ask = |n: &str, c: &str| check(n.to_string(), c.to_string());
            let r = match scanned {
                Some(text) => {
                    pair_scan(&keep, warranty_logic::APP, &name, &wifi, &text, &ask, &now)
                }
                None => pair_show(
                    &keep,
                    warranty_logic::APP,
                    &name,
                    &wifi,
                    &|l| show(l.to_string()),
                    &ask,
                    &stop,
                    &now,
                ),
            };
            then(r);
        });
    }
    fn pair_offers(
        &self,
        mine: Vec<String>,
        then: Box<dyn FnOnce(Vec<plenty_sync::family::PairOffer>) + Send>,
    ) {
        let p = self.0;
        std::thread::spawn(move || then(plenty_shell::family::pair_offers(p, &mine)));
    }
    fn pair_used_by(&self, id: String, then: Box<dyn FnOnce(Vec<String>) + Send>) {
        let p = self.0;
        std::thread::spawn(move || then(plenty_shell::family::pair_used_by(p, &id)));
    }
    fn unpair_everywhere(&self, id: String) {
        let p = self.0;
        std::thread::spawn(move || plenty_shell::family::unpair_everywhere(p, &id));
    }
    fn stop_folder(&self) {
        if let Some(keep) = sync_keep(self.0) {
            let tree = keep.status().folder;
            let folder = tree
                .as_deref()
                .map(|t| plenty_shell::files::TreeFolder::new(self.0, t));
            plenty_sync::phone::runner::stop_folder(
                &keep,
                warranty_logic::APP,
                folder
                    .as_ref()
                    .map(|f| f as &dyn plenty_sync::phone::folder::Folder),
            );
        }
    }
    fn app_label(&self, package: &str) -> Option<String> {
        plenty_shell::family::app_label(self.0, package)
    }
}

/// Other ways to sync's place (0.20.4's `<no-backup>/plenty_sync`), made once, 0.20.4's status taken over.
fn sync_keep(p: &ShellPhone) -> Option<Arc<plenty_sync::phone::keep::Keep>> {
    static KEEP: OnceLock<Arc<plenty_sync::phone::keep::Keep>> = OnceLock::new();
    if let Some(k) = KEEP.get() {
        return Some(k.clone());
    }
    let dir = p.no_backup()?.join("plenty_sync");
    let sealer = plenty_shell::secret::KeystoreSealer::sync(p).ok()?;
    let keep = plenty_sync::phone::keep::Keep::new(dir, Box::new(sealer));
    if !keep.has_status() {
        let xml = p
            .files()
            .and_then(|f| {
                f.parent()
                    .map(|d| d.join("shared_prefs/plenty_connect_othersync.xml"))
            })
            .and_then(|f| std::fs::read_to_string(f).ok());
        let prefs: serde_json::Map<String, serde_json::Value> = xml
            .and_then(|x| plenty_store::takeover::read_prefs(&x).ok())
            .map(|m| m.iter().map(|(k, v)| (k.clone(), v.plain())).collect())
            .unwrap_or_default();
        keep.take_over(&prefs);
    }
    Some(KEEP.get_or_init(|| Arc::new(keep)).clone())
}

/// One sync with your other devices and the folder, here and now.
fn other_sync_here(
    p: &ShellPhone,
    listen_ms: i64,
    manual: bool,
) -> plenty_sync::phone::runner::Ran {
    let (Some(keep), Ok(wifi)) = (sync_keep(p), plenty_shell::nearby::Wifi::new(p)) else {
        return plenty_sync::phone::runner::Ran::default();
    };
    let phone = Hook(p);
    let k = kept::kept(p.files().as_deref(), &phone);
    let open = |tree: &str| -> Option<Box<dyn plenty_sync::phone::folder::Folder + '_>> {
        Some(Box::new(plenty_shell::files::TreeFolder::new(p, tree)))
    };
    let password = || plenty_shell::secret::backup_password(p);
    let name = plenty_shell::phone::device_name(p);
    let joined = client(p).is_some_and(|c| c.is_joined());
    let ran = warranty_logic::devices::run(
        &phone, &k, &keep, &wifi, &open, &password, &name, joined, listen_ms, manual,
    );
    if ran.changed > 0 {
        kept::refresh_ui();
    }
    ran
}

/// Warranty's background jobs: a sync (Plenty Connect, then your other devices and the folder), the daily reminder
/// check, a backup when one is due, and drawing the widget.
fn background_hook(job: &str, p: &ShellPhone) -> bool {
    let phone = Hook(p);
    let k = kept::kept(p.files().as_deref(), &phone);
    // offline mode, the proxy and What this app sent hold for a job run without the app open too
    let _ = crate::apply_privacy(&kept::lock(&k).state.shared, p.files().as_deref());
    if job == jobs::WIDGETS {
        let _ = plenty_shell::widget::refresh_all(p);
        return true;
    }
    if job.starts_with(jobs::REMIND) {
        let mut t = kept::lock(&k);
        let _ = warranty_logic::remind::check(&mut t, &phone);
        drop(t);
        let _ = plenty_shell::widget::refresh_all(p);
    } else if job.starts_with(jobs::SYNC) {
        let c = client(p);
        let joined = c.as_ref().is_some_and(|c| c.is_joined());
        if let Some(c) = c.filter(|c| c.is_joined()) {
            kept::sync(&phone, &c, &k);
        }
        if sync_keep(p).is_some_and(|keep| keep.is_set_up(now())) {
            other_sync_here(p, plenty_sync::phone::runner::QUICK_MS, false);
        }
        let due = warranty_logic::data::due(&kept::lock(&k), joined, now());
        if due {
            let _ = crate::back_up(
                &phone,
                client(p),
                &|t, b, n, l, keep| backup_into(p, t, b, n, l, keep),
                &k,
            );
        }
        kept::refresh_ui();
    } else if job.starts_with(jobs::BACKUP) {
        let joined = client(p).is_some_and(|c| c.is_joined());
        let due = warranty_logic::data::due(&kept::lock(&k), joined, now());
        if due {
            let _ = crate::back_up(
                &phone,
                client(p),
                &|t, b, n, l, keep| backup_into(p, t, b, n, l, keep),
                &k,
            );
        }
    } else if job == warranty_logic::devices::JOB {
        other_sync_here(p, plenty_sync::phone::runner::BACKGROUND_MS, false);
        if let Some(keep) = sync_keep(p) {
            let minutes = kept::lock(&k).state.own.sync_minutes;
            warranty_logic::devices::schedule(&phone, &keep, minutes);
        }
        kept::refresh_ui();
    }
    true
}

/// A button on a notification that works without opening the app (Archive): done, "Archived" shown briefly.
fn notification_hook(action: &str, note: i32, p: &ShellPhone) {
    let phone = Hook(p);
    let k = kept::kept(p.files().as_deref(), &phone);
    let said = {
        let mut t = kept::lock(&k);
        warranty_logic::remind::button(&mut t, &phone, action)
            .ok()
            .flatten()
    };
    if let Some(words) = said {
        let _ = plenty_shell::notify::show(
            p,
            &plenty_shell::notify::Note {
                id: note,
                channel: warranty::remind::CHANNEL_ENDING.into(),
                title: words,
                text: String::new(),
                actions: Vec::new(),
            },
        );
        let _ = plenty_shell::widget::refresh_all(p);
        kept::refresh_ui();
    }
}

/// The Ending soon widget.
fn widget_hook(
    _widget: i32,
    _tap: Option<&str>,
    p: &ShellPhone,
) -> Option<plenty_shell::widget::WidgetView> {
    let phone = Hook(p);
    let k = kept::kept(p.files().as_deref(), &phone);
    let t = kept::lock(&k);
    let style = t.state.shared.choices.widget_style;
    Some(warranty_logic::widgets::widget(&t, &phone, style))
}

/// Warranty's family door: other Plenty apps here ask whether it's joined, ask it to sync, for a join code, to join
/// or leave.
struct WarrantyDoor<'a>(&'a ShellPhone);

impl plenty_sync::family::Door for WarrantyDoor<'_> {
    fn status(&self) -> plenty_sync::family::Status {
        let c = client(self.0);
        let k = kept::kept(self.0.files().as_deref(), &Hook(self.0));
        let t = kept::lock(&k);
        plenty_sync::family::Status {
            joined: c.as_ref().is_some_and(|c| c.is_joined()),
            server: c.as_ref().and_then(|c| c.server_id()),
            house: c.as_ref().and_then(|c| c.server_name()),
            person: c.as_ref().and_then(|c| c.person_name()),
            device: c.as_ref().and_then(|c| c.device_name()),
            last_sync: t.state.own.last_sync,
            problem: t.state.own.last_problem.clone(),
            can: Vec::new(),
            group: plenty_shell::phone::group(self.0),
        }
    }
    fn can_sync_now(&self) -> bool {
        true
    }
    fn sync(&self, resync: bool) {
        if resync {
            let k = kept::kept(self.0.files().as_deref(), &Hook(self.0));
            let mut t = kept::lock(&k);
            t.state.own.since = 0;
            let _ = t.save_state();
        }
        Hook(self.0).run_job(jobs::SYNC, true);
    }
    fn code(&self, app: &str) -> Result<Option<String>, String> {
        let c = client(self.0).ok_or_else(|| "not joined".to_string())?;
        let codes = c.join_codes(&[app]).map_err(|e| e.message)?;
        Ok(codes.into_iter().find(|(a, _)| a == app).map(|(_, l)| l))
    }
    fn join(
        &self,
        link: &plenty_sync::link::JoinLink,
        device: &str,
        interval: Option<i32>,
    ) -> Result<(), String> {
        let c = client(self.0).ok_or_else(|| "no client".to_string())?;
        let name = if device.is_empty() {
            plenty_shell::phone::device_name(self.0)
        } else {
            device.to_string()
        };
        c.join(link, &name, None).map_err(|e| e.message)?;
        if let Some(m) = interval {
            self.interval(m);
        }
        Hook(self.0).run_job(jobs::SYNC, true);
        Ok(())
    }
    fn leave(&self) {
        if let Some(c) = client(self.0) {
            let _ = c.leave(false);
        }
        let phone = Hook(self.0);
        let k = kept::kept(self.0.files().as_deref(), &phone);
        let mut t = kept::lock(&k);
        warranty_logic::connect::left(&mut t, &phone);
        kept::refresh_ui();
    }
    fn pairings(&self) -> Vec<plenty_sync::family::Pairing> {
        sync_keep(self.0)
            .map(|k| plenty_sync::phone::runner::pairings(&k, now()))
            .unwrap_or_default()
    }
    fn unpair(&self, id: &str) -> bool {
        sync_keep(self.0)
            .and_then(|k| k.remove_pair(id, true, now()))
            .is_some()
    }
    fn interval(&self, minutes: i32) {
        let k = kept::kept(self.0.files().as_deref(), &Hook(self.0));
        let mut t = kept::lock(&k);
        t.state.own.sync_minutes = i64::from(minutes);
        let _ = t.save_state();
        Hook(self.0).every(jobs::SYNC, i64::from(minutes));
    }
}

/// Where the screen's intent asks the app to open (`crate::open_at`'s places, a join link, Settings), or None.
fn opened_place(phone: &ShellPhone) -> Option<String> {
    plenty_shell::widget::opened_at(phone, &[])
        .or_else(|| {
            plenty_shell::widget::opened_link(phone, "plentyconnect")
                .map(|l| format!("{}{l}", crate::JOIN_PLACE))
        })
        .or_else(|| {
            (plenty_shell::widget::opened_action(phone).as_deref()
                == Some(plenty_shell::widget::SETTINGS_ACTION))
            .then(|| crate::SETTINGS_PLACE.to_string())
        })
}

fn door_hook(p: &ShellPhone) -> Option<Box<dyn plenty_sync::family::Door + '_>> {
    Some(Box::new(WarrantyDoor(p)))
}

// The name android-activity's NativeActivity looks for (reviewed: it only starts the app).
#[allow(unsafe_code)]
#[no_mangle]
fn android_main(app: slint::android::AndroidApp) {
    let app2 = app.clone();
    let listened = slint::android::init_with_event_listener(app, |e| {
        use slint::android::android_activity::{MainEvent, PollEvent};
        match e {
            PollEvent::Main(MainEvent::Stop) => crate::lifecycle(false),
            PollEvent::Main(MainEvent::Start) | PollEvent::Main(MainEvent::Resume { .. }) => {
                crate::lifecycle(true)
            }
            _ => {}
        }
    });
    if listened.is_err() {
        return;
    }
    let Ok(phone) = ShellPhone::kept(&app2) else {
        return;
    };
    channels(phone);
    let files = phone.files();
    let opened = opened_place(phone);
    if let Ok(w) = WarrantyWindow::new() {
        crate::run(&w, files, Rc::new(Android(phone)), opened);
        let _ = slint::ComponentHandle::run(&w);
    }
}

plenty_shell::app_hooks! {
    background: background_hook,
    door: door_hook,
    notification: notification_hook,
    widget: widget_hook,
}
