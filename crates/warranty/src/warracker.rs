//! Bringing everything across from a Warracker server (handover §9.4): its API paths, field names and claim words are
//! facts to match (none of its code). Signing in (`/api/auth/login`), every warranty (`/api/warranties?
//! include_archived=true`, and older servers' `/api/warranties/archived`), each one's claims, every file through
//! `/api/secure-file/…`, then signing out. Nothing on Warracker changes. The HTTP itself is Plenty Core's; this is
//! what to ask and how to read the answers.

use serde_json::{json, Value};

use crate::dates;
use crate::json::{self as j, Obj};
use crate::money;
use crate::record::{
    claim_status, mime_of, Attachment, Claim, Ctx, Warranty, MANUAL, OTHER, PHOTO, RECEIPT,
};
use crate::words::w;

/// Sign in.
pub const LOGIN: &str = "/api/auth/login";
/// Sign out.
pub const LOGOUT: &str = "/api/auth/logout";
/// Every warranty, archived ones too.
pub const WARRANTIES: &str = "/api/warranties?include_archived=true";
/// Older Warracker lists the archived ones on their own.
pub const ARCHIVED: &str = "/api/warranties/archived";
/// A file marked so the importer knows to download it.
pub const REMOTE: &str = "warracker:";

/// A warranty's claims.
pub fn claims_path(id: i64) -> String {
    format!("/api/warranties/{id}/claims")
}

/// The sign-in body.
pub fn login_body(user: &str, password: &str) -> Value {
    json!({"username": user, "password": password})
}

/// The address as typed, made whole: `https://` unless it says `http://` (the network piece allows plain http only
/// at home); no slash at the end.
pub fn base(typed: &str) -> String {
    let t = typed.trim().trim_end_matches('/');
    if t.starts_with("http://") || t.starts_with("https://") {
        t.to_string()
    } else {
        format!("https://{t}")
    }
}

