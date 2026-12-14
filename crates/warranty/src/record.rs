//! The records: a warranty (the thing, where and when it was bought, how long it's covered, its files and claims),
//! a claim, a file kept with either, and the new receipt on its own (handover §9.2). Each is read the way 0.20.4's
//! `Model.kt` read it (every field checked and kept to size) and written in 0.20.4's shape and key order, so older
//! phones, backups and the server read them unchanged. Fields this version doesn't know are kept and sent on.

use std::cell::Cell;

use jiff::civil::Date;
use serde_json::{json, Map, Value};
use sha2::{Digest, Sha256};

use crate::dates;
use crate::json::{self as j, Obj};
use crate::money;

/// A receipt (the file's kind).
pub const RECEIPT: &str = "receipt";
/// A photo of the thing.
pub const PHOTO: &str = "photo";
/// Its manual.
pub const MANUAL: &str = "manual";
/// Anything else (a "Document").
pub const OTHER: &str = "other";
/// The four kinds of file, in 0.20.4's order.
pub const KINDS: [&str; 4] = [RECEIPT, PHOTO, MANUAL, OTHER];

/// Claim statuses: Warracker's six words, so claims move across unchanged.
pub const SUBMITTED: &str = "Submitted";
/// In progress.
pub const IN_PROGRESS: &str = "In Progress";
/// Approved.
pub const APPROVED: &str = "Approved";
/// Denied.
pub const DENIED: &str = "Denied";
/// Resolved.
pub const RESOLVED: &str = "Resolved";
/// Cancelled.
pub const CANCELLED: &str = "Cancelled";
/// Every status, in order.
pub const STATUSES: [&str; 6] = [
    SUBMITTED,
    IN_PROGRESS,
    APPROVED,
    DENIED,
    RESOLVED,
    CANCELLED,
];

/// What reading needs from outside: today, now, and where new ids come from (0.20.4 gave a missing id a new one).
pub struct Ctx {
    /// Today, on the phone.
    pub today: Date,
    /// Now, in milliseconds.
    pub now_ms: i64,
    seed: u64,
    counter: Cell<u64>,
}

impl Ctx {
    /// A reading context; `seed` should be random on the phone (tests pass a fixed one).
    pub fn new(today: Date, now_ms: i64, seed: u64) -> Ctx {
        Ctx {
            today,
            now_ms,
            seed,
            counter: Cell::new(0),
        }
    }

    /// A new id in the form 0.20.4 used (a version 4 UUID: `xxxxxxxx-xxxx-4xxx-yxxx-xxxxxxxxxxxx`).
    pub fn new_id(&self) -> String {
        let n = self.counter.get();
        self.counter.set(n.wrapping_add(1));
        let mut h = Sha256::new();
        h.update(self.seed.to_le_bytes());
        h.update(self.now_ms.to_le_bytes());
        h.update(n.to_le_bytes());
        let b = h.finalize();
        let mut x = [0u8; 16];
        for (d, s) in x.iter_mut().zip(b.iter()) {
            *d = *s;
        }
        x[6] = (x[6] & 0x0f) | 0x40;
        x[8] = (x[8] & 0x3f) | 0x80;
        let hex: String = x.iter().map(|v| format!("{v:02x}")).collect();
        format!(
            "{}-{}-{}-{}-{}",
            hex.get(..8).unwrap_or(""),
            hex.get(8..12).unwrap_or(""),
            hex.get(12..16).unwrap_or(""),
            hex.get(16..20).unwrap_or(""),
            hex.get(20..).unwrap_or("")
        )
    }
}

/// Whether a text is a file hash as Plenty Connect names files (SHA-256, base64url, 43 characters).
pub fn is_hash(s: &str) -> bool {
    s.len() == 43
        && s.chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
}

/// A name safe to keep as a file: no folders, nothing odd (0.20.4's `Files.safeName`).
pub fn safe_name(s: &str) -> String {
    let last = s.rsplit('/').next().unwrap_or("");
    let last = last.rsplit('\\').next().unwrap_or("");
    let mut out = String::new();
    for c in last.chars() {
        if c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | ' ' | '-') {
            out.push(c);
        } else {
            // one `_` per UTF-16 unit, as Java's pattern replaced them
            for _ in 0..c.len_utf16() {
                out.push('_');
            }
        }
    }
    let t = j::kotlin_trim(&out).trim_start_matches('.');
    j::take(t, 120)
}

/// The file ending for a kind of file (or its name's own ending).
pub fn ext(mime: &str, name: &str) -> String {
    if let Some((_, e)) = name.rsplit_once('.') {
        let e = e.to_lowercase();
        if (1..=5).contains(&e.chars().count()) && e.chars().all(char::is_alphanumeric) {
            return e;
        }
    }
    match mime {
        "image/jpeg" => "jpg",
        "image/png" => "png",
        "image/webp" => "webp",
        "image/heic" => "heic",
        "application/pdf" => "pdf",
        "text/plain" => "txt",
        _ => "bin",
    }
    .into()
}

