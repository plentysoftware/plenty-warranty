//! Warracker's spreadsheet both ways (handover §9.4): written in Warracker's columns and order (so Warracker's Import
//! reads it) with Plenty Warranty's extras at the end, and any spreadsheet of warranties read, its columns matched by
//! name in many wordings (0.20.4's table). Warracker's column names are facts, not code.

use serde_json::Value;

use crate::csv;
use crate::dates;
use crate::json::{self as j};
use crate::money;
use crate::record::{Claim, Ctx, Warranty};
use crate::words::w;

/// Warracker's columns, in its order.
pub const COLUMNS: [&str; 16] = [
    "ProductName",
    "PurchaseDate",
    "WarrantyDurationYears",
    "WarrantyDurationMonths",
    "WarrantyDurationDays",
    "ExpirationDate",
    "IsLifetime",
    "PurchasePrice",
    "SerialNumber",
    "ProductURL",
    "Vendor",
    "Tags",
    "Notes",
    "Currency",
    "ModelNumber",
    "WarrantyType",
];

/// Plenty Warranty's own extras, after Warracker's (Warracker skips columns it doesn't know).
pub const EXTRA: [&str; 4] = ["Brand", "Category", "Archived", "Claims"];

/// A list in one cell: commas between, or JSON when one of them has a comma in it (as Warracker writes them).
pub fn list_cell(items: &[String]) -> String {
    if items.iter().any(|s| s.contains(',')) {
        Value::from(items.to_vec()).to_string()
    } else {
        items.join(",")
    }
}

/// A list cell read back.
pub fn parse_list(s: &str) -> Vec<String> {
    let t = s.trim();
    if t.starts_with('[') {
        if let Ok(Value::Array(a)) = serde_json::from_str::<Value>(t) {
            return a
                .iter()
                .map(|v| j::item_string(v).trim().to_string())
                .filter(|x| !x.is_empty())
                .collect();
        }
    }
    t.split(',')
        .map(|x| x.trim().to_string())
        .filter(|x| !x.is_empty())
        .collect()
}

fn yes(b: bool) -> String {
    if b { "TRUE" } else { "FALSE" }.into()
}

/// The spreadsheet out.
pub fn write(list: &[&Warranty]) -> String {
    let mut rows: Vec<Vec<String>> = vec![COLUMNS
        .iter()
        .chain(EXTRA.iter())
        .map(|s| s.to_string())
        .collect()];
    for x in list {
        let len = |n: i64| {
            if x.lifetime {
                String::new()
            } else {
                n.to_string()
            }
        };
        let claims = if x.claims.is_empty() {
            String::new()
        } else {
            Value::Array(
                x.claims
                    .iter()
                    .map(|c| {
                        let mut v = c.to_json(false);
                        if let Some(o) = v.as_object_mut() {
                            o.remove("files");
                            o.remove("updated");
                        }
                        v
                    })
                    .collect(),
            )
            .to_string()
        };
        rows.push(vec![
            x.name.clone(),
            x.purchase_date.clone(),
            len(x.years),
            len(x.months),
            len(x.days),
            x.expires().map(dates::iso).unwrap_or_default(),
            yes(x.lifetime),
            x.price.map(money::plain).unwrap_or_default(),
            list_cell(&x.serials),
            x.url.clone(),
            x.vendor.clone(),
            list_cell(&x.tags),
            x.notes.clone(),
            x.currency.clone(),
            x.model.clone(),
            x.kind.clone(),
            x.brand.clone(),
            x.category.clone(),
            yes(x.archived),
            claims,
        ]);
    }
    csv::write(&rows)
}

