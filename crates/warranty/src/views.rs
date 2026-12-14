//! What each screen lists, in which order, and the words on each row (handover §5, §6.4, §6.6): the warranty list
//! with its chips, search, orders and groups; a warranty's card and foot line; the claims list; the receipts and
//! files, with receipts on their own; the receipt tiles' lines; the "Which warranty?" picker; the widget's rows and
//! the icon shortcuts. No drawing: the app hands these to `plenty-ui`.

use jiff::civil::Date;

use crate::dates;
use crate::money;
use crate::record::{Attachment, Claim, Receipt, Status, Warranty, RECEIPT};
use crate::say;
use crate::words::{count, fill, w};

/// Whether a warranty shows under a chip (0.20.4's `filtered`).
pub fn in_chip(x: &Warranty, chip: &str, today: Date, soon: i64) -> bool {
    let s = x.status(today, soon);
    match chip {
        "archived" => x.archived,
        "active" => !x.archived && matches!(s, Status::Active | Status::Soon | Status::Lifetime),
        "soon" => !x.archived && s == Status::Soon,
        "ended" => !x.archived && s == Status::Expired,
        "lifetime" => !x.archived && s == Status::Lifetime,
        "household" => !x.archived && (x.place.is_household() || !x.is_mine()),
        _ => !x.archived,
    }
}

/// A chip's words.
pub fn chip_name(chip: &str) -> String {
    w(match chip {
        "active" => "wr_chip_active",
        "soon" => "wr_chip_soon",
        "ended" => "wr_chip_ended",
        "lifetime" => "wr_chip_lifetime",
        "household" => "wr_chip_household",
        "archived" => "wr_chip_archived",
        // the Claims chips (CLAIM_CHIPS)
        "open" => "wr_chip_open",
        "closed" => "wr_chip_closed",
        _ => "wr_chip_all",
    })
}

/// A Receipts chip's words ([`FILE_CHIPS`]): Receipts · Photos · Manuals · All files.
pub fn file_chip_name(chip: &str) -> String {
    w(match chip {
        "receipt" => "wr_chip_receipts",
        "photo" => "wr_chip_photos",
        "manual" => "wr_chip_manuals",
        _ => "wr_chip_all_files",
    })
}

/// An order's words.
pub fn sort_name(sort: &str) -> String {
    w(match sort {
        "name" => "wr_sort_name",
        "bought" => "wr_sort_bought",
        "added" => "wr_sort_added",
        "price" => "wr_sort_price",
        _ => "wr_sort_ends",
    })
}

/// Sorted in an order (0.20.4's): ending soonest first puts the ones still covered first (soonest first), then the
/// ended (latest first), then for life, then no date; then A to Z.
pub fn sorted<'a>(mut list: Vec<&'a Warranty>, sort: &str, today: Date) -> Vec<&'a Warranty> {
    match sort {
        "name" => list.sort_by_key(|x| x.name.to_lowercase()),
        "bought" => list.sort_by_key(|x| std::cmp::Reverse(x.purchase_date.clone())),
        "added" => list.sort_by_key(|x| std::cmp::Reverse(x.created)),
        "price" => list.sort_by_key(|x| std::cmp::Reverse(x.price.unwrap_or(-1))),
        _ => list.sort_by_key(|x| {
            let d = x.days_left(today);
            let group = if x.lifetime {
                2
            } else {
                match d {
                    None => 3,
                    Some(d) if d < 0 => 1,
                    Some(_) => 0,
                }
            };
            (group, d.unwrap_or(0).abs(), x.name.to_lowercase())
        }),
    }
    list
}

/// A part of the warranty list, under its heading ("" for none).
#[derive(Debug, PartialEq)]
pub struct Group<'a> {
    /// The heading.
    pub heading: String,
    /// The warranties.
    pub items: Vec<&'a Warranty>,
}

/// What the warranty list shows.
#[derive(Debug, PartialEq)]
pub enum List<'a> {
    /// No warranties at all: "No warranties yet", Add a warranty, Import and export.
    Empty,
    /// None under this chip and search: "Nothing matches".
    NoMatch,
    /// The groups (one with no heading unless it's All, no search, ending soonest first).
    Groups(Vec<Group<'a>>),
}