/// The kind of file from its name.
pub fn mime_of(name: &str) -> &'static str {
    let e = name
        .rsplit_once('.')
        .map(|(_, e)| e.to_lowercase())
        .unwrap_or_default();
    match e.as_str() {
        "jpg" | "jpeg" => "image/jpeg",
        "png" => "image/png",
        "webp" => "image/webp",
        "heic" => "image/heic",
        "gif" => "image/gif",
        "pdf" => "application/pdf",
        "txt" => "text/plain",
        "doc" => "application/msword",
        "docx" => "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
        _ => "application/octet-stream",
    }
}

/// A file kept with a warranty, a claim or a receipt.
#[derive(Debug, Clone, PartialEq)]
pub struct Attachment {
    /// Its id.
    pub id: String,
    /// Its name.
    pub name: String,
    /// receipt, photo, manual or other.
    pub kind: String,
    /// Its kind of file.
    pub mime: String,
    /// Its size in bytes.
    pub size: i64,
    /// Where it was in 0.20.4's attachments folder (or a backup's path while reading one); "" when not here.
    pub file: String,
    /// Its SHA-256 (base64url), how the store and Plenty Connect know it; "" until known.
    pub hash: String,
}

impl Attachment {
    /// A new file.
    pub fn new(id: &str, name: &str, kind: &str, mime: &str, size: i64) -> Attachment {
        Attachment {
            id: id.into(),
            name: name.into(),
            kind: kind.into(),
            mime: mime.into(),
            size,
            file: String::new(),
            hash: String::new(),
        }
    }

    /// A picture (shown as a picture).
    pub fn is_image(&self) -> bool {
        self.mime.starts_with("image/")
    }

    /// A PDF.
    pub fn is_pdf(&self) -> bool {
        self.mime == "application/pdf"
    }

    /// Read as 0.20.4 read one.
    pub fn from_json(o: &Obj, ctx: &Ctx) -> Attachment {
        let id = j::opt_string(o, "id");
        let name = j::take(&j::opt_string(o, "name"), 200);
        let kind = j::opt_string(o, "kind");
        let mime = j::opt_string(o, "mime");
        let hash = j::opt_string(o, "hash");
        Attachment {
            id: if id.is_empty() { ctx.new_id() } else { id },
            name: if name.is_empty() { "File".into() } else { name },
            kind: if KINDS.contains(&kind.as_str()) {
                kind
            } else {
                OTHER.into()
            },
            mime: j::take(
                if mime.is_empty() {
                    "application/octet-stream"
                } else {
                    &mime
                },
                100,
            ),
            size: j::opt_long(o, "size", 0).max(0),
            file: safe_name(&j::opt_string(o, "file")),
            hash: if is_hash(&hash) { hash } else { String::new() },
        }
    }

    /// Written in 0.20.4's shape; `local` adds where it is on this phone.
    pub fn to_json(&self, local: bool) -> Value {
        let mut o = Map::new();
        o.insert("id".into(), j::s(&self.id));
        o.insert("name".into(), j::s(&self.name));
        o.insert("kind".into(), j::s(&self.kind));
        o.insert("mime".into(), j::s(&self.mime));
        o.insert("size".into(), json!(self.size));
        if local {
            o.insert("file".into(), j::s(&self.file));
        }
        if !self.hash.is_empty() {
            o.insert("hash".into(), j::s(&self.hash));
        }
        Value::Object(o)
    }
}

fn files_json(files: &[Attachment], local: bool) -> Value {
    Value::Array(files.iter().map(|a| a.to_json(local)).collect())
}

/// A claim's status from any words (Warracker's, a spreadsheet's), as 0.20.4 read it.
pub fn claim_status(s: &str) -> &'static str {
    let t = j::kotlin_trim(s);
    if let Some(x) = STATUSES.iter().find(|x| x.eq_ignore_ascii_case(t)) {
        return x;
    }
    match t.to_lowercase().as_str() {
        "open" | "new" => SUBMITTED,
        "inprogress" | "in_progress" | "pending" => IN_PROGRESS,
        "closed" | "done" | "fixed" | "replaced" | "refunded" => RESOLVED,
        "rejected" => DENIED,
        "canceled" => CANCELLED,
        _ => SUBMITTED,
    }
}

/// A claim made on a warranty.
#[derive(Debug, Clone, PartialEq)]
pub struct Claim {
    /// Its id.
    pub id: String,
    /// When it was claimed (kept as `2026-03-01`).
    pub date: String,
    /// One of [`STATUSES`].
    pub status: String,
    /// The claim or case number.
    pub number: String,
    /// What's wrong.
    pub description: String,
    /// What happened in the end.
    pub resolution: String,
    /// When it finished ("" while open).
    pub resolved_date: String,
    /// Its documents.
    pub files: Vec<Attachment>,
    /// When it last changed (ms).
    pub updated: i64,
    /// The chase-up day (new, handover §6.7): "" for none.
    pub follow_up: String,
}

impl Claim {
    /// A new claim, today, submitted.
    pub fn new(id: &str, ctx: &Ctx) -> Claim {
        Claim {
            id: id.into(),
            date: dates::iso(ctx.today),
            status: SUBMITTED.into(),
            number: String::new(),
            description: String::new(),
            resolution: String::new(),
            resolved_date: String::new(),
            files: Vec::new(),
            updated: ctx.now_ms,
            follow_up: String::new(),
        }
    }