fn encode_part(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'*') {
            out.push(char::from(b));
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

/// The download path for one of its files; `None` when it can't be fetched (empty, or trying to climb out).
pub fn file_path(path: &str) -> Option<String> {
    let p = path.strip_prefix('/').unwrap_or(path);
    let p = p.strip_prefix("uploads/").unwrap_or(p);
    if p.is_empty() || p.contains("..") {
        return None;
    }
    Some(format!(
        "/api/secure-file/{}",
        p.split('/').map(encode_part).collect::<Vec<_>>().join("/")
    ))
}

/// The token from the sign-in answer, or the words to show (Warracker's own message, or ours).
pub fn token(answer: &Value) -> Result<String, String> {
    let o = answer
        .as_object()
        .ok_or_else(|| w("wr_warracker_unreachable"))?;
    let t = j::opt_string(o, "token");
    if t.is_empty() || t == "null" {
        let m = j::opt_string(o, "message");
        Err(if m.is_empty() {
            w("wr_warracker_unreachable")
        } else {
            m
        })
    } else {
        Ok(t)
    }
}

/// Words for a refused sign-in (401 or 403): Warracker's message, or ours.
pub fn refused(body: &str) -> String {
    serde_json::from_str::<Value>(body)
        .ok()
        .and_then(|v| v.get("message").and_then(Value::as_str).map(String::from))
        .filter(|m| !m.is_empty())
        .unwrap_or_else(|| w("wr_warracker_refused"))
}

/// Both lists merged by id (the archived list's ones marked archived), in order.
pub fn merge(all: &[Value], archived: &[Value]) -> Vec<Obj> {
    let mut out: Vec<Obj> = Vec::new();
    let id_of = |o: &Obj| j::opt_int(o, "id", 0);
    for v in all {
        if let Some(o) = v.as_object() {
            if let Some(i) = out.iter().position(|x| id_of(x) == id_of(o)) {
                if let Some(slot) = out.get_mut(i) {
                    *slot = o.clone();
                }
            } else {
                out.push(o.clone());
            }
        }
    }
    for v in archived {
        if let Some(o) = v.as_object() {
            if !out.iter().any(|x| id_of(x) == id_of(o)) {
                let mut o = o.clone();
                o.insert("is_archived".into(), json!(true));
                out.push(o);
            }
        }
    }
    out
}

fn s(o: &Obj, k: &str) -> String {
    let v = j::opt_string(o, k);
    if v == "null" {
        String::new()
    } else {
        j::kotlin_trim(&v).to_string()
    }
}

/// Warracker's warranty as one of ours; its files still on Warracker ([`REMOTE`] + their path).
pub fn map(o: &Obj, currency: &str, ctx: &Ctx) -> Warranty {
    let years = j::opt_int(o, "warranty_duration_years", 0);
    let months = j::opt_int(o, "warranty_duration_months", 0);
    let days = j::opt_int(o, "warranty_duration_days", 0);
    let no_length = years == 0 && months == 0 && days == 0;
    let mut files = Vec::new();
    for (k, kind) in [
        ("invoice_path", RECEIPT),
        ("product_photo_path", PHOTO),
        ("manual_path", MANUAL),
        ("other_document_path", OTHER),
    ] {
        let p = s(o, k);
        if p.is_empty() {
            continue;
        }
        let name = p.rsplit('/').next().unwrap_or(&p).to_string();
        let mut a = Attachment::new(&ctx.new_id(), &name, kind, mime_of(&name), 0);
        a.file = format!("{REMOTE}{p}");
        files.push(a);
    }
    let links: Vec<String> = [
        ("invoice_url", "Invoice"),
        ("manual_url", "Manual"),
        ("other_document_url", "Other document"),
    ]
    .iter()
    .filter_map(|(k, label)| {
        let v = s(o, k);
        v.starts_with("http").then(|| format!("{label}: {v}"))
    })
    .collect();
    let paperless = [
        "paperless_invoice_id",
        "paperless_manual_id",
        "paperless_photo_id",
        "paperless_other_id",
    ]
    .iter()
    .filter(|k| j::opt_int(o, k, 0) > 0)
    .count();
    let mut notes = Vec::new();
    let own = s(o, "notes");
    if !own.is_empty() {
        notes.push(own);
    }
    if !links.is_empty() {
        notes.push(links.join("\n"));
    }
    if paperless > 0 {
        notes.push(format!(
            "{paperless} document(s) kept in Paperless-ngx (not brought across)."
        ));
    }
    let claims = j::objects(o, "claims")
        .into_iter()
        .map(|c| {
            let mut k = Claim::new(&ctx.new_id(), ctx);
            k.date = dates::parse(&j::opt_string(c, "claim_date"), false)
                .map(dates::iso)
                .unwrap_or_else(|| dates::iso(ctx.today));
            k.status = claim_status(&j::opt_string(c, "status")).into();
            k.number = s(c, "claim_number");
            k.description = s(c, "description");
            k.resolution = s(c, "resolution");
            k.resolved_date = dates::tidy(&j::opt_string(c, "resolution_date"));
            k.files = j::objects(c, "documents")
                .into_iter()
                .filter_map(|d| {
                    let p = s(d, "file_path");
                    if p.is_empty() {
                        return None;
                    }
                    let original = s(d, "original_filename");
                    let name = if original.is_empty() {
                        p.rsplit('/').next().unwrap_or(&p).to_string()
                    } else {
                        original
                    };
                    let mut a = Attachment::new(&ctx.new_id(), &name, OTHER, mime_of(&name), 0);
                    a.file = format!("{REMOTE}{p}");
                    Some(a)
                })
                .collect();
            k
        })
        .collect();
    let tags = j::opt_array(o, "tags")
        .map(|a| {
            a.iter()
                .map(|t| match t {
                    Value::Object(to) => j::opt_string(to, "name"),
                    other => j::item_string(other),
                })
                .filter(|t| !t.trim().is_empty())
                .collect()
        })
        .unwrap_or_default();
    let serials = j::opt_array(o, "serial_numbers")
        .map(|a| {
            a.iter()
                .map(|v| j::item_string(v).trim().to_string())
                .filter(|v| !v.is_empty())
                .collect()
        })
        .unwrap_or_default();
    let mut x = Warranty::new(&ctx.new_id(), ctx);
    let name = s(o, "product_name");
    x.name = if name.is_empty() {
        "Warranty".into()
    } else {
        name
    };
    x.purchase_date = dates::tidy(&s(o, "purchase_date"));
    x.lifetime = j::opt_bool(o, "is_lifetime");
    x.years = years.clamp(0, 100);
    x.months = months.clamp(0, 1200);
    x.days = days.clamp(0, 36_500);
    x.expires_on = if no_length {
        dates::tidy(&s(o, "expiration_date"))
    } else {
        String::new()
    };
    x.price = if j::is_null(o, "purchase_price") {
        None
    } else {
        j::opt_double(o, "purchase_price").and_then(money::from_f64)
    };
    let cur = money::code(&s(o, "currency"));
    x.currency = if cur.is_empty() { currency.into() } else { cur };
    x.serials = serials;
    x.tags = tags;
    let url = s(o, "product_url");
    x.url = if url.starts_with("http") {
        url
    } else {
        String::new()
    };
    x.vendor = s(o, "vendor");
    x.kind = s(o, "warranty_type");
    x.model = s(o, "model_number");
    x.notes = notes.join("\n\n");
    x.archived = j::opt_bool(o, "is_archived") || !s(o, "archived_at").is_empty();
    x.cover = files
        .iter()
        .find(|a: &&Attachment| a.kind == PHOTO)
        .map(|a| a.id.clone())
        .unwrap_or_default();
    x.files = files;
    x.claims = claims;
    x
}

/// "Copying 3 of 12…".
pub fn progress(done: usize, total: usize) -> String {
    crate::words::fill(
        "wr_warracker_progress",
        &[&done.to_string(), &total.to_string()],
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::record::IN_PROGRESS;
    use jiff::civil::Date;

    fn ctx() -> Ctx {
        Ctx::new(Date::new(2026, 12, 5).unwrap(), 0, 6)
    }

    // 0.20.4's WarrackerTest, as vectors
    #[test]
    fn maps_a_warranty() {
        let o = json!({"id":7,"product_name":"Dishwasher","purchase_date":"2025-03-01","expiration_date":"2027-03-01","is_lifetime":false,
             "warranty_duration_years":2,"warranty_duration_months":0,"warranty_duration_days":0,"purchase_price":899.5,"currency":"AUD",
             "vendor":"Harvey Norman","warranty_type":"Extended","model_number":"DW60","product_url":"https://example.com/dw",
             "notes":"Install date 3 March","serial_numbers":["S1","S2"],"tags":[{"id":1,"name":"Kitchen","color":"#fff"}],
             "invoice_path":"uploads/inv_1.pdf","product_photo_path":"uploads/photo.jpg","manual_path":null,"other_document_path":"",
             "invoice_url":"https://shop.example/inv","paperless_manual_id":12,"is_archived":true,
             "claims":[{"id":3,"claim_date":"2026-01-02","status":"In Progress","claim_number":"HN-1","description":"Leaks","resolution":null,"resolution_date":null,
               "documents":[{"id":1,"original_filename":"photo of leak.jpg","file_path":"uploads/claims/leak.jpg"}]}]});
        let x = map(o.as_object().unwrap(), "USD", &ctx());
        assert_eq!(x.name, "Dishwasher");
        assert_eq!(x.purchase_date, "2025-03-01");
        assert_eq!(x.years, 2);
        assert_eq!(x.expires_on, "");
        assert_eq!(x.expires(), Some(Date::new(2027, 3, 1).unwrap()));
        assert_eq!(x.price, Some(89_950));
        assert_eq!(x.currency, "AUD");
        assert_eq!(x.serials, ["S1", "S2"]);
        assert_eq!(x.tags, ["Kitchen"]);
        assert_eq!(
            (x.vendor.as_str(), x.model.as_str()),
            ("Harvey Norman", "DW60")
        );
        assert!(x.archived);
        assert_eq!(x.files.len(), 2);
        assert_eq!(x.files[0].file, "warracker:uploads/inv_1.pdf");
        assert_eq!(x.files[0].kind, RECEIPT);
        assert_eq!(x.files[0].mime, "application/pdf");
        assert_eq!(x.files[1].kind, PHOTO);
        assert_eq!(x.files[1].id, x.cover);
        assert!(x.notes.contains("Install date"));
        assert!(x.notes.contains("Invoice: https://shop.example/inv"));
        assert!(x.notes.contains("Paperless-ngx"));
        assert_eq!(x.claims.len(), 1);
        assert_eq!(x.claims[0].status, IN_PROGRESS);
        assert_eq!(x.claims[0].resolution, "");
        assert_eq!(x.claims[0].files[0].name, "photo of leak.jpg");
    }

    #[test]
    fn only_an_end_date() {
        let o = json!({"product_name":"Mower","purchase_date":"2026-01-01","expiration_date":"2028-06-30","purchase_price":null});
        let x = map(o.as_object().unwrap(), "AUD", &ctx());
        assert_eq!(x.expires_on, "2028-06-30");
        assert_eq!(x.price, None);
        assert_eq!(x.currency, "AUD");
    }

    #[test]
    fn asking_and_answers() {
        assert_eq!(base("warracker.lan/"), "https://warracker.lan");
        assert_eq!(base(" http://192.168.1.5:8005 "), "http://192.168.1.5:8005");
        assert_eq!(
            file_path("uploads/claims/photo of leak.jpg").unwrap(),
            "/api/secure-file/claims/photo%20of%20leak.jpg"
        );
        assert_eq!(file_path("../etc"), None);
        assert_eq!(file_path(""), None);
        assert_eq!(token(&json!({"token": "abc"})).unwrap(), "abc");
        assert_eq!(
            token(&json!({"message": "Locked out"})).unwrap_err(),
            "Locked out"
        );
        assert_eq!(
            refused("{}"),
            "Warracker didn't accept that name and password"
        );
        assert_eq!(claims_path(7), "/api/warranties/7/claims");
        let merged = merge(
            &[json!({"id": 1}), json!({"id": 2})],
            &[json!({"id": 2}), json!({"id": 3})],
        );
        assert_eq!(merged.len(), 3);
        assert_eq!(merged[2].get("is_archived"), Some(&json!(true)));
        assert_eq!(progress(3, 12), "Copying 3 of 12…");
    }
}