/// The Warranties page.
pub fn warranty_list<'a>(
    all: &'a [Warranty],
    chip: &str,
    query: &str,
    sort: &str,
    today: Date,
    soon: i64,
) -> List<'a> {
    if all.is_empty() {
        return List::Empty;
    }
    let shown: Vec<&Warranty> = all
        .iter()
        .filter(|x| in_chip(x, chip, today, soon) && x.matches(query))
        .collect();
    if shown.is_empty() {
        return List::NoMatch;
    }
    let list = sorted(shown, sort, today);
    if chip == "all" && query.trim().is_empty() && sort == "ends" {
        let of = |s: Status| -> Vec<&Warranty> {
            list.iter()
                .copied()
                .filter(|x| x.status(today, soon) == s)
                .collect()
        };
        let ending = of(Status::Soon);
        let ended = of(Status::Expired);
        let rest: Vec<&Warranty> = list
            .iter()
            .copied()
            .filter(|x| !matches!(x.status(today, soon), Status::Soon | Status::Expired))
            .collect();
        let groups = [
            ("wr_heading_soon", ending),
            ("wr_heading_covered", rest),
            ("wr_heading_ended", ended),
        ]
        .into_iter()
        .filter(|(_, v)| !v.is_empty())
        .map(|(h, items)| Group {
            heading: w(h),
            items,
        })
        .collect();
        return List::Groups(groups);
    }
    List::Groups(vec![Group {
        heading: String::new(),
        items: list,
    }])
}

/// "5 warranties" (archived ones not counted).
pub fn warranty_count(all: &[Warranty]) -> String {
    let n = all.iter().filter(|x| !x.archived).count();
    count("wr_count", i64::try_from(n).unwrap_or(0))
}

/// Whose it is, in a few words: "Household", "Sarah's", or "" for your own private one.
pub fn whose(x: &Warranty) -> String {
    if x.is_mine() {
        if x.place.is_household() {
            w("wr_household")
        } else {
            String::new()
        }
    } else if x.place.owner == w("wr_household") || x.place.owner_id == "household" {
        w("wr_household")
    } else {
        fill("wr_whose", &[&x.place.owner])
    }
}

/// A card on the warranty list.
#[derive(Debug, Clone, PartialEq)]
pub struct Card {
    /// The name (or "Untitled").
    pub name: String,
    /// Brand and model, or the shop.
    pub sub: String,
    /// How long is left.
    pub left: String,
    /// Its status (for the colour).
    pub status: Status,
    /// Whose and open claims, after the time left.
    pub extra: Vec<String>,
    /// The picture's file, if it has one.
    pub picture: Option<String>,
    /// Archived (an "Archived" pill).
    pub archived: bool,
    /// What a screen reader says.
    pub spoken: String,
}

/// Brand and model together, or the shop.
pub fn brand_model(x: &Warranty) -> String {
    let bm = [x.brand.as_str(), x.model.as_str()]
        .iter()
        .filter(|s| !s.is_empty())
        .copied()
        .collect::<Vec<_>>()
        .join(" ");
    if bm.is_empty() {
        x.vendor.clone()
    } else {
        bm
    }
}

/// A warranty's card.
pub fn card(x: &Warranty, today: Date, soon: i64) -> Card {
    let status = x.status(today, soon);
    let left = say::left(x, today);
    let mut extra = Vec::new();
    let who = whose(x);
    if !who.is_empty() {
        extra.push(who);
    }
    let open = x.open_claims();
    if open > 0 {
        extra.push(count("wr_open_claims", i64::try_from(open).unwrap_or(0)));
    }
    let name = say::name_of(x);
    let sub = brand_model(x);
    let mut spoken: Vec<String> = vec![name.clone()];
    if !sub.is_empty() {
        spoken.push(sub.clone());
    }
    spoken.push(say::status(status));
    spoken.push(left.clone());
    spoken.extend(extra.iter().cloned());
    if x.archived {
        spoken.push(w("wr_archived"));
    }
    Card {
        name,
        sub,
        left,
        status,
        extra,
        picture: x.photo().map(|a| a.id.clone()),
        archived: x.archived,
        spoken: spoken.join(", "),
    }
}