    /// Submitted or in progress.
    pub fn is_open(&self) -> bool {
        self.status == SUBMITTED || self.status == IN_PROGRESS
    }

    /// The first line of what's wrong.
    pub fn first_line(&self) -> &str {
        self.description.lines().next().unwrap_or("").trim()
    }

    /// Read as 0.20.4 read one (plus `followUp`).
    pub fn from_json(o: &Obj, ctx: &Ctx) -> Claim {
        let id = j::opt_string(o, "id");
        Claim {
            id: if id.is_empty() { ctx.new_id() } else { id },
            date: dates::parse(&j::opt_string(o, "date"), false)
                .map(dates::iso)
                .unwrap_or_else(|| dates::iso(ctx.today)),
            status: claim_status(&j::opt_string(o, "status")).into(),
            number: j::take(&j::opt_string(o, "number"), 200),
            description: j::take(&j::opt_string(o, "description"), 20_000),
            resolution: j::take(&j::opt_string(o, "resolution"), 20_000),
            resolved_date: dates::tidy(&j::opt_string(o, "resolvedDate")),
            files: j::objects(o, "files")
                .into_iter()
                .map(|f| Attachment::from_json(f, ctx))
                .collect(),
            updated: j::opt_long(o, "updated", ctx.now_ms),
            follow_up: dates::tidy(&j::opt_string(o, "followUp")),
        }
    }

    /// Written in 0.20.4's shape, `followUp` after it.
    pub fn to_json(&self, local: bool) -> Value {
        let mut o = Map::new();
        o.insert("id".into(), j::s(&self.id));
        o.insert("date".into(), j::s(&self.date));
        o.insert("status".into(), j::s(&self.status));
        o.insert("number".into(), j::s(&self.number));
        o.insert("description".into(), j::s(&self.description));
        o.insert("resolution".into(), j::s(&self.resolution));
        o.insert("resolvedDate".into(), j::s(&self.resolved_date));
        o.insert("updated".into(), json!(self.updated));
        o.insert("files".into(), files_json(&self.files, local));
        o.insert("followUp".into(), j::s(&self.follow_up));
        Value::Object(o)
    }
}

/// How a warranty is doing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Status {
    /// Covered.
    Active,
    /// Ending soon.
    Soon,
    /// Ended.
    Expired,
    /// For life.
    Lifetime,
    /// No end date.
    NoDate,
}

impl Status {
    /// The status colour (each is always shown with its words): light enough to read on true black, each a
    /// different lightness (Standard §5.2).
    pub fn colour(self) -> u32 {
        match self {
            Status::Active => 0xFF4CAF7A,
            Status::Soon => 0xFFE0A030,
            Status::Expired => 0xFFF07060,
            Status::Lifetime => 0xFF6FA8E8,
            Status::NoDate => 0xFFA0A0A0,
        }
    }
}

/// Where a record lives: on Plenty Connect, whose it is, who it's shared with (0.20.4's sync fields).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Place {
    /// Its id on Plenty Connect ("" until sent).
    pub remote: String,
    /// The server's rev.
    pub rev: i64,
    /// Changed here, waiting to be sent.
    pub dirty: bool,
    /// "" for yours; otherwise whose it is in words ("Emily", "Household").
    pub owner: String,
    /// The owner's person id.
    pub owner_id: String,
    /// Who it's shared with ("private", "household", "household:view", people…).
    pub share: String,
    /// Shared with you to see only.
    pub view_only: bool,
    /// Kept on this phone only: never sent.
    pub phone_only: bool,
}

impl Place {
    fn read(o: &Obj) -> Place {
        let share = j::str_of(o, "share", 2000);
        Place {
            remote: j::str_of(o, "remote", 200),
            rev: j::opt_long(o, "rev", 0),
            dirty: j::opt_bool(o, "dirty"),
            owner: j::str_of(o, "owner", 100),
            owner_id: j::str_of(o, "ownerId", 100),
            share: if share.is_empty() {
                "private".into()
            } else {
                share
            },
            view_only: j::opt_bool(o, "viewOnly"),
            phone_only: j::opt_bool(o, "phoneOnly"),
        }
    }

    fn write(&self, o: &mut Obj) {
        o.insert("remote".into(), j::s(&self.remote));
        o.insert("rev".into(), json!(self.rev));
        o.insert("dirty".into(), json!(self.dirty));
        o.insert("owner".into(), j::s(&self.owner));
        o.insert("ownerId".into(), j::s(&self.owner_id));
        o.insert("share".into(), j::s(&self.share));
        o.insert("viewOnly".into(), json!(self.view_only));
        o.insert("phoneOnly".into(), json!(self.phone_only));
    }

    /// Yours.
    pub fn is_mine(&self) -> bool {
        self.owner.is_empty()
    }

    /// Shared with the household.
    pub fn is_household(&self) -> bool {
        self.share.starts_with("household")
    }

    /// Whether this phone can change it.
    pub fn can_change(&self) -> bool {
        !self.view_only
    }
}