/// Each field's many names, the more exact first (0.20.4's table, in its order).
const NAMES: [(&str, &[&str]); 20] = [
    (
        "name",
        &[
            "productname",
            "product",
            "name",
            "item",
            "itemname",
            "title",
            "description",
            "thing",
        ],
    ),
    (
        "purchase",
        &[
            "purchasedate",
            "datepurchased",
            "purchased",
            "bought",
            "dateofpurchase",
            "date",
            "boughton",
            "purchaseddate",
        ],
    ),
    (
        "years",
        &[
            "warrantydurationyears",
            "years",
            "warrantyyears",
            "durationyears",
        ],
    ),
    (
        "months",
        &[
            "warrantydurationmonths",
            "months",
            "warrantymonths",
            "durationmonths",
            "warrantylength",
            "warrantyperiod",
            "warranty",
            "duration",
            "length",
        ],
    ),
    (
        "days",
        &[
            "warrantydurationdays",
            "days",
            "warrantydays",
            "durationdays",
        ],
    ),
    (
        "expires",
        &[
            "expirationdate",
            "expirydate",
            "expires",
            "expiry",
            "expiration",
            "warrantyexpires",
            "warrantyends",
            "enddate",
            "ends",
            "warrantyend",
            "validuntil",
        ],
    ),
    ("lifetime", &["islifetime", "lifetime", "lifetimewarranty"]),
    (
        "price",
        &["purchaseprice", "price", "cost", "amount", "paid", "value"],
    ),
    (
        "serials",
        &[
            "serialnumber",
            "serialnumbers",
            "serial",
            "serialno",
            "sn",
            "serials",
        ],
    ),
    ("url", &["producturl", "url", "link", "website"]),
    (
        "vendor",
        &[
            "vendor",
            "store",
            "retailer",
            "shop",
            "seller",
            "boughtfrom",
            "purchasedfrom",
            "merchant",
            "where",
        ],
    ),
    ("tags", &["tags", "labels"]),
    ("notes", &["notes", "note", "comments", "comment", "memo"]),
    ("currency", &["currency", "currencycode"]),
    (
        "model",
        &["modelnumber", "model", "modelno", "partnumber", "sku"],
    ),
    ("type", &["warrantytype", "type", "coverage", "covertype"]),
    ("brand", &["brand", "manufacturer", "make", "maker"]),
    ("category", &["category", "room", "group", "kind"]),
    ("archived", &["archived", "isarchived"]),
    ("claims", &["claims"]),
];

fn key(h: &str) -> String {
    h.to_lowercase()
        .chars()
        .filter(char::is_ascii_lowercase)
        .collect()
}

/// What reading a spreadsheet gave.
#[derive(Debug)]
pub struct Read {
    /// The warranties.
    pub warranties: Vec<Warranty>,
    /// Rows without a name, skipped.
    pub skipped: usize,
}

/// The first number in some words ("2 years" is 2, "1.5" is 1.5).
fn first_number(s: &str) -> f64 {
    let start = s.find(|c: char| c.is_ascii_digit());
    let Some(i) = start else { return 0.0 };
    let rest = s.get(i..).unwrap_or("");
    let mut end = rest
        .find(|c: char| !c.is_ascii_digit())
        .unwrap_or(rest.len());
    if rest.get(end..end + 1) == Some(".") {
        let after = rest.get(end + 1..).unwrap_or("");
        let more = after
            .find(|c: char| !c.is_ascii_digit())
            .unwrap_or(after.len());
        if more > 0 {
            end += 1 + more;
        }
    }
    rest.get(..end).and_then(|n| n.parse().ok()).unwrap_or(0.0)
}

fn has(s: &str, w: &str) -> bool {
    s.to_lowercase().contains(w)
}