/// Where it's kept, for a warranty's foot line: "On your account", "Household", "This phone only", "Sarah's".
pub fn kept(x: &Warranty, joined: bool) -> String {
    if x.place.phone_only {
        w("wr_phone_only")
    } else if !x.is_mine() || x.place.is_household() {
        whose(x)
    } else if joined {
        w("wr_place_account")
    } else {
        w("wr_on_this_phone")
    }
}

/// A warranty's foot line: where it's kept · "Added 3 November 2025".
pub fn foot(x: &Warranty, joined: bool, offset_minutes: i64) -> String {
    let added = jiff::Timestamp::from_millisecond(x.created)
        .ok()
        .and_then(|t| {
            t.checked_add(jiff::SignedDuration::from_mins(offset_minutes))
                .ok()
        })
        .map(|t| t.to_zoned(jiff::tz::TimeZone::UTC).date());
    let mut parts = vec![kept(x, joined)];
    if let Some(d) = added {
        parts.push(fill("wr_added_on", &[&dates::long(d)]));
    }
    parts.join(" · ")
}

/// The line under a warranty's name in its top bar: whose it is, "· view only" when so.
pub fn top_line(x: &Warranty) -> String {
    let who = whose(x);
    if x.place.view_only {
        if who.is_empty() {
            w("wr_view_only")
        } else {
            fill("wr_whose_view_only", &[&who])
        }
    } else {
        who
    }
}

/// One row of a warranty's details (only the ones filled in show).
pub fn details(x: &Warranty, home: &str, marks: bool) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let mut add = |k: &str, v: String| {
        if !v.is_empty() {
            out.push((w(k), v));
        }
    };
    add(
        "wr_f_bought",
        dates::parse(&x.purchase_date, false)
            .map(dates::long)
            .unwrap_or_default(),
    );
    add("wr_f_store", x.vendor.clone());
    add(
        "wr_f_price",
        x.price
            .map(|p| money::show(p, &x.currency, home, marks))
            .unwrap_or_default(),
    );
    let length = say::length(x);
    let length = match (length.is_empty(), x.kind.is_empty()) {
        (false, false) => format!("{length} · {}", x.kind),
        (true, false) => x.kind.clone(),
        _ => length,
    };
    add("wr_f_length", length);
    add("wr_f_category", x.category.clone());
    add("wr_f_serials", x.serials.join(", "));
    add("wr_f_tags", x.tags.join(", "));
    add("wr_f_url", x.url.clone());
    add("wr_f_notes", x.notes.clone());
    out
}

/// The claims page's chips.
pub const CLAIM_CHIPS: [&str; 3] = ["open", "closed", "all"];

/// A row on the claims page.
#[derive(Debug, Clone, PartialEq)]
pub struct ClaimRow<'a> {
    /// The warranty.
    pub warranty: &'a Warranty,
    /// The claim.
    pub claim: &'a Claim,
    /// Date · case number · the first line of what's wrong.
    pub line: String,
    /// "Chase it up 3 December" on an open claim with a chase-up day.
    pub chase: String,
}

/// The claims page: open ones first, then closed, newest first; searched in the warranty's name, the number and
/// the words.
pub fn claim_rows<'a>(all: &'a [Warranty], chip: &str, query: &str) -> Vec<ClaimRow<'a>> {
    let q: Vec<String> = query.split_whitespace().map(str::to_lowercase).collect();
    let mut rows: Vec<ClaimRow<'a>> = all
        .iter()
        .flat_map(|x| x.claims.iter().map(move |c| (x, c)))
        .filter(|(_, c)| match chip {
            "open" => c.is_open(),
            "closed" => !c.is_open(),
            _ => true,
        })
        .filter(|(x, c)| {
            let hay = format!("{}\n{}\n{}", x.name, c.number, c.description).to_lowercase();
            q.iter().all(|w| hay.contains(w.as_str()))
        })
        .map(|(x, c)| ClaimRow {
            warranty: x,
            claim: c,
            line: claim_line(c),
            chase: chase_line(c),
        })
        .collect();
    rows.sort_by(|a, b| {
        (!a.claim.is_open(), std::cmp::Reverse(&a.claim.date))
            .cmp(&(!b.claim.is_open(), std::cmp::Reverse(&b.claim.date)))
    });
    rows
}