const PLACE_KEYS: [&str; 9] = [
    "id",
    "remote",
    "rev",
    "dirty",
    "owner",
    "ownerId",
    "share",
    "viewOnly",
    "phoneOnly",
];

const WARRANTY_KEYS: [&str; 27] = [
    "kind",
    "name",
    "brand",
    "model",
    "serials",
    "category",
    "tags",
    "vendor",
    "type",
    "purchaseDate",
    "price",
    "currency",
    "lifetime",
    "years",
    "months",
    "days",
    "expiresOn",
    "url",
    "notes",
    "archived",
    "remind",
    "cover",
    "files",
    "claims",
    "created",
    "updated",
    "expires",
];

/// Keys a phone, a backup or a sync adds around the record (never kept as the record's own).
const AROUND: [&str; 2] = ["uid", "path"];

fn others(o: &Obj, known: &[&str]) -> Map<String, Value> {
    o.iter()
        .filter(|(k, _)| {
            !known.contains(&k.as_str())
                && !PLACE_KEYS.contains(&k.as_str())
                && !AROUND.contains(&k.as_str())
        })
        .map(|(k, v)| (k.clone(), v.clone()))
        .collect()
}

fn list_of(o: &Obj, key: &str, max: usize) -> Vec<String> {
    j::opt_array(o, key)
        .map(|a| {
            a.iter()
                .take(max)
                .map(|v| j::take(j::kotlin_trim(&j::item_string(v)), 200))
                .filter(|s| !s.is_empty())
                .collect()
        })
        .unwrap_or_default()
}

/// One warranty.
#[derive(Debug, Clone, PartialEq)]
pub struct Warranty {
    /// Its id (on this phone).
    pub id: String,
    /// What it is.
    pub name: String,
    /// Brand.
    pub brand: String,
    /// Model.
    pub model: String,
    /// Serial numbers.
    pub serials: Vec<String>,
    /// Category.
    pub category: String,
    /// Tags.
    pub tags: Vec<String>,
    /// Where it was bought (Warracker's "vendor").
    pub vendor: String,
    /// Kind of warranty (Manufacturer, Extended…; Warracker's "warranty type").
    pub kind: String,
    /// When it was bought ("" if not known).
    pub purchase_date: String,
    /// Its price, in cents.
    pub price: Option<i64>,
    /// Its currency ("" for Format's).
    pub currency: String,
    /// Covered for life.
    pub lifetime: bool,
    /// Years covered.
    pub years: i64,
    /// Months covered.
    pub months: i64,
    /// Days covered.
    pub days: i64,
    /// An end date typed by hand: wins over the length.
    pub expires_on: String,
    /// Its web page.
    pub url: String,
    /// Notes.
    pub notes: String,
    /// Out of the list and its reminders.
    pub archived: bool,
    /// Its own reminder days; `None` for the usual ones, empty for none.
    pub remind: Option<Vec<i64>>,
    /// The file shown as its picture ("" for the first photo).
    pub cover: String,
    /// Its files.
    pub files: Vec<Attachment>,
    /// Its claims.
    pub claims: Vec<Claim>,
    /// When it was added (ms).
    pub created: i64,
    /// When it last changed (ms).
    pub updated: i64,
    /// Where it lives.
    pub place: Place,
    /// Fields this version doesn't know, kept and sent on.
    pub other: Map<String, Value>,
}

impl Warranty {
    /// A new, empty warranty.
    pub fn new(id: &str, ctx: &Ctx) -> Warranty {
        Warranty {
            id: id.into(),
            name: String::new(),
            brand: String::new(),
            model: String::new(),
            serials: Vec::new(),
            category: String::new(),
            tags: Vec::new(),
            vendor: String::new(),
            kind: String::new(),
            purchase_date: String::new(),
            price: None,
            currency: String::new(),
            lifetime: false,
            years: 0,
            months: 0,
            days: 0,
            expires_on: String::new(),
            url: String::new(),
            notes: String::new(),
            archived: false,
            remind: None,
            cover: String::new(),
            files: Vec::new(),
            claims: Vec::new(),
            created: ctx.now_ms,
            updated: ctx.now_ms,
            place: Place {
                share: "private".into(),
                ..Place::default()
            },
            other: Map::new(),
        }
    }