/// Reads any spreadsheet of warranties; `currency` for rows that don't say; `month_first` from Format. Refuses with
/// plain words when it isn't a list of warranties.
pub fn read(text: &str, currency: &str, month_first: bool, ctx: &Ctx) -> Result<Read, String> {
    let rows = csv::read(text);
    let not = || w("wr_import_not_sheet");
    let Some(head) = rows.first() else {
        return Err(not());
    };
    if rows.len() < 2 {
        return Err(not());
    }
    let head: Vec<String> = head.iter().map(|h| key(h)).collect();
    let mut col: Vec<(&str, usize)> = Vec::new();
    for (field, names) in NAMES {
        for n in names {
            if let Some(i) = head.iter().position(|h| h == n) {
                if !col.iter().any(|(_, c)| *c == i) {
                    col.push((field, i));
                    break;
                }
            }
        }
    }
    if !col.iter().any(|(f, _)| *f == "name") {
        return Err(not());
    }
    let mut out = Vec::new();
    let mut skipped = 0;
    for r in rows.iter().skip(1).take(10_000) {
        let get = |f: &str| -> String {
            col.iter()
                .find(|(x, _)| *x == f)
                .and_then(|(_, i)| r.get(*i))
                .map(|s| {
                    let t = j::kotlin_trim(s);
                    t.strip_prefix('\'').unwrap_or(t).to_string()
                })
                .unwrap_or_default()
        };
        let name = get("name");
        if name.is_empty() {
            skipped += 1;
            continue;
        }
        let life_cell = get("lifetime").to_lowercase();
        let lifetime = ["true", "yes", "y", "1", "lifetime"].contains(&life_cell.as_str());
        let mut years = get("years").parse::<i64>().unwrap_or(0);
        let mut months = 0;
        let mut days = get("days").parse::<i64>().unwrap_or(0);
        let m = get("months");
        if !m.is_empty() {
            let n = first_number(&m);
            if has(&m, "year") || has(&m, "yr") {
                years += n as i64;
            } else if has(&m, "day") {
                days += n as i64;
            } else if has(&m, "week") {
                days += (n * 7.0) as i64;
            } else if has(&m, "life") {
            } else {
                months = n as i64;
            }
        }
        let claims_cell = get("claims");
        let claims: Vec<Claim> = if claims_cell.starts_with('[') {
            match serde_json::from_str::<Value>(&claims_cell) {
                Ok(Value::Array(a)) => a
                    .iter()
                    .filter_map(Value::as_object)
                    .map(|o| Claim::from_json(o, ctx))
                    .collect(),
                _ => Vec::new(),
            }
        } else {
            Vec::new()
        };
        let mut x = Warranty::new(&ctx.new_id(), ctx);
        x.name = j::take(&name, 300);
        x.purchase_date = dates::parse(&get("purchase"), month_first)
            .map(dates::iso)
            .unwrap_or_default();
        x.lifetime = lifetime || has(&m, "life");
        x.expires_on = if years == 0 && months == 0 && days == 0 {
            dates::parse(&get("expires"), month_first)
                .map(dates::iso)
                .unwrap_or_default()
        } else {
            String::new()
        };
        x.years = years.clamp(0, 100);
        x.months = months.clamp(0, 1200);
        x.days = days.clamp(0, 36_500);
        x.price = money::parse(&get("price"));
        let cur = money::code(&get("currency"));
        x.currency = if cur.is_empty() { currency.into() } else { cur };
        x.serials = parse_list(&get("serials")).into_iter().take(50).collect();
        let url = get("url");
        x.url = if url.starts_with("https://") || url.starts_with("http://") {
            url
        } else {
            String::new()
        };
        x.vendor = j::take(&get("vendor"), 200);
        x.tags = parse_list(&get("tags")).into_iter().take(50).collect();
        x.notes = j::take(&get("notes"), 50_000);
        x.model = j::take(&get("model"), 200);
        x.kind = j::take(&get("type"), 100);
        x.brand = j::take(&get("brand"), 200);
        x.category = j::take(&get("category"), 100);
        x.archived = ["true", "yes", "1"].contains(&get("archived").to_lowercase().as_str());
        x.claims = claims;
        out.push(x);
    }
    Ok(Read {
        warranties: out,
        skipped,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::record::APPROVED;
    use jiff::civil::Date;

    fn ctx() -> Ctx {
        Ctx::new(Date::new(2026, 12, 5).unwrap(), 0, 5)
    }

    // 0.20.4's SheetTest, as vectors
    #[test]
    fn warracker_round_trip() {
        let c = ctx();
        let mut d = Warranty::new("d", &c);
        d.name = "Drill".into();
        d.purchase_date = "2026-01-10".into();
        d.years = 2;
        d.price = Some(19_900);
        d.currency = "AUD".into();
        d.serials = vec!["A1".into(), "B,2".into()];
        d.vendor = "Bunnings".into();
        d.tags = vec!["tools".into()];
        d.notes = "Line one\nline two".into();
        d.model = "DHP".into();
        d.kind = "Manufacturer".into();
        d.brand = "Makita".into();
        d.category = "Tools".into();
        let mut k = Claim::new("k", &c);
        k.date = "2026-05-01".into();
        k.status = APPROVED.into();
        k.number = "77".into();
        d.claims.push(k);
        let mut p = Warranty::new("p", &c);
        p.name = "Cast iron pan".into();
        p.lifetime = true;
        p.purchase_date = "2024-06-01".into();
        p.archived = true;
        let out = write(&[&d, &p]);
        assert!(out.starts_with("ProductName,PurchaseDate,WarrantyDurationYears,"));
        assert!(out.contains("199.00"));
        assert!(out.contains(r#""[""A1"",""B,2""]""#));
        let back = read(&out, "USD", false, &c).unwrap().warranties;
        assert_eq!(back.len(), 2);
        let b = &back[0];
        assert_eq!(
            (b.name.as_str(), b.purchase_date.as_str(), b.years),
            ("Drill", "2026-01-10", 2)
        );
        assert_eq!(b.price, Some(19_900));
        assert_eq!(b.serials, ["A1", "B,2"]);
        assert_eq!(b.notes, "Line one\nline two");
        assert_eq!((b.brand.as_str(), b.category.as_str()), ("Makita", "Tools"));
        assert_eq!(b.claims.len(), 1);
        assert_eq!(b.claims[0].status, APPROVED);
        assert!(back[1].lifetime && back[1].archived);
    }

    #[test]
    fn a_hand_made_sheet() {
        let c = ctx();
        let text = "Item,Bought,Store,Warranty,Cost,Serial No\nTV,25/12/2025,JB Hi-Fi,2 years,\"$1,499.00\",ABC\nKettle,1/2/2026,Kmart,12 months,29,\n,2026-01-01,Kmart,,,\n";
        let r = read(text, "AUD", false, &c).unwrap();
        assert_eq!(r.warranties.len(), 2);
        assert_eq!(r.skipped, 1);
        let tv = &r.warranties[0];
        assert_eq!(tv.purchase_date, "2025-12-25");
        assert_eq!(tv.years, 2);
        assert_eq!(tv.vendor, "JB Hi-Fi");
        assert_eq!(tv.currency, "AUD");
        assert_eq!(tv.price, Some(149_900));
        assert_eq!(tv.serials, ["ABC"]);
        assert_eq!(r.warranties[1].months, 12);
        assert_eq!(
            r.warranties[1].expires(),
            Some(Date::new(2027, 2, 1).unwrap())
        );
    }

    #[test]
    fn an_end_date_only_and_weeks() {
        let c = ctx();
        let r = read("Name,Expiry Date\nBlender,2027-05-01\n", "AUD", false, &c).unwrap();
        assert_eq!(
            r.warranties[0].expires(),
            Some(Date::new(2027, 5, 1).unwrap())
        );
        let r = read(
            "Name;Warranty\nMat;6 weeks\nPan;Lifetime\n",
            "AUD",
            false,
            &c,
        )
        .unwrap();
        assert_eq!(r.warranties[0].days, 42);
        assert!(r.warranties[1].lifetime);
    }

    #[test]
    fn not_a_list_of_warranties() {
        let c = ctx();
        assert_eq!(
            read("colour,size\nred,big\n", "AUD", false, &c).unwrap_err(),
            "That spreadsheet doesn't look like a list of warranties (it needs a column of names, like ProductName or Item)"
        );
        assert!(read("Name\n", "AUD", false, &c).is_err());
    }
}