/// "19 Nov 2026 · RY-55821 · Stopped spinning".
pub fn claim_line(c: &Claim) -> String {
    let mut parts = Vec::new();
    if let Some(d) = dates::parse(&c.date, false) {
        parts.push(dates::short(d));
    }
    if !c.number.is_empty() {
        parts.push(c.number.clone());
    }
    let first: String = c.first_line().chars().take(80).collect();
    if !first.is_empty() {
        parts.push(first);
    }
    parts.join(" · ")
}

/// "Chase it up 3 December", or "".
pub fn chase_line(c: &Claim) -> String {
    match dates::parse(&c.follow_up, false) {
        Some(d) if c.is_open() => fill("wr_chase_up_on", &[&dates::day_month(d)]),
        _ => String::new(),
    }
}

/// "1 open claim".
pub fn open_claim_count(all: &[Warranty]) -> String {
    let n: usize = all.iter().map(Warranty::open_claims).sum();
    count("wr_open_claims", i64::try_from(n).unwrap_or(0))
}

/// The receipts page's chips (the file kinds), default Receipts.
pub const FILE_CHIPS: [&str; 4] = ["receipt", "photo", "manual", "all"];

/// Where a file is.
#[derive(Debug, Clone, PartialEq)]
pub enum FileHome<'a> {
    /// On a warranty.
    Warranty(&'a Warranty),
    /// On a claim of a warranty.
    Claim(&'a Warranty, &'a Claim),
    /// A receipt on its own.
    Own(&'a Receipt),
}

/// A receipt tile (handover §6.4): shared with Budget through `plenty-ui`, the lines from here.
#[derive(Debug, Clone, PartialEq)]
pub struct Tile<'a> {
    /// The file.
    pub file: &'a Attachment,
    /// Where it is.
    pub home: FileHome<'a>,
    /// Line 1, bold: the warranty's name, or the shop for one on its own.
    pub title: String,
    /// Line 2: shop · date · price (or "Claim · RY-55821 · 19 Nov 2026"), or the file's name with nothing known.
    pub line: String,
    /// The small kind badge ("Receipt"…).
    pub badge: String,
    /// What a screen reader says.
    pub spoken: String,
}

fn shop_date_price(
    shop: &str,
    date: &str,
    price: Option<i64>,
    currency: &str,
    home: &str,
    marks: bool,
    long: bool,
) -> Vec<String> {
    let mut parts = Vec::new();
    if !shop.is_empty() {
        parts.push(shop.to_string());
    }
    if let Some(d) = dates::parse(date, false) {
        parts.push(if long {
            dates::long(d)
        } else {
            dates::short(d)
        });
    }
    if let Some(p) = price {
        parts.push(money::show(p, currency, home, marks));
    }
    parts
}