    /// Read from its JSON (this phone's, a backup's or the server's), every field checked and kept to size.
    pub fn from_json(o: &Obj, ctx: &Ctx) -> Warranty {
        let id = j::str_of(o, "id", 100);
        let url = j::str_of(o, "url", 2000);
        Warranty {
            id: if id.is_empty() { ctx.new_id() } else { id },
            name: j::str_of(o, "name", 300),
            brand: j::str_of(o, "brand", 200),
            model: j::str_of(o, "model", 200),
            serials: list_of(o, "serials", 50),
            category: j::str_of(o, "category", 100),
            tags: list_of(o, "tags", 50),
            vendor: j::str_of(o, "vendor", 200),
            kind: j::str_of(o, "type", 100),
            purchase_date: dates::tidy(&j::str_of(o, "purchaseDate", 500)),
            price: if j::is_null(o, "price") {
                None
            } else {
                money::from_json(o.get("price"))
            },
            currency: money::code(&j::str_of(o, "currency", 10)),
            lifetime: j::opt_bool(o, "lifetime"),
            years: j::opt_int(o, "years", 0).clamp(0, 100),
            months: j::opt_int(o, "months", 0).clamp(0, 1200),
            days: j::opt_int(o, "days", 0).clamp(0, 36_500),
            expires_on: dates::tidy(&j::str_of(o, "expiresOn", 500)),
            url: if url.is_empty() || url.starts_with("https://") || url.starts_with("http://") {
                url
            } else {
                String::new()
            },
            notes: j::str_of(o, "notes", 50_000),
            archived: j::opt_bool(o, "archived"),
            remind: j::opt_array(o, "remind").map(|a| {
                crate::remind::clean(&a.iter().map(|v| j::item_int(v, -1)).collect::<Vec<_>>())
            }),
            cover: j::str_of(o, "cover", 100),
            files: j::objects(o, "files")
                .into_iter()
                .take(200)
                .map(|f| Attachment::from_json(f, ctx))
                .collect(),
            claims: j::objects(o, "claims")
                .into_iter()
                .take(200)
                .map(|c| Claim::from_json(c, ctx))
                .collect(),
            created: j::opt_long(o, "created", ctx.now_ms),
            updated: j::opt_long(o, "updated", ctx.now_ms),
            place: Place::read(o),
            other: others(o, &WARRANTY_KEYS),
        }
    }

    /// What goes to Plenty Connect, a backup or another phone (0.20.4's `data()`): the warranty itself, with the
    /// worked-out `expires` for the server's web page. No price or the usual reminders go as `null`, so the server
    /// clears them.
    pub fn data(&self, local: bool) -> Map<String, Value> {
        let mut o = Map::new();
        o.insert("kind".into(), j::s("warranty"));
        o.insert("name".into(), j::s(&self.name));
        o.insert("brand".into(), j::s(&self.brand));
        o.insert("model".into(), j::s(&self.model));
        o.insert("serials".into(), json!(self.serials));
        o.insert("category".into(), j::s(&self.category));
        o.insert("tags".into(), json!(self.tags));
        o.insert("vendor".into(), j::s(&self.vendor));
        o.insert("type".into(), j::s(&self.kind));
        o.insert("purchaseDate".into(), j::s(&self.purchase_date));
        o.insert(
            "price".into(),
            self.price.map(money::to_json).unwrap_or(Value::Null),
        );
        o.insert("currency".into(), j::s(&self.currency));
        o.insert("lifetime".into(), json!(self.lifetime));
        o.insert("years".into(), json!(self.years));
        o.insert("months".into(), json!(self.months));
        o.insert("days".into(), json!(self.days));
        o.insert("expiresOn".into(), j::s(&self.expires_on));
        o.insert("url".into(), j::s(&self.url));
        o.insert("notes".into(), j::s(&self.notes));
        o.insert("archived".into(), json!(self.archived));
        o.insert(
            "remind".into(),
            self.remind
                .as_ref()
                .map(|r| json!(r))
                .unwrap_or(Value::Null),
        );
        o.insert("cover".into(), j::s(&self.cover));
        o.insert("files".into(), files_json(&self.files, local));
        o.insert(
            "claims".into(),
            Value::Array(self.claims.iter().map(|c| c.to_json(local)).collect()),
        );
        o.insert("created".into(), json!(self.created));
        o.insert("updated".into(), json!(self.updated));
        let expires = match self.expires() {
            Some(d) => dates::iso(d),
            None if self.lifetime => "lifetime".into(),
            None => String::new(),
        };
        o.insert("expires".into(), j::s(&expires));
        for (k, v) in &self.other {
            o.insert(k.clone(), v.clone());
        }
        o
    }

    /// What's kept on this phone, everything included (0.20.4's `toJson`).
    pub fn to_json(&self) -> Value {
        let mut o = self.data(true);
        o.insert("id".into(), j::s(&self.id));
        self.place.write(&mut o);
        Value::Object(o)
    }

    /// Yours.
    pub fn is_mine(&self) -> bool {
        self.place.is_mine()
    }

    /// When it ends: the end date typed by hand, or bought + years + months + days; never for life; `None` with no
    /// bought date or no length.
    pub fn expires(&self) -> Option<Date> {
        if self.lifetime {
            return None;
        }
        if let Some(d) = dates::parse(&self.expires_on, false) {
            return Some(d);
        }
        let bought = dates::parse(&self.purchase_date, false)?;
        if self.years == 0 && self.months == 0 && self.days == 0 {
            return None;
        }
        dates::add(bought, self.years, self.months, self.days)
    }

    /// Days until it ends (0 on the last day, negative after).
    pub fn days_left(&self, today: Date) -> Option<i64> {
        self.expires().map(|e| dates::days_between(today, e))
    }

    /// For life · No end date · Ended · Ending soon (0 to `soon_days` left) · Covered.
    pub fn status(&self, today: Date, soon_days: i64) -> Status {
        if self.lifetime {
            return Status::Lifetime;
        }
        match self.days_left(today) {
            None => Status::NoDate,
            Some(d) if d < 0 => Status::Expired,
            Some(d) if d <= soon_days => Status::Soon,
            Some(_) => Status::Active,
        }
    }

    /// How many claims are open.
    pub fn open_claims(&self) -> usize {
        self.claims.iter().filter(|c| c.is_open()).count()
    }

    /// Its picture: the one chosen, or the first photo.
    pub fn photo(&self) -> Option<&Attachment> {
        self.files
            .iter()
            .find(|a| a.id == self.cover && a.is_image())
            .or_else(|| self.files.iter().find(|a| a.kind == PHOTO && a.is_image()))
    }

    /// Whether every word searched for is somewhere in it (its details, serials, tags, file names and claims).
    pub fn matches(&self, q: &str) -> bool {
        let words: Vec<String> = q.split_whitespace().map(str::to_lowercase).collect();
        if words.is_empty() {
            return true;
        }
        let mut hay: Vec<&str> = vec![
            &self.name,
            &self.brand,
            &self.model,
            &self.category,
            &self.vendor,
            &self.kind,
            &self.notes,
            &self.place.owner,
            &self.url,
        ];
        hay.extend(self.serials.iter().map(String::as_str));
        hay.extend(self.tags.iter().map(String::as_str));
        hay.extend(self.files.iter().map(|f| f.name.as_str()));
        for c in &self.claims {
            hay.push(&c.number);
            hay.push(&c.description);
        }
        let hay = hay.join("\n").to_lowercase();
        words.iter().all(|w| hay.contains(w.as_str()))
    }

    /// Every file, its own and its claims'.
    pub fn all_files(&self) -> impl Iterator<Item = &Attachment> {
        self.files
            .iter()
            .chain(self.claims.iter().flat_map(|c| c.files.iter()))
    }

    /// "Make a copy": another one the same (bought two), without serials, files or claims.
    pub fn copy_of(&self, id: &str, ctx: &Ctx) -> Warranty {
        Warranty {
            id: id.into(),
            serials: Vec::new(),
            files: Vec::new(),
            claims: Vec::new(),
            cover: String::new(),
            created: ctx.now_ms,
            updated: ctx.now_ms,
            archived: false,
            place: Place {
                share: if self.is_mine() {
                    self.place.share.clone()
                } else {
                    "private".into()
                },
                phone_only: self.place.phone_only && self.is_mine(),
                ..Place::default()
            },
            ..self.clone()
        }
    }
}

const RECEIPT_KEYS: [&str; 9] = [
    "kind", "file", "shop", "date", "price", "currency", "notes", "created", "updated",
];

/// A receipt kept before it's on a warranty ("Not on a warranty yet", handover §6.3): a new record kind in the same
/// collection.
#[derive(Debug, Clone, PartialEq)]
pub struct Receipt {
    /// Its id (on this phone).
    pub id: String,
    /// Its file.
    pub file: Attachment,
    /// The shop.
    pub shop: String,
    /// Its date ("" if not known).
    pub date: String,
    /// Its price, in cents.
    pub price: Option<i64>,
    /// Its currency ("" for Format's).
    pub currency: String,
    /// Notes.
    pub notes: String,
    /// When it was added (ms).
    pub created: i64,
    /// When it last changed (ms).
    pub updated: i64,
    /// Where it lives (the same rules as a warranty).
    pub place: Place,
    /// Fields this version doesn't know.
    pub other: Map<String, Value>,
}

impl Receipt {
    /// A new receipt on its own, dated `date`.
    pub fn new(id: &str, file: Attachment, date: Date, ctx: &Ctx) -> Receipt {
        Receipt {
            id: id.into(),
            file,
            shop: String::new(),
            date: dates::iso(date),
            price: None,
            currency: String::new(),
            notes: String::new(),
            created: ctx.now_ms,
            updated: ctx.now_ms,
            place: Place {
                share: "private".into(),
                ..Place::default()
            },
            other: Map::new(),
        }
    }

    /// Read from its JSON, every field checked and kept to size, as a warranty's.
    pub fn from_json(o: &Obj, ctx: &Ctx) -> Receipt {
        let id = j::str_of(o, "id", 100);
        let empty = Map::new();
        let file = o.get("file").and_then(Value::as_object).unwrap_or(&empty);
        let mut file = Attachment::from_json(file, ctx);
        file.kind = RECEIPT.into();
        Receipt {
            id: if id.is_empty() { ctx.new_id() } else { id },
            file,
            shop: j::str_of(o, "shop", 200),
            date: dates::tidy(&j::str_of(o, "date", 500)),
            price: if j::is_null(o, "price") {
                None
            } else {
                money::from_json(o.get("price"))
            },
            currency: money::code(&j::str_of(o, "currency", 10)),
            notes: j::str_of(o, "notes", 50_000),
            created: j::opt_long(o, "created", ctx.now_ms),
            updated: j::opt_long(o, "updated", ctx.now_ms),
            place: Place::read(o),
            other: others(o, &RECEIPT_KEYS),
        }
    }