/// A tile for a file.
pub fn tile<'a>(
    file: &'a Attachment,
    home: FileHome<'a>,
    money_home: &str,
    marks: bool,
) -> Tile<'a> {
    let (title, short, long) = match &home {
        FileHome::Warranty(x) => (
            say::name_of(x),
            shop_date_price(
                &x.vendor,
                &x.purchase_date,
                x.price,
                &x.currency,
                money_home,
                marks,
                false,
            ),
            shop_date_price(
                &x.vendor,
                &x.purchase_date,
                x.price,
                &x.currency,
                money_home,
                marks,
                true,
            ),
        ),
        FileHome::Claim(x, c) => {
            let mut s = vec![w("wr_claim")];
            let mut l = vec![w("wr_claim")];
            if !c.number.is_empty() {
                s.push(c.number.clone());
                l.push(c.number.clone());
            }
            if let Some(d) = dates::parse(&c.date, false) {
                s.push(dates::short(d));
                l.push(dates::long(d));
            }
            (say::name_of(x), s, l)
        }
        // with no shop known, the file's own name, so two receipts on their own can be told apart (the Pixel
        // check, 15 Dec 2026: every one said "Receipt", the same as its badge)
        FileHome::Own(r) => (
            if !r.shop.is_empty() {
                r.shop.clone()
            } else if !file.name.trim().is_empty() {
                file.name.clone()
            } else {
                w("wr_receipt_title_default")
            },
            shop_date_price("", &r.date, r.price, &r.currency, money_home, marks, false),
            shop_date_price("", &r.date, r.price, &r.currency, money_home, marks, true),
        ),
    };
    let line = if short.is_empty() {
        file.name.clone()
    } else {
        short.join(" · ")
    };
    let badge = say::file_kind(&file.kind);
    let mut spoken = vec![badge.clone(), title.clone()];
    if long.is_empty() {
        spoken.push(file.name.clone());
    } else {
        spoken.extend(long);
    }
    Tile {
        file,
        home,
        title,
        line,
        badge,
        spoken: spoken.join(", "),
    }
}