    /// What goes to Plenty Connect, a backup or another phone.
    pub fn data(&self, local: bool) -> Map<String, Value> {
        let mut o = Map::new();
        o.insert("kind".into(), j::s("receipt"));
        o.insert("file".into(), self.file.to_json(local));
        o.insert("shop".into(), j::s(&self.shop));
        o.insert("date".into(), j::s(&self.date));
        o.insert(
            "price".into(),
            self.price.map(money::to_json).unwrap_or(Value::Null),
        );
        o.insert("currency".into(), j::s(&self.currency));
        o.insert("notes".into(), j::s(&self.notes));
        o.insert("created".into(), json!(self.created));
        o.insert("updated".into(), json!(self.updated));
        for (k, v) in &self.other {
            o.insert(k.clone(), v.clone());
        }
        o
    }

    /// What's kept on this phone, everything included.
    pub fn to_json(&self) -> Value {
        let mut o = self.data(true);
        o.insert("id".into(), j::s(&self.id));
        self.place.write(&mut o);
        Value::Object(o)
    }

    /// Whether every word searched for is in its shop, file name or notes.
    pub fn matches(&self, q: &str) -> bool {
        let hay = format!("{}\n{}\n{}", self.shop, self.file.name, self.notes).to_lowercase();
        q.split_whitespace()
            .all(|w| hay.contains(w.to_lowercase().as_str()))
    }

    /// Put on a warranty (handover §6.3): a new warranty filled from it (Bought from ← Shop, Bought ← Date,
    /// Price ← Price), with the file on it.
    pub fn into_new_warranty(&self, id: &str, ctx: &Ctx) -> Warranty {
        let mut w = Warranty::new(id, ctx);
        w.vendor = self.shop.clone();
        w.purchase_date = self.date.clone();
        w.price = self.price;
        w.currency = self.currency.clone();
        w.files.push(self.file.clone());
        w.place.share = self.place.share.clone();
        w.place.phone_only = self.place.phone_only;
        w
    }
}

/// The kind of a record in the `warranties` collection (missing means a warranty, as 0.20.4 read it).
pub fn kind_of(data: &Obj) -> String {
    let k = j::opt_string(data, "kind");
    if k.is_empty() {
        "warranty".into()
    } else {
        k
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ctx() -> Ctx {
        Ctx::new(Date::new(2026, 12, 5).unwrap(), 1_765_000_000_000, 7)
    }

    fn w(ctx: &Ctx) -> Warranty {
        Warranty::new("w1", ctx)
    }

    // 0.20.4's WarrantyModelTest, as vectors
    #[test]
    fn ends_from_the_length() {
        let c = ctx();
        let mut x = w(&c);
        x.purchase_date = "2025-12-20".into();
        x.years = 1;
        assert_eq!(x.expires(), Some(Date::new(2026, 12, 20).unwrap()));
        assert_eq!(x.days_left(c.today), Some(15));
        assert_eq!(x.status(c.today, 30), Status::Soon);
        assert_eq!(x.status(c.today, 14), Status::Active);
    }

    #[test]
    fn a_typed_end_date_wins() {
        let c = ctx();
        let mut x = w(&c);
        x.purchase_date = "2025-01-01".into();
        x.years = 5;
        x.expires_on = "2026-01-01".into();
        assert_eq!(x.expires(), Some(Date::new(2026, 1, 1).unwrap()));
        assert_eq!(x.status(c.today, 30), Status::Expired);
    }

    #[test]
    fn lifetime_and_no_date() {
        let c = ctx();
        let mut x = w(&c);
        x.lifetime = true;
        x.purchase_date = "2020-01-01".into();
        x.years = 1;
        assert_eq!(x.status(c.today, 30), Status::Lifetime);
        assert_eq!(x.expires(), None);
        let mut y = w(&c);
        y.years = 2;
        assert_eq!(y.status(c.today, 30), Status::NoDate);
        let mut z = w(&c);
        z.purchase_date = "2026-01-01".into();
        assert_eq!(z.status(c.today, 30), Status::NoDate);
    }

    #[test]
    fn months_and_days_add_up() {
        let c = ctx();
        let mut x = w(&c);
        x.purchase_date = "2026-01-31".into();
        x.months = 1;
        x.days = 3;
        assert_eq!(x.expires(), Some(Date::new(2026, 3, 3).unwrap()));
    }

    #[test]
    fn json_round_trip_and_what_the_server_gets() {
        let c = ctx();
        let mut x = w(&c);
        x.name = "Laptop".into();
        x.brand = "Framework".into();
        x.serials = vec!["FW1".into(), "FW2".into()];
        x.purchase_date = "2026-02-01".into();
        x.price = Some(199_900);
        x.currency = "AUD".into();
        x.years = 3;
        x.url = "https://frame.work".into();
        x.remind = Some(vec![30, 7]);
        let mut a = Attachment::new("a1", "receipt.pdf", RECEIPT, "application/pdf", 1234);
        a.file = "abc.pdf".into();
        a.hash = "a".repeat(43);
        x.files.push(a);
        let mut cl = Claim::new("c1", &c);
        cl.status = IN_PROGRESS.into();
        cl.follow_up = "2026-12-20".into();
        x.claims.push(cl);
        x.place.remote = "dev.x".into();
        x.place.rev = 4;
        x.place.share = "household".into();
        x.other.insert("fromTheFuture".into(), json!({"a": 1}));
        let back = Warranty::from_json(x.to_json().as_object().unwrap(), &c);
        assert_eq!(back, x);
        let d = x.data(false);
        assert!(!d.contains_key("remote") && !d.contains_key("dirty"));
        assert!(!d["files"][0].as_object().unwrap().contains_key("file"));
        assert_eq!(d["files"][0]["hash"], json!("a".repeat(43)));
        assert_eq!(d["expires"], json!("2029-02-01"));
        assert_eq!(d["price"], json!(1999));
        assert_eq!(d["fromTheFuture"], json!({"a": 1}));
        // 0.20.4's key order
        let keys: Vec<&String> = d.keys().take(5).collect();
        assert_eq!(keys, ["kind", "name", "brand", "model", "serials"]);
    }

    #[test]
    fn cleared_fields_go_as_null() {
        let c = ctx();
        let x = w(&c);
        let d = x.data(false);
        assert_eq!(d["price"], Value::Null);
        assert_eq!(d["remind"], Value::Null);
        let back = Warranty::from_json(&d, &c);
        assert_eq!(back.price, None);
        assert_eq!(back.remind, None);
    }

    #[test]
    fn from_json_keeps_things_to_size() {
        let c = ctx();
        let o = json!({"name": "x".repeat(1000), "years": 5000, "url": "javascript:alert(1)", "price": -3,
            "currency": "dollars", "purchaseDate": "garbage",
            "files": [{"name": "a", "file": "../../etc/passwd", "kind": "weird"}]});
        let x = Warranty::from_json(o.as_object().unwrap(), &c);
        assert_eq!(x.name.len(), 300);
        assert_eq!(x.years, 100);
        assert_eq!(x.url, "");
        assert_eq!(x.price, None);
        assert_eq!(x.currency, "");
        assert_eq!(x.purchase_date, "");
        assert_eq!(x.files[0].file, "passwd");
        assert_eq!(x.files[0].kind, OTHER);
        assert_eq!(x.place.share, "private");
    }

    #[test]
    fn search_looks_everywhere() {
        let c = ctx();
        let mut x = w(&c);
        x.name = "Fridge".into();
        x.brand = "Fisher & Paykel".into();
        x.serials = vec!["SN-99".into()];
        let mut cl = Claim::new("k", &c);
        cl.number = "CASE77".into();
        x.claims.push(cl);
        assert!(x.matches("fisher fridge"));
        assert!(x.matches("sn-99"));
        assert!(x.matches("case77"));
        assert!(!x.matches("toaster"));
        assert!(x.matches(""));
    }

    #[test]
    fn claim_statuses_from_anywhere() {
        assert_eq!(claim_status("in progress"), IN_PROGRESS);
        assert_eq!(claim_status("refunded"), RESOLVED);
        assert_eq!(claim_status("canceled"), CANCELLED);
        assert_eq!(claim_status("???"), SUBMITTED);
        let c = ctx();
        let mut k = Claim::new("k", &c);
        assert!(k.is_open());
        k.status = DENIED.into();
        assert!(!k.is_open());
    }

    #[test]
    fn names_and_kinds_of_files() {
        assert_eq!(safe_name("../../etc/passwd"), "passwd");
        assert_eq!(safe_name("C:\\x\\Receipt (1).pdf"), "Receipt _1_.pdf");
        assert_eq!(safe_name("..hidden"), "hidden");
        assert_eq!(safe_name("a😀.jpg"), "a__.jpg");
        assert_eq!(ext("image/jpeg", "photo"), "jpg");
        assert_eq!(ext("image/jpeg", "scan.PNG"), "png");
        assert_eq!(mime_of("Manual.PDF"), "application/pdf");
        assert!(is_hash(&"a".repeat(43)));
        assert!(!is_hash(&"a".repeat(42)));
    }

    #[test]
    fn receipts_on_their_own() {
        let c = ctx();
        let mut r = Receipt::new(
            "r1",
            Attachment::new("f1", "Receipt.pdf", RECEIPT, "application/pdf", 10),
            Date::new(2025, 12, 24).unwrap(),
            &c,
        );
        r.shop = "The Good Guys".into();
        r.price = Some(114_900);
        let back = Receipt::from_json(r.to_json().as_object().unwrap(), &c);
        assert_eq!(back, r);
        assert_eq!(kind_of(&r.data(false)), "receipt");
        let w = r.into_new_warranty("w9", &c);
        assert_eq!(
            (w.vendor.as_str(), w.purchase_date.as_str(), w.price),
            ("The Good Guys", "2025-12-24", Some(114_900))
        );
        assert_eq!(w.files.len(), 1);
        assert!(r.matches("good receipt"));
    }

    #[test]
    fn ids_look_like_0_20_4s() {
        let c = ctx();
        let a = c.new_id();
        let b = c.new_id();
        assert_ne!(a, b);
        assert_eq!(a.len(), 36);
        assert_eq!(a.chars().nth(14), Some('4'));
    }
}