/// The receipts page: receipts on their own (only on the Receipts and All files chips, newest first), then files
/// on warranties and claims (newest bought first).
pub fn receipt_tiles<'a>(
    all: &'a [Warranty],
    own: &'a [Receipt],
    chip: &str,
    query: &str,
    money_home: &str,
    marks: bool,
) -> (Vec<Tile<'a>>, Vec<Tile<'a>>) {
    let q = query.trim().to_lowercase();
    let kind_ok = |a: &Attachment| chip == "all" || a.kind == chip;
    let mut alone: Vec<&Receipt> = if chip == RECEIPT || chip == "all" {
        own.iter().filter(|r| r.matches(&q)).collect()
    } else {
        Vec::new()
    };
    alone.sort_by(|a, b| (&b.date, b.created).cmp(&(&a.date, a.created)));
    let alone = alone
        .into_iter()
        .map(|r| tile(&r.file, FileHome::Own(r), money_home, marks))
        .collect();
    let mut on: Vec<(&Warranty, Tile<'a>)> = Vec::new();
    for x in all {
        let x_hit = x.matches(&q);
        for a in x.files.iter().filter(|a| kind_ok(a)) {
            if x_hit || a.name.to_lowercase().contains(&q) {
                on.push((x, tile(a, FileHome::Warranty(x), money_home, marks)));
            }
        }
        for c in &x.claims {
            for a in c.files.iter().filter(|a| kind_ok(a)) {
                if x_hit || a.name.to_lowercase().contains(&q) {
                    on.push((x, tile(a, FileHome::Claim(x, c), money_home, marks)));
                }
            }
        }
    }
    on.sort_by(|a, b| b.0.purchase_date.cmp(&a.0.purchase_date));
    (alone, on.into_iter().map(|(_, t)| t).collect())
}

/// "9 files": every file shown on the receipts page under All files.
pub fn file_count(all: &[Warranty], own: &[Receipt]) -> String {
    let n = all.iter().map(|x| x.all_files().count()).sum::<usize>() + own.len();
    count("wr_files", i64::try_from(n).unwrap_or(0))
}

/// The "Which warranty?" picker's warranties: ones you can change and haven't archived, newest changed first.
pub fn pick_warranties(all: &[Warranty]) -> Vec<&Warranty> {
    let mut v: Vec<&Warranty> = all
        .iter()
        .filter(|x| !x.place.view_only && !x.archived)
        .collect();
    v.sort_by_key(|x| std::cmp::Reverse(x.updated));
    v
}

/// "A claim on which warranty?": every warranty you can change, A to Z.
pub fn claim_warranties(all: &[Warranty]) -> Vec<&Warranty> {
    let mut v: Vec<&Warranty> = all.iter().filter(|x| !x.place.view_only).collect();
    v.sort_by_key(|x| x.name.to_lowercase());
    v
}

/// A row on the Ending soon widget.
#[derive(Debug, Clone, PartialEq)]
pub struct WidgetRow {
    /// The warranty.
    pub id: String,
    /// Its name.
    pub name: String,
    /// "Ends in 15 days".
    pub left: String,
    /// The status colour.
    pub colour: u32,
}

/// The widget's rows: up to `rows` warranties not archived and not ended, with an end date, ending soonest first.
pub fn widget_rows(all: &[Warranty], today: Date, soon: i64, rows: usize) -> Vec<WidgetRow> {
    let mut v: Vec<(&Warranty, i64)> = all
        .iter()
        .filter(|x| !x.archived)
        .filter_map(|x| x.days_left(today).filter(|d| *d >= 0).map(|d| (x, d)))
        .collect();
    v.sort_by_key(|(x, d)| (*d, x.name.to_lowercase()));
    v.into_iter()
        .take(rows.min(6))
        .map(|(x, _)| WidgetRow {
            id: x.id.clone(),
            name: say::name_of(x),
            left: say::left(x, today),
            colour: x.status(today, soon).colour(),
        })
        .collect()
}

/// An icon shortcut: its fixed id, its words, where it opens.
pub const SHORTCUTS: [(&str, &str, &str); 3] = [
    ("add", "wr_warranty_shortcut", "add"),
    ("receipt", "wr_receipt_shortcut", "scan"),
    ("find", "wr_find_shortcut", "find"),
];

/// What selecting offers, by list (handover §4 #10): Warranties: Archive, Share, Delete; Claims: Delete; Receipts
/// and files: Share, Put on a warranty (only receipts on their own), Remove.
pub fn selection_actions(list: &str, any_own: bool) -> Vec<String> {
    let keys: Vec<&str> = match list {
        "warranties" => vec!["wr_archive", "wr_share", "wr_delete"],
        "claims" => vec!["wr_delete"],
        _ if any_own => vec!["wr_share", "wr_put_on_warranty", "wr_remove"],
        _ => vec!["wr_share", "wr_remove"],
    };
    keys.into_iter().map(w).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::record::{Ctx, IN_PROGRESS, RESOLVED};

    fn today() -> Date {
        Date::new(2026, 12, 5).unwrap()
    }
    fn ctx() -> Ctx {
        Ctx::new(today(), 1_762_128_000_000, 9)
    }
    fn wr(id: &str, name: &str, ends: &str) -> Warranty {
        let mut x = Warranty::new(id, &ctx());
        x.name = name.into();
        x.expires_on = ends.into();
        x
    }

    fn sample() -> Vec<Warranty> {
        let mut life = wr("l", "Cast iron pan", "");
        life.lifetime = true;
        let mut arch = wr("z", "Old kettle", "2027-01-01");
        arch.archived = true;
        vec![
            wr("a", "Washing machine", "2026-12-20"),
            wr("b", "Laptop", "2028-01-01"),
            wr("c", "Drill", "2025-07-01"),
            life,
            wr("n", "Toaster", ""),
            arch,
        ]
    }

    fn names(v: &[&Warranty]) -> Vec<String> {
        v.iter().map(|x| x.name.clone()).collect()
    }

    #[test]
    fn grouped_on_all_ending_soonest_first() {
        let all = sample();
        let List::Groups(g) = warranty_list(&all, "all", "", "ends", today(), 30) else {
            panic!()
        };
        assert_eq!(
            g.iter().map(|x| x.heading.as_str()).collect::<Vec<_>>(),
            ["Ending soon", "Covered", "Ended"]
        );
        assert_eq!(names(&g[0].items), ["Washing machine"]);
        assert_eq!(names(&g[1].items), ["Laptop", "Cast iron pan", "Toaster"]);
        assert_eq!(names(&g[2].items), ["Drill"]);
        assert_eq!(warranty_count(&all), "5 warranties");
    }

    #[test]
    fn chips_search_and_orders() {
        let all = sample();
        let one =
            |chip: &str, q: &str, sort: &str| match warranty_list(&all, chip, q, sort, today(), 30)
            {
                List::Groups(g) => g
                    .into_iter()
                    .flat_map(|g| g.items)
                    .map(|x| x.name.clone())
                    .collect::<Vec<_>>(),
                List::NoMatch => vec!["no match".into()],
                List::Empty => vec![],
            };
        assert_eq!(one("archived", "", "ends"), ["Old kettle"]);
        assert_eq!(
            one("active", "", "name"),
            ["Cast iron pan", "Laptop", "Washing machine"]
        );
        assert_eq!(one("lifetime", "", "ends"), ["Cast iron pan"]);
        assert_eq!(one("all", "lap", "ends"), ["Laptop"]);
        assert_eq!(one("all", "nothing", "ends"), ["no match"]);
        assert_eq!(
            warranty_list(&[], "all", "", "ends", today(), 30),
            List::Empty
        );
    }

    #[test]
    fn cards_and_lines() {
        let c = ctx();
        let mut x = wr("a", "Washing machine", "2026-12-20");
        x.brand = "LG".into();
        x.model = "WV9".into();
        x.place.owner = "Sarah".into();
        x.place.view_only = true;
        let mut k = Claim::new("k", &c);
        k.status = IN_PROGRESS.into();
        x.claims.push(k);
        let card = card(&x, today(), 30);
        assert_eq!(card.sub, "LG WV9");
        assert_eq!(card.left, "Ends in 15 days");
        assert_eq!(card.extra, ["Sarah's", "1 open claim"]);
        assert_eq!(
            card.spoken,
            "Washing machine, LG WV9, Ending soon, Ends in 15 days, Sarah's, 1 open claim"
        );
        assert_eq!(top_line(&x), "Sarah's · view only");
        let mut mine = wr("m", "Fridge", "");
        assert_eq!(kept(&mine, true), "On your account");
        mine.place.share = "household".into();
        assert_eq!(kept(&mine, true), "Household");
        mine.place.phone_only = true;
        assert_eq!(kept(&mine, true), "This phone only");
        assert_eq!(
            foot(&wr("q", "Q", ""), true, 600),
            "On your account · Added 3 November 2025"
        );
    }

    #[test]
    fn details_only_what_is_filled_in() {
        let mut x = wr("a", "Washing machine", "");
        x.purchase_date = "2025-12-24".into();
        x.vendor = "The Good Guys".into();
        x.price = Some(114_900);
        x.years = 1;
        x.kind = "Manufacturer".into();
        let d = details(&x, "AUD", true);
        assert_eq!(d[0], ("Bought".into(), "24 December 2025".into()));
        assert_eq!(d[2], ("Price".into(), "$1,149.00".into()));
        assert_eq!(d[3], ("Warranty".into(), "1 year · Manufacturer".into()));
        assert_eq!(d.len(), 4);
    }

    #[test]
    fn claims_page() {
        let c = ctx();
        let mut x = wr("a", "Cordless drill kit", "");
        let mut open = Claim::new("o", &c);
        open.date = "2026-11-19".into();
        open.number = "RY-55821".into();
        open.description = "Stops after a minute\nmore".into();
        open.follow_up = "2026-12-03".into();
        let mut done = Claim::new("d", &c);
        done.date = "2026-12-01".into();
        done.status = RESOLVED.into();
        x.claims = vec![done, open];
        let all = [x];
        let rows = claim_rows(&all, "all", "");
        assert_eq!(rows[0].claim.id, "o");
        assert_eq!(
            rows[0].line,
            "19 Nov 2026 · RY-55821 · Stops after a minute"
        );
        assert_eq!(rows[0].chase, "Chase it up 3 December");
        assert_eq!(rows[1].chase, "");
        assert_eq!(claim_rows(&all, "open", "").len(), 1);
        assert_eq!(claim_rows(&all, "all", "ry-558").len(), 1);
        assert_eq!(claim_rows(&all, "all", "drill").len(), 2);
        assert_eq!(open_claim_count(&all), "1 open claim");
    }

    #[test]
    fn receipt_tiles_and_their_lines() {
        let c = ctx();
        let mut x = wr("a", "Washing machine", "");
        x.vendor = "The Good Guys".into();
        x.purchase_date = "2025-12-24".into();
        x.price = Some(114_900);
        x.files.push(Attachment::new(
            "f1",
            "receipt.pdf",
            RECEIPT,
            "application/pdf",
            1,
        ));
        x.files.push(Attachment::new(
            "f2",
            "manual.pdf",
            "manual",
            "application/pdf",
            1,
        ));
        let mut k = Claim::new("k", &c);
        k.number = "RY-55821".into();
        k.date = "2026-11-19".into();
        k.files.push(Attachment::new(
            "f3",
            "leak.jpg",
            "receipt",
            "image/jpeg",
            1,
        ));
        x.claims.push(k);
        let mut r = Receipt::new(
            "r",
            Attachment::new("f4", "scan.pdf", RECEIPT, "application/pdf", 1),
            Date::new(2026, 12, 1).unwrap(),
            &c,
        );
        r.shop = "Bunnings".into();
        let all = [x];
        let own = [r];
        let (alone, on) = receipt_tiles(&all, &own, "receipt", "", "AUD", true);
        assert_eq!(alone.len(), 1);
        assert_eq!(alone[0].title, "Bunnings");
        assert_eq!(alone[0].line, "1 Dec 2026");
        assert_eq!(on.len(), 2);
        assert_eq!(on[0].line, "The Good Guys · 24 Dec 2025 · $1,149.00");
        assert_eq!(
            on[0].spoken,
            "Receipt, Washing machine, The Good Guys, 24 December 2025, $1,149.00"
        );
        assert_eq!(on[1].line, "Claim · RY-55821 · 19 Nov 2026");
        let (alone2, on2) = receipt_tiles(&all, &own, "manual", "", "AUD", true);
        assert!(alone2.is_empty());
        assert_eq!(on2.len(), 1);
        let (_, none) = receipt_tiles(&all, &own, "all", "leak", "AUD", true);
        assert_eq!(none.len(), 1);
        assert_eq!(file_count(&all, &own), "4 files");
        let bare = Warranty::new("b", &c);
        let f = Attachment::new("x", "thing.pdf", RECEIPT, "application/pdf", 1);
        assert_eq!(
            tile(&f, FileHome::Warranty(&bare), "AUD", true).line,
            "thing.pdf"
        );
        // a receipt on its own with no shop: its file's name, not "Receipt" again
        let mut plain = own[0].clone();
        plain.shop.clear();
        assert_eq!(
            tile(&plain.file, FileHome::Own(&plain), "AUD", true).title,
            "scan.pdf"
        );
    }

    #[test]
    fn every_chip_has_its_own_words() {
        assert_eq!(
            CLAIM_CHIPS.iter().map(|c| chip_name(c)).collect::<Vec<_>>(),
            ["Open", "Closed", "All"]
        );
        assert_eq!(
            FILE_CHIPS
                .iter()
                .map(|c| file_chip_name(c))
                .collect::<Vec<_>>(),
            ["Receipts", "Photos", "Manuals", "All files"]
        );
        assert_eq!(chip_name("soon"), "Ending soon");
    }

    #[test]
    fn widget_and_pickers() {
        let all = sample();
        let rows = widget_rows(&all, today(), 30, 3);
        assert_eq!(
            rows.iter().map(|r| r.name.as_str()).collect::<Vec<_>>(),
            ["Washing machine", "Laptop"]
        );
        assert_eq!(rows[0].left, "Ends in 15 days");
        assert_eq!(rows[0].colour, Status::Soon.colour());
        assert_eq!(pick_warranties(&all).len(), 5);
        assert_eq!(claim_warranties(&all)[0].name, "Cast iron pan");
        assert_eq!(
            selection_actions("receipts", true),
            ["Share", "Put it on a warranty", "Remove"]
        );
        assert_eq!(SHORTCUTS.map(|s| s.0), ["add", "receipt", "find"]);
    }
}
