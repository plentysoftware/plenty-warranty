//! Add a warranty and Change warranty (handover §5.3) with Find my product and the pinned Save, a claim (§5.5, with
//! its chase-up day and Add to calendar, §6.7), a receipt's details (§6.3) and From a Warracker server (§4 #12).
//! Leaving a form with changes asks "Save your changes?" (Standard §6.4).

use std::cell::RefCell;
use std::net::{IpAddr, ToSocketAddrs};
use std::rc::Rc;

use slint::{ComponentHandle, ModelRc, VecModel};
use warranty::find::{self, Net};
use warranty::record::{Attachment, Claim, Receipt, Warranty, STATUSES};
use warranty_logic::phone::{ctx, jobs};
use warranty_logic::{act, fill, w};

use crate::{
    ask_date, choose, confirm, menu, on, say, say_undo, show_day, strings, AppPhone, Ui, Undo,
    WFile, WarrantyWindow,
};

/// The form in hand.
pub(crate) struct FormSt {
    /// The warranty as the form has it.
    pub(crate) x: Warranty,
    /// As it was when the form opened.
    pub(crate) was: Warranty,
    /// Change warranty (not Add).
    pub(crate) editing: bool,
    /// The person chose a length themselves.
    pub(crate) length_touched: bool,
}

/// The claim in hand.
pub(crate) struct ClaimSt {
    pub(crate) wid: String,
    pub(crate) claim: Claim,
    pub(crate) was: Claim,
    pub(crate) new: bool,
    pub(crate) view_only: bool,
    /// Opened from the Claims tab (not a warranty): Back and Save go back there.
    pub(crate) from_list: bool,
}

/// The receipt's details in hand.
pub(crate) struct ReceiptSt {
    pub(crate) r: Receipt,
    pub(crate) was: Receipt,
}

/// The phone's network, as Find my product's safety rules ask of it.
pub(crate) struct AppNet;

fn home_ip(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(a) => {
            a.is_private()
                || a.is_loopback()
                || a.is_link_local()
                || a.is_unspecified()
                || a.is_multicast()
                || a.is_broadcast()
                || a.octets().first() == Some(&100)
                    && a.octets().get(1).is_some_and(|b| (64..128).contains(b))
        }
        IpAddr::V6(a) => {
            let seg = a.segments();
            let first = seg.first().copied().unwrap_or(0);
            a.is_loopback()
                || a.is_unspecified()
                || a.is_multicast()
                || (first & 0xfe00) == 0xfc00
                || (first & 0xffc0) == 0xfe80
                || a.to_ipv4_mapped().is_some_and(|v4| home_ip(IpAddr::V4(v4)))
        }
    }
}

impl Net for AppNet {
    fn is_local(&self, host: &str) -> bool {
        let h = host.trim_matches(['[', ']']).to_lowercase();
        h == "localhost"
            || h.ends_with(".local")
            || h.ends_with(".lan")
            || h.ends_with(".home.arpa")
            || h.ends_with(".internal")
            || !h.contains('.') && h.parse::<IpAddr>().is_err()
            || h.parse::<IpAddr>().is_ok_and(home_ip)
    }
    fn is_local_ip(&self, ip: IpAddr) -> bool {
        home_ip(ip)
    }
    fn resolve(&self, host: &str) -> Option<Vec<IpAddr>> {
        let h = host.trim_matches(['[', ']']);
        (h, 443)
            .to_socket_addrs()
            .ok()
            .map(|a| a.map(|s| s.ip()).collect())
    }
}

fn problem(p: find::Problem) -> String {
    p.words()
}

fn fetch_err(e: plenty_sync::http::FetchError) -> String {
    use plenty_sync::http::FetchError as E;
    problem(match e {
        E::NotHttps => find::Problem::NotWeb,
        E::Unreachable => find::Problem::Offline,
        E::TooLong => find::Problem::Slow,
        E::Status(s) => find::Problem::from_status(s),
        E::TooBig => find::Problem::TooBig,
        E::CutShort => find::Problem::Failed,
    })
}

/// Fetches a page or picture through every safe hop: (bytes, content type, where it landed).
fn fetch_safe(
    url: &str,
    typed_local: Option<&str>,
    accept: &str,
    max: u64,
) -> Result<(Vec<u8>, String, String), String> {
    use plenty_sync::http::{fetch_hop, FetchLimits, Hop};
    let net = AppNet;
    let limits = FetchLimits {
        connect: std::time::Duration::from_secs(10),
        total: std::time::Duration::from_secs(30),
        max_bytes: max,
    };
    let mut at = url.to_string();
    for _ in 0..=find::MAX_HOPS {
        let Some(next) = find::next_hop(&at, typed_local, &net) else {
            return Err(problem(find::Problem::LocalLink));
        };
        let home = typed_local.filter(|h| find::host_of(&next) == *h);
        let headers = [("User-Agent", find::USER_AGENT), ("Accept", accept)];
        match fetch_hop(&next, limits, &headers, home) {
            Ok(Hop::Redirect(loc)) => at = find::resolve(&next, &loc),
            Ok(Hop::Page { body, content_type }) => return Ok((body, content_type, next)),
            Err(e) => return Err(fetch_err(e)),
        }
    }
    Err(problem(find::Problem::Failed))
}

/// What Find my product found, with its picture.
struct FoundIt {
    found: find::Found,
    picture: Option<(Vec<u8>, &'static str)>,
    link: String,
}

fn find_product(link: &str) -> Result<FoundIt, String> {
    let Some(url) = find::clean_url(link) else {
        return Err(w("wr_find_not_link"));
    };
    let net = AppNet;
    let typed_local = find::typed_local_host(&url, &net);
    let (body, ct, landed) = fetch_safe(
        &url,
        typed_local.as_deref(),
        find::ACCEPT_PAGE,
        find::MAX_PAGE,
    )?;
    let text = find::page_text(&body, &ct);
    let found = find::from_html(&text, &landed);
    if find::moved(&found, &url, &landed) {
        return Err(problem(find::Problem::Moved));
    }
    let picture = if found.image_url.is_empty() {
        None
    } else {
        fetch_safe(&found.image_url, None, find::ACCEPT_IMAGE, find::MAX_IMAGE)
            .ok()
            .and_then(|(b, ct, _)| find::sniff_image(&b, &ct).map(|m| (b, m)))
    };
    Ok(FoundIt {
        found,
        picture,
        link: url,
    })
}

const LENGTHS: [(i64, i64, i64); 6] = [
    (0, 3, 0),
    (0, 6, 0),
    (1, 0, 0),
    (2, 0, 0),
    (3, 0, 0),
    (5, 0, 0),
];

fn length_index(x: &Warranty) -> i32 {
    if x.lifetime {
        return 6;
    }
    if x.years == 0 && x.months == 0 && x.days == 0 {
        return if x.expires_on.is_empty() { 9 } else { 8 };
    }
    let total = (x.years, x.months, x.days);
    for (i, l) in LENGTHS.iter().enumerate() {
        let months = l.0 * 12 + l.1;
        if total.2 == 0 && total.0 * 12 + total.1 == months {
            return i as i32;
        }
    }
    7
}

fn num(s: &str) -> i64 {
    s.trim().parse::<i64>().unwrap_or(0).clamp(0, 999)
}

fn list(s: &str) -> Vec<String> {
    s.split(',')
        .map(str::trim)
        .filter(|x| !x.is_empty())
        .map(String::from)
        .collect()
}

/// Reads the boxes into the form's warranty.
fn collect(win: &WarrantyWindow, f: &mut FormSt) {
    let x = &mut f.x;
    x.name = win.get_fm_name().trim().to_string();
    x.brand = win.get_fm_brand().trim().to_string();
    x.model = win.get_fm_model().trim().to_string();
    x.serials = list(&win.get_fm_serials());
    x.vendor = win.get_fm_store().trim().to_string();
    let price = win.get_fm_price();
    x.price = warranty::money::parse(&price);
    x.currency = win.get_fm_currency().trim().to_uppercase();
    x.kind = win.get_fm_kind().trim().to_string();
    x.tags = list(&win.get_fm_tags());
    x.url = win.get_fm_url().trim().to_string();
    x.notes = win.get_fm_notes().to_string();
    let i = win.get_fm_length();
    x.lifetime = i == 6;
    match i {
        0..=5 => {
            if let Some((y, m, d)) = LENGTHS.get(i as usize) {
                (x.years, x.months, x.days) = (*y, *m, *d);
            }
            x.expires_on.clear();
        }
        7 => {
            x.years = num(&win.get_fm_years());
            x.months = num(&win.get_fm_months());
            x.days = num(&win.get_fm_days());
            x.expires_on.clear();
        }
        8 => (x.years, x.months, x.days) = (0, 0, 0),
        _ => {
            (x.years, x.months, x.days) = (0, 0, 0);
            x.expires_on.clear();
        }
    }
}

fn length_line(x: &Warranty, today: jiff::civil::Date) -> String {
    if x.lifetime {
        return w("wr_covered_for_life");
    }
    if x.years == 0 && x.months == 0 && x.days == 0 && x.expires_on.is_empty() {
        return w("wr_no_end");
    }
    match x.expires() {
        Some(d) => format!(
            "{} · {}",
            fill("wr_ends_on", &[&warranty::dates::long(d)]),
            warranty::say::left(x, today)
        ),
        None => w("wr_add_bought_date"),
    }
}

fn kept_words(x: &Warranty) -> String {
    if x.place.phone_only {
        w("wr_phone_only")
    } else if warranty::sync::is_shared(&x.place.share) {
        w("wr_household")
    } else {
        w("wr_place_account")
    }
}

fn file_rows(st: &Ui, files: &[Attachment]) -> ModelRc<WFile> {
    let rows: Vec<WFile> = files
        .iter()
        .map(|a| {
            let here = st.t().has_file(a);
            WFile {
                id: a.id.clone().into(),
                name: a.name.clone().into(),
                line: if here {
                    format!(
                        "{} · {}",
                        warranty::say::file_kind(&a.kind),
                        warranty::say::size(a.size)
                    )
                } else {
                    w("wr_on_server")
                }
                .into(),
            }
        })
        .collect();
    ModelRc::new(VecModel::from(rows))
}

/// Shows the form from what's in hand.
pub(crate) fn show_form(win: &WarrantyWindow, st: &Ui, phone: &dyn AppPhone) {
    let Some(f) = &st.form else { return };
    let x = &f.x;
    let today = ctx(phone).today;
    win.set_fm_title(
        w(if f.editing {
            "wr_edit_warranty"
        } else {
            "wr_add_warranty"
        })
        .into(),
    );
    win.set_fm_adding(!f.editing);
    win.set_fm_name(x.name.clone().into());
    win.set_fm_brand(x.brand.clone().into());
    win.set_fm_model(x.model.clone().into());
    win.set_fm_serials(x.serials.join(", ").into());
    win.set_fm_category(
        if x.category.is_empty() {
            w("wr_no_category")
        } else {
            x.category.clone()
        }
        .into(),
    );
    win.set_fm_bought(show_day(st, phone, &x.purchase_date).into());
    win.set_fm_store(x.vendor.clone().into());
    win.set_fm_price(
        x.price
            .map(warranty::money::plain)
            .unwrap_or_default()
            .into(),
    );
    win.set_fm_currency(x.currency.clone().into());
    let li = length_index(x);
    win.set_fm_length(li);
    win.set_fm_other(li == 7);
    win.set_fm_until(li == 8);
    win.set_fm_years(
        if x.years > 0 {
            x.years.to_string()
        } else {
            String::new()
        }
        .into(),
    );
    win.set_fm_months(
        if x.months > 0 {
            x.months.to_string()
        } else {
            String::new()
        }
        .into(),
    );
    win.set_fm_days(
        if x.days > 0 {
            x.days.to_string()
        } else {
            String::new()
        }
        .into(),
    );
    win.set_fm_ends(show_day(st, phone, &x.expires_on).into());
    win.set_fm_length_line(length_line(x, today).into());
    win.set_fm_kind(x.kind.clone().into());
    win.set_fm_files(file_rows(st, &x.files));
    win.set_fm_tags(x.tags.join(", ").into());
    win.set_fm_url(x.url.clone().into());
    win.set_fm_notes(x.notes.clone().into());
    win.set_fm_joined(Ui::joined(phone));
    win.set_fm_kept(kept_words(x).into());
}

/// Opens Add a warranty (`id` None) or Change warranty.
pub(crate) fn open_form(win: &WarrantyWindow, st: &mut Ui, phone: &dyn AppPhone, id: Option<&str>) {
    let c = ctx(phone);
    let joined = Ui::joined(phone);
    let x = match id.and_then(|id| st.t().warranty(id, &c)) {
        Some(x) => x,
        None => {
            let mut x = Warranty::new(&c.new_id(), &c);
            let t = st.t();
            let h = t.state.server.household();
            let months = t.state.prefs.new_months(&h, joined);
            x.years = months / 12;
            x.months = months % 12;
            x.purchase_date = warranty::dates::iso(c.today);
            let place = t.state.prefs.new_place(&h);
            x.place.share = if place == "household" {
                "household".into()
            } else {
                "private".into()
            };
            x.place.phone_only = place == "phone";
            x
        }
    };
    let editing = id.is_some();
    st.form = Some(FormSt {
        was: x.clone(),
        x,
        editing,
        length_touched: editing,
    });
    win.set_fm_find_open(!editing);
    win.set_fm_link("".into());
    win.set_fm_find_said("".into());
    win.set_fm_name_problem("".into());
    win.set_fm_price_problem("".into());
    show_form(win, st, phone);
    win.set_screen(4);
}

fn form_back(win: &WarrantyWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let Some(f) = st.form.as_mut() else { return };
    collect(win, f);
    let mut a = f.x.clone();
    let mut b = f.was.clone();
    a.updated = 0;
    b.updated = 0;
    if a != b {
        win.set_fm_asking(true);
        return;
    }
    leave_form(win, st, phone);
}

fn leave_form(win: &WarrantyWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let editing = st.form.as_ref().is_some_and(|f| f.editing);
    st.form = None;
    if editing && st.warranty.is_some() {
        crate::screens::show_warranty(win, st, phone);
    } else {
        crate::screens::show_main(win, st, phone);
    }
}

fn form_save(win: &WarrantyWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let Some(f) = st.form.as_mut() else { return };
    collect(win, f);
    if f.x.name.trim().is_empty() {
        win.set_fm_name_problem(w("wr_name_needed").into());
        return;
    }
    if !win.get_fm_price().trim().is_empty() && f.x.price.is_none() {
        win.set_fm_price_problem(w("wr_f_price").into());
        return;
    }
    let x = f.x.clone();
    let remind = x.remind.as_ref().is_none_or(|d| !d.is_empty());
    let r = act::save(&st.t(), phone, &x);
    if let Err(p) = r {
        win.set_fm_message(p.0.into());
        return;
    }
    // no permission question straight after Save (the phone click-through, 18 Dec 2026): the warranty's page says
    // its reminders need notifications, and a tap on Reminders asks
    let _ = remind;
    st.form = None;
    st.warranty = Some(x.id.clone());
    crate::screens::show_warranty(win, st, phone);
}

/// The person chose where it's kept (the form's sheet).
pub(crate) fn place_chosen(
    win: &WarrantyWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    share: &str,
    local: bool,
) {
    if let Some(f) = st.form.as_mut() {
        collect(win, f);
        f.x.place.share = share.to_string();
        f.x.place.phone_only = local;
    }
    show_form(win, st, phone);
}

/// A date picked: for the form, a claim or a receipt.
pub(crate) fn date_picked(
    win: &WarrantyWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    what: &str,
    iso: &str,
) {
    match what {
        "bought" | "ends" => {
            if let Some(f) = st.form.as_mut() {
                collect(win, f);
                if what == "bought" {
                    f.x.purchase_date = iso.into();
                } else {
                    f.x.expires_on = iso.into();
                }
            }
            show_form(win, st, phone);
        }
        "claim_date" | "follow" | "finished" => {
            collect_claim(win, st);
            if let Some(c) = st.claim.as_mut() {
                match what {
                    "claim_date" => c.claim.date = iso.into(),
                    "follow" => c.claim.follow_up = iso.into(),
                    _ => c.claim.resolved_date = iso.into(),
                }
            }
            show_claim(win, st, phone);
        }
        "receipt_date" => {
            collect_receipt(win, st);
            if let Some(r) = st.receipt.as_mut() {
                r.r.date = iso.into();
            }
            show_receipt(win, st, phone);
        }
        _ => {}
    }
}

/// A choice made; for the form (category).
pub(crate) fn chose(win: &WarrantyWindow, st: &mut Ui, phone: &dyn AppPhone, what: &str, v: &str) {
    if what == "category" {
        if let Some(f) = st.form.as_mut() {
            collect(win, f);
            f.x.category = if v == "-" {
                String::new()
            } else {
                v.to_string()
            };
        }
        show_form(win, st, phone);
    }
}

/// A line of text given: a new category.
pub(crate) fn text_done(
    win: &WarrantyWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    what: &str,
    text: &str,
) {
    if what == "category" {
        if let Some(f) = st.form.as_mut() {
            f.x.category = text.trim().to_string();
        }
        show_form(win, st, phone);
    }
}

fn form_row(win: &WarrantyWindow, st: &mut Ui, phone: &dyn AppPhone, row: &str) {
    if let Some(f) = st.form.as_mut() {
        collect(win, f);
    }
    let Some(f) = st.form.as_ref() else { return };
    match row {
        "category" => {
            let c = ctx(phone);
            let mut names: Vec<String> = st
                .t()
                .warranties(&c)
                .into_iter()
                .map(|x| x.category)
                .filter(|c| !c.is_empty())
                .collect();
            names.extend(
                warranty::categories::BUILT_IN
                    .iter()
                    .map(|s| (*s).to_string()),
            );
            let mut seen = std::collections::HashSet::new();
            names.retain(|n| seen.insert(n.to_lowercase()));
            let now = f.x.category.clone();
            let mut options = vec![("-".to_string(), w("wr_no_category"))];
            options.extend(names.into_iter().map(|n| (n.clone(), n)));
            choose(win, st, "category", &w("wr_f_category"), options, &now);
        }
        "bought" => {
            let d = f.x.purchase_date.clone();
            ask_date(win, st, "bought", &d);
        }
        "ends" => {
            let d = f.x.expires_on.clone();
            ask_date(win, st, "ends", &d);
        }
        "kept" => {
            let (share, local) = (f.x.place.share.clone(), f.x.place.phone_only);
            crate::screens::open_sheet(win, st, &share, local, Ui::joined(phone), true);
        }
        _ => {}
    }
}

fn form_find(win: &WarrantyWindow, st: &mut Ui) {
    let link = win.get_fm_link().to_string();
    if link.trim().is_empty() {
        win.set_fm_find_said(w("wr_find_need_link").into());
        return;
    }
    win.set_fm_find_said(w("wr_find_reading").into());
    let weak = win.as_weak();
    let _ = st;
    std::thread::spawn(move || {
        let got = find_product(&link);
        let _ = slint::invoke_from_event_loop(move || {
            if let Some(win) = weak.upgrade() {
                FOUND.with(|f| *f.borrow_mut() = Some(got));
                win.invoke_file_in("found:".into());
            }
        });
    });
}

thread_local! {
    static FOUND: RefCell<Option<Result<FoundIt, String>>> = const { RefCell::new(None) };
}

/// Find my product's answer, back on the screen's thread.
pub(crate) fn found(win: &WarrantyWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let Some(got) = FOUND.with(|f| f.borrow_mut().take()) else {
        return;
    };
    let it = match got {
        Ok(it) => it,
        Err(e) => {
            win.set_fm_find_said(e.into());
            return;
        }
    };
    let Some(f) = st.form.as_mut() else { return };
    collect(win, f);
    let length_touched = f.length_touched;
    let x = f.x.clone();
    let c = ctx(phone);
    let photo = it.picture.and_then(|(bytes, mime)| {
        let name = find::picture_name(&it.found, mime);
        st.t()
            .keep_file(
                &mut bytes.as_slice(),
                &c.new_id(),
                &name,
                warranty::record::PHOTO,
                mime,
            )
            .ok()
    });
    let filled = find::fill_in(&x, &it.found, length_touched, &it.link, photo);
    if let Some(f) = st.form.as_mut() {
        f.x = filled.warranty;
    }
    win.set_fm_find_said(filled.said.into());
    show_form(win, st, phone);
}

/// A shop's page shared from the browser: Add a warranty, reading the page.
pub(crate) fn shared_link(win: &WarrantyWindow, st: &mut Ui, phone: &dyn AppPhone, text: &str) {
    let Some(url) = find::find_url(text) else {
        say(win, Some(w("wr_find_nothing_shared")));
        return;
    };
    open_form(win, st, phone, None);
    win.set_fm_link(url.into());
    form_find(win, st);
}

// ---------------------------------------------------------------- a claim

fn collect_claim(win: &WarrantyWindow, st: &mut Ui) {
    let Some(c) = st.claim.as_mut() else { return };
    if c.view_only {
        return;
    }
    if let Some(s) = STATUSES.get(usize::try_from(win.get_cl_status()).unwrap_or(0)) {
        c.claim.status = (*s).to_string();
    }
    c.claim.number = win.get_cl_number().trim().to_string();
    c.claim.description = win.get_cl_what().to_string();
    c.claim.resolution = win.get_cl_result().to_string();
}

pub(crate) fn show_claim(win: &WarrantyWindow, st: &Ui, phone: &dyn AppPhone) {
    let Some(c) = &st.claim else { return };
    let name = st
        .t()
        .warranty(&c.wid, &ctx(phone))
        .map(|x| warranty::say::name_of(&x))
        .unwrap_or_default();
    win.set_cl_title(w(if c.new { "wr_new_claim" } else { "wr_claim" }).into());
    win.set_cl_sub(name.into());
    win.set_cl_view_only(c.view_only);
    win.set_cl_new(c.new);
    win.set_cl_status_label(w("wr_claim_status").into());
    win.set_cl_statuses(strings(
        STATUSES
            .iter()
            .map(|s| warranty::say::claim_status(s))
            .collect(),
    ));
    win.set_cl_status(
        STATUSES
            .iter()
            .position(|s| *s == c.claim.status)
            .unwrap_or(0) as i32,
    );
    win.set_cl_date_label(w("wr_f_claim_date").into());
    win.set_cl_date(show_day(st, phone, &c.claim.date).into());
    win.set_cl_follow_label(w("wr_f_follow_up").into());
    win.set_cl_follow(show_day(st, phone, &c.claim.follow_up).into());
    win.set_cl_number_label(w("wr_f_claim_number").into());
    win.set_cl_number_hint(w("wr_f_claim_number_hint").into());
    win.set_cl_number(c.claim.number.clone().into());
    win.set_cl_what_label(w("wr_f_claim_what").into());
    win.set_cl_what_hint(w("wr_f_claim_what_hint").into());
    win.set_cl_what(c.claim.description.clone().into());
    win.set_cl_closed(!c.claim.is_open());
    win.set_cl_result_label(w("wr_f_claim_result").into());
    win.set_cl_result_hint(w("wr_f_claim_result_hint").into());
    win.set_cl_result(c.claim.resolution.clone().into());
    win.set_cl_finished_label(w("wr_f_claim_resolved").into());
    win.set_cl_finished(show_day(st, phone, &c.claim.resolved_date).into());
    win.set_cl_s_files(w("wr_files").into());
    win.set_cl_files(file_rows(st, &c.claim.files));
    win.set_cl_add_file(fill("wr_add_x", &[&w("wr_add_claim_file")]).into());
    win.set_screen(6);
}

/// Opens a claim (`cid` None: a new one on warranty `wid`).
pub(crate) fn open_claim(
    win: &WarrantyWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    wid: &str,
    cid: Option<&str>,
) {
    let c = ctx(phone);
    let Some(x) = st.t().warranty(wid, &c) else {
        return;
    };
    let (claim, new) = match cid.and_then(|id| x.claims.iter().find(|k| k.id == id)) {
        Some(k) => (k.clone(), false),
        None => (Claim::new(&c.new_id(), &c), true),
    };
    st.warranty = Some(wid.to_string());
    st.claim = Some(ClaimSt {
        wid: wid.into(),
        was: claim.clone(),
        claim,
        new,
        view_only: x.place.view_only,
        // the main screen (the Claims tab, or its + picker) is screen 0
        from_list: win.get_screen() == 0,
    });
    show_claim(win, st, phone);
}

fn claim_leave(win: &WarrantyWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let from_list = st.claim.take().is_some_and(|c| c.from_list);
    if from_list {
        crate::screens::show_main(win, st, phone);
    } else {
        crate::screens::show_warranty(win, st, phone);
    }
}

fn claim_back(win: &WarrantyWindow, st: &mut Ui, phone: &dyn AppPhone) {
    collect_claim(win, st);
    let changed = st
        .claim
        .as_ref()
        .is_some_and(|c| !c.view_only && c.claim != c.was);
    if changed {
        win.set_cl_asking(true);
    } else {
        claim_leave(win, st, phone);
    }
}

fn claim_save(win: &WarrantyWindow, st: &mut Ui, phone: &dyn AppPhone) {
    collect_claim(win, st);
    let Some(c) = st.claim.as_ref() else { return };
    let cx = ctx(phone);
    let Some(mut x) = st.t().warranty(&c.wid, &cx) else {
        return;
    };
    let mut claim = c.claim.clone();
    if !claim.is_open() && claim.resolved_date.is_empty() {
        claim.resolved_date = warranty::dates::iso(cx.today);
    }
    claim.updated = phone.now();
    match x.claims.iter_mut().find(|k| k.id == claim.id) {
        Some(k) => *k = claim,
        None => x.claims.push(claim),
    }
    if let Err(p) = act::save(&st.t(), phone, &x) {
        win.set_cl_message(p.0.into());
        return;
    }
    claim_leave(win, st, phone);
}

/// Add to calendar for the claim (§6.7): the chase-up day (or today plus the nudge days, filled in as the chase-up
/// day), all day, with a reminder that morning.
fn claim_calendar(win: &WarrantyWindow, st: &mut Ui, phone: &dyn AppPhone) {
    collect_claim(win, st);
    let Some(wid) = st.claim.as_ref().map(|c| c.wid.clone()) else {
        return;
    };
    let cx = ctx(phone);
    let Some(x) = st.t().warranty(&wid, &cx) else {
        return;
    };
    let nudge = {
        let t = st.t();
        t.state.prefs.claim_days(&t.state.server.household())
    };
    let Some(c) = st.claim.as_mut() else { return };
    let e = warranty::calendar::claim_event(&x, &c.claim, cx.today, nudge);
    if c.claim.follow_up.is_empty() {
        c.claim.follow_up = warranty::dates::iso(e.day);
    }
    let added = e.added.clone();
    if crate::screens::put_on_calendar(phone, &e) {
        win.set_cl_message(
            if added.is_empty() {
                w("wr_cal_added_plain")
            } else {
                added
            }
            .into(),
        );
    }
    show_claim(win, st, phone);
}

fn claim_delete(win: &WarrantyWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let Some(c) = st.claim.take() else { return };
    let r = act::delete_claim(&st.t(), phone, &c.wid, &c.claim.id);
    crate::screens::show_warranty(win, st, phone);
    match r {
        Ok(bid) => say_undo(win, st, &w("wr_moved_to_bin"), Undo::Part(bid)),
        Err(p) => say(win, Some(p.0)),
    }
}

// ---------------------------------------------------------------- a receipt's details

fn collect_receipt(win: &WarrantyWindow, st: &mut Ui) {
    let Some(r) = st.receipt.as_mut() else { return };
    r.r.shop = win.get_rd_shop().trim().to_string();
    r.r.price = warranty::money::parse(&win.get_rd_price());
    r.r.currency = win.get_rd_currency().trim().to_uppercase();
    r.r.notes = win.get_rd_notes().to_string();
}

fn show_receipt(win: &WarrantyWindow, st: &Ui, phone: &dyn AppPhone) {
    let Some(r) = &st.receipt else { return };
    win.set_rd_title(w("wr_receipt_details").into());
    win.set_rd_shop(r.r.shop.clone().into());
    win.set_rd_date(show_day(st, phone, &r.r.date).into());
    win.set_rd_price(
        r.r.price
            .map(warranty::money::plain)
            .unwrap_or_default()
            .into(),
    );
    win.set_rd_currency(r.r.currency.clone().into());
    win.set_rd_notes(r.r.notes.clone().into());
    win.set_screen(13);
}

/// Opens Change the details for a receipt on its own.
pub(crate) fn open_receipt(win: &WarrantyWindow, st: &mut Ui, phone: &dyn AppPhone, id: &str) {
    let Some(r) = st.t().receipt(id, &ctx(phone)) else {
        return;
    };
    st.receipt = Some(ReceiptSt { was: r.clone(), r });
    show_receipt(win, st, phone);
}

fn receipt_leave(win: &WarrantyWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let id = st.receipt.take().map(|r| r.r.id);
    match id {
        Some(id) => crate::files::view_receipt(win, st, phone, &id),
        None => crate::screens::show_main(win, st, phone),
    }
}

// ---------------------------------------------------------------- From a Warracker server

/// Opens From a Warracker server.
pub(crate) fn open_warracker(win: &WarrantyWindow, st: &Ui) {
    let t = st.t();
    win.set_wk_url(t.state.server.warracker_url.clone().into());
    win.set_wk_user(t.state.server.warracker_user.clone().into());
    win.set_wk_password("".into());
    win.set_wk_progress("".into());
    win.set_wk_busy(false);
    win.set_screen(12);
}

fn warracker_call(
    base: &str,
    path: &str,
    method: &str,
    token: Option<&str>,
    body: Option<&serde_json::Value>,
) -> Result<Vec<u8>, String> {
    use plenty_sync::http::{Body, Http, Request, UreqHttp};
    let url = format!("{base}{path}");
    let net = AppNet;
    let typed = find::typed_local_host(&url, &net);
    if find::next_hop(&url, typed.as_deref(), &net).is_none() {
        return Err(w("wr_warracker_unreachable"));
    }
    let bytes = body.map(|b| b.to_string().into_bytes()).unwrap_or_default();
    let mut headers: Vec<(&'static str, String)> = vec![("Accept", "application/json".into())];
    if body.is_some() {
        headers.push(("Content-Type", "application/json".into()));
    }
    if let Some(t) = token {
        headers.push(("Authorization", format!("Bearer {t}")));
    }
    let r = UreqHttp::new()
        .send(
            Request {
                method,
                url,
                headers,
                body: Body::Bytes(&bytes),
                connect_timeout: std::time::Duration::from_secs(10),
            },
            None,
        )
        .map_err(|_| w("wr_warracker_unreachable"))?;
    if r.status == 401 || r.status == 403 {
        return Err(warranty::warracker::refused(&String::from_utf8_lossy(
            &r.body,
        )));
    }
    if !(200..300).contains(&r.status) {
        return Err(w("wr_warracker_unreachable"));
    }
    Ok(r.body)
}

fn warracker_start(win: &WarrantyWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let url = win.get_wk_url().trim().to_string();
    let user = win.get_wk_user().trim().to_string();
    let pass = win.get_wk_password().to_string();
    if url.is_empty() || user.is_empty() || pass.is_empty() {
        say(win, Some(w("wr_warracker_fill")));
        return;
    }
    {
        let mut t = st.t();
        t.state.server.warracker_url = url.clone();
        t.state.server.warracker_user = user.clone();
        let _ = t.save_state();
    }
    win.set_wk_busy(true);
    win.set_wk_progress(w("wr_warracker_signing_in").into());
    let k = st.k.clone();
    let m = st.money(phone);
    let today = ctx(phone).today;
    let seed = phone.seed();
    let zone = phone.zone();
    let weak = win.as_weak();
    std::thread::spawn(move || {
        let progress = |line: String| {
            let wk = weak.clone();
            let _ = slint::invoke_from_event_loop(move || {
                if let Some(win) = wk.upgrade() {
                    win.set_wk_progress(line.into());
                }
            });
        };
        let base = warranty::warracker::base(&url);
        let run = || -> Result<usize, String> {
            let login = warracker_call(
                &base,
                warranty::warracker::LOGIN,
                "POST",
                None,
                Some(&warranty::warracker::login_body(&user, &pass)),
            )?;
            let answer: serde_json::Value =
                serde_json::from_slice(&login).map_err(|_| w("wr_warracker_refused"))?;
            let token = warranty::warracker::token(&answer)?;
            let all: Vec<serde_json::Value> =
                serde_json::from_slice::<serde_json::Value>(&warracker_call(
                    &base,
                    warranty::warracker::WARRANTIES,
                    "GET",
                    Some(&token),
                    None,
                )?)
                .ok()
                .and_then(|v| v.as_array().cloned())
                .unwrap_or_default();
            let archived: Vec<serde_json::Value> = warracker_call(
                &base,
                warranty::warracker::ARCHIVED,
                "GET",
                Some(&token),
                None,
            )
            .ok()
            .and_then(|b| serde_json::from_slice::<serde_json::Value>(&b).ok())
            .and_then(|v| v.as_array().cloned())
            .unwrap_or_default();
            let merged = warranty::warracker::merge(&all, &archived);
            let total = merged.len();
            let c = warranty::record::Ctx::new(today, crate::now_ms(), seed);
            let mut list = Vec::new();
            for (i, mut o) in merged.into_iter().enumerate() {
                progress(warranty::warracker::progress(i + 1, total));
                if let Some(id) = o.get("id").and_then(serde_json::Value::as_i64) {
                    if let Ok(b) = warracker_call(
                        &base,
                        &warranty::warracker::claims_path(id),
                        "GET",
                        Some(&token),
                        None,
                    ) {
                        if let Ok(v) = serde_json::from_slice::<serde_json::Value>(&b) {
                            o.insert("claims".into(), v);
                        }
                    }
                }
                list.push(warranty::warracker::map(&o, &m.home, &c));
            }
            let quiet = crate::kept::Quiet {
                zone: zone.clone(),
                now: crate::now_ms(),
            };
            let t = crate::kept::lock(&k);
            let mut fetch = |p: &str| -> Option<Vec<u8>> {
                let path = warranty::warracker::file_path(
                    p.strip_prefix(warranty::warracker::REMOTE).unwrap_or(p),
                )?;
                warracker_call(&base, &path, "GET", Some(&token), None).ok()
            };
            let n = warranty_logic::data::bring_in_warracker(&t, &quiet, list, &mut fetch, &m);
            let _ = warracker_call(
                &base,
                warranty::warracker::LOGOUT,
                "POST",
                Some(&token),
                None,
            );
            Ok(n)
        };
        let r = run();
        let _ = slint::invoke_from_event_loop(move || {
            if let Some(win) = weak.upgrade() {
                win.set_wk_busy(false);
                match r {
                    Ok(n) => {
                        win.set_wk_progress("".into());
                        win.set_message(warranty_logic::count("wr_imported", n as i64).into());
                    }
                    Err(e) => {
                        win.set_wk_progress("".into());
                        win.set_message(e.into());
                    }
                }
            }
        });
    });
}

pub(crate) fn words(win: &WarrantyWindow) {
    win.set_fm_find_title(w("wr_find_title").into());
    win.set_fm_find_folded(w("wr_find_folded").into());
    win.set_fm_link_label(w("wr_find_link").into());
    win.set_fm_link_hint(w("wr_find_link_hint").into());
    win.set_fm_find_go(w("wr_find_go").into());
    win.set_fm_find_paste(w("wr_find_paste").into());
    win.set_fm_find_search(w("wr_find_search").into());
    win.set_fm_only_name(w("wr_only_name").into());
    win.set_fm_s_what(w("wr_what").into());
    win.set_fm_name_label(w("wr_f_name").into());
    win.set_fm_name_hint(w("wr_f_name_hint").into());
    win.set_fm_brand_label(w("wr_f_brand").into());
    win.set_fm_model_label(w("wr_f_model").into());
    win.set_fm_serials_label(w("wr_f_serials").into());
    win.set_fm_serials_hint(w("wr_f_serials_hint").into());
    win.set_fm_category_label(w("wr_f_category").into());
    win.set_fm_s_when(w("wr_when_where").into());
    win.set_fm_bought_label(w("wr_f_bought").into());
    win.set_fm_store_label(w("wr_f_store").into());
    win.set_fm_price_label(w("wr_f_price").into());
    win.set_fm_currency_label(w("wr_f_currency").into());
    win.set_fm_s_cover(w("wr_cover").into());
    let mut lengths: Vec<String> = vec![
        warranty_logic::count("wr_months", 3),
        warranty_logic::count("wr_months", 6),
        warranty_logic::count("wr_years", 1),
        warranty_logic::count("wr_years", 2),
        warranty_logic::count("wr_years", 3),
        warranty_logic::count("wr_years", 5),
    ];
    lengths.extend(
        [
            "wr_lifetime",
            "wr_length_custom",
            "wr_length_date",
            "wr_length_none",
        ]
        .iter()
        .map(|k| w(k)),
    );
    win.set_fm_lengths(strings(lengths));
    win.set_fm_years_label(w("wr_f_years").into());
    win.set_fm_months_label(w("wr_f_months").into());
    win.set_fm_days_label(w("wr_f_days").into());
    win.set_fm_ends_label(w("wr_f_ends").into());
    win.set_fm_kind_label(w("wr_f_type").into());
    win.set_fm_kind_hint(w("wr_f_type_hint").into());
    win.set_fm_acl(w("wr_acl_note").into());
    win.set_fm_s_files(w("wr_files").into());
    win.set_fm_add_files(strings(
        warranty::record::KINDS
            .iter()
            .map(|k| fill("wr_add_x", &[&warranty::say::file_kind(k)]))
            .collect(),
    ));
    win.set_fm_s_more(w("wr_more_details").into());
    win.set_fm_tags_label(w("wr_f_tags").into());
    win.set_fm_tags_hint(w("wr_f_tags_hint").into());
    win.set_fm_url_label(w("wr_f_url").into());
    win.set_fm_notes_label(w("wr_f_notes").into());
    win.set_fm_kept_label(w("wr_kept").into());
    win.set_rd_shop_label(w("wr_f_shop").into());
    win.set_rd_date_label(w("wr_f_date").into());
    win.set_rd_price_label(w("wr_f_price").into());
    win.set_rd_currency_label(w("wr_f_currency").into());
    win.set_rd_notes_label(w("wr_f_notes").into());
    win.set_wk_title(w("wr_from_warracker").into());
    win.set_wk_intro(w("wr_warracker_intro").into());
    win.set_wk_url_label(w("wr_warracker_url").into());
    win.set_wk_user_label(w("wr_warracker_user").into());
    win.set_wk_password_label(w("wr_warracker_password").into());
    win.set_wk_go(w("wr_warracker_go").into());
}

pub(crate) fn wire(win: &WarrantyWindow, st: &Rc<RefCell<Ui>>, phone: &Rc<dyn AppPhone>) {
    on!(win, st, phone, on_form_back, || {
        let mut s = st.borrow_mut();
        form_back(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_form_save, || {
        let mut s = st.borrow_mut();
        form_save(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_form_thrown, || {
        let mut s = st.borrow_mut();
        leave_form(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_form_row, |row| {
        let mut s = st.borrow_mut();
        form_row(&win, &mut s, phone.as_ref(), &row);
    });
    on!(win, st, phone, on_form_length, |_i| {
        let mut s = st.borrow_mut();
        if let Some(f) = s.form.as_mut() {
            f.length_touched = true;
            collect(&win, f);
        }
        let i = win.get_fm_length();
        win.set_fm_other(i == 7);
        win.set_fm_until(i == 8);
        let today = ctx(phone.as_ref()).today;
        if let Some(f) = s.form.as_ref() {
            win.set_fm_length_line(length_line(&f.x, today).into());
        }
        if i == 8 && s.form.as_ref().is_some_and(|f| f.x.expires_on.is_empty()) {
            ask_date(&win, &mut s, "ends", "");
        }
    });
    on!(win, st, phone, on_form_edited, || {});
    on!(win, st, phone, on_form_find, || {
        let mut s = st.borrow_mut();
        form_find(&win, &mut s);
    });
    on!(win, st, phone, on_form_paste, || {
        let mut s = st.borrow_mut();
        match phone.pasted().and_then(|t| find::find_url(&t)) {
            Some(url) => {
                win.set_fm_link(url.into());
                form_find(&win, &mut s);
            }
            None => win.set_fm_find_said(w("wr_find_nothing_copied").into()),
        }
    });
    on!(win, st, phone, on_form_search, || {
        let mut s = st.borrow_mut();
        let Some(f) = s.form.as_mut() else { return };
        collect(&win, f);
        // words typed in the link box that aren't a link are searched too, and the way back is said (0.20.4)
        let typed = win.get_fm_link().to_string();
        let typed = if find::find_url(&typed).is_some() {
            String::new()
        } else {
            typed
        };
        match find::search_words(&f.x, typed.trim()) {
            Some(q) => {
                phone.open_link(&find::search_address(&q));
                win.set_fm_find_said(w("wr_find_share_back").into());
            }
            None => win.set_fm_find_said(w("wr_find_search_first").into()),
        }
    });
    on!(win, st, phone, on_form_add_file, |i| {
        let mut s = st.borrow_mut();
        if let Some(f) = s.form.as_mut() {
            collect(&win, f);
        }
        let kind = warranty::record::KINDS
            .get(usize::try_from(i).unwrap_or(0))
            .copied()
            .unwrap_or("receipt");
        crate::files::start_adding(
            &win,
            &mut s,
            phone.as_ref(),
            crate::files::Target::Form,
            kind,
        );
        crate::files::offer_ways(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_form_remove_file, |i| {
        let mut s = st.borrow_mut();
        if let Some(f) = s.form.as_mut() {
            collect(&win, f);
            let i = usize::try_from(i).unwrap_or(usize::MAX);
            if i < f.x.files.len() {
                let a = f.x.files.remove(i);
                if f.x.cover == a.id {
                    f.x.cover.clear();
                }
            }
        }
        show_form(&win, &s, phone.as_ref());
    });
    on!(win, st, phone, on_form_open_file, |i| {
        let mut s = st.borrow_mut();
        let a = s.form.as_ref().and_then(|f| {
            f.x.files
                .get(usize::try_from(i).unwrap_or(usize::MAX))
                .cloned()
        });
        if let Some(a) = a {
            crate::files::open_attachment_elsewhere(&win, &mut s, phone.as_ref(), &a);
        }
    });
    // a claim
    on!(win, st, phone, on_claim_back, || {
        let mut s = st.borrow_mut();
        claim_back(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_claim_save, || {
        let mut s = st.borrow_mut();
        claim_save(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_claim_thrown, || {
        let mut s = st.borrow_mut();
        claim_leave(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_claim_more, || {
        let mut s = st.borrow_mut();
        let items = vec![
            (w("wr_add_to_calendar"), "calendar".to_string(), false),
            (w("wr_delete_claim_menu"), "delete".to_string(), true),
        ];
        menu(&win, &mut s, "claim", items);
    });
    on!(win, st, phone, on_claim_row, |row| {
        let mut s = st.borrow_mut();
        collect_claim(&win, &mut s);
        let Some(c) = s.claim.as_ref() else { return };
        let (date, follow, finished) = (
            c.claim.date.clone(),
            c.claim.follow_up.clone(),
            c.claim.resolved_date.clone(),
        );
        match row.as_str() {
            "date" => ask_date(&win, &mut s, "claim_date", &date),
            "follow" => ask_date(&win, &mut s, "follow", &follow),
            "finished" => ask_date(&win, &mut s, "finished", &finished),
            "status" => {
                win.set_cl_closed(!s.claim.as_ref().is_some_and(|c| c.claim.is_open()));
            }
            _ => {}
        }
    });
    on!(win, st, phone, on_claim_add_file, || {
        let mut s = st.borrow_mut();
        collect_claim(&win, &mut s);
        crate::files::start_adding(
            &win,
            &mut s,
            phone.as_ref(),
            crate::files::Target::Claim,
            warranty::record::RECEIPT,
        );
        crate::files::offer_ways(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_claim_remove_file, |i| {
        let mut s = st.borrow_mut();
        collect_claim(&win, &mut s);
        if let Some(c) = s.claim.as_mut() {
            let i = usize::try_from(i).unwrap_or(usize::MAX);
            if i < c.claim.files.len() {
                c.claim.files.remove(i);
            }
        }
        show_claim(&win, &s, phone.as_ref());
    });
    on!(win, st, phone, on_claim_open_file, |i| {
        let mut s = st.borrow_mut();
        let a = s.claim.as_ref().and_then(|c| {
            c.claim
                .files
                .get(usize::try_from(i).unwrap_or(usize::MAX))
                .cloned()
        });
        if let Some(a) = a {
            crate::files::open_attachment_elsewhere(&win, &mut s, phone.as_ref(), &a);
        }
    });
    // a receipt's details
    on!(win, st, phone, on_rd_back, || {
        let mut s = st.borrow_mut();
        collect_receipt(&win, &mut s);
        if s.receipt.as_ref().is_some_and(|r| r.r != r.was) {
            win.set_rd_asking(true);
        } else {
            receipt_leave(&win, &mut s, phone.as_ref());
        }
    });
    on!(win, st, phone, on_rd_save, || {
        let mut s = st.borrow_mut();
        collect_receipt(&win, &mut s);
        if let Some(r) = s.receipt.as_ref().map(|r| r.r.clone()) {
            if let Err(p) = act::save_receipt(&s.t(), phone.as_ref(), &r) {
                win.set_rd_message(p.0.into());
                return;
            }
        }
        receipt_leave(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_rd_thrown, || {
        let mut s = st.borrow_mut();
        receipt_leave(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_rd_date_tapped, || {
        let mut s = st.borrow_mut();
        collect_receipt(&win, &mut s);
        let d = s
            .receipt
            .as_ref()
            .map(|r| r.r.date.clone())
            .unwrap_or_default();
        ask_date(&win, &mut s, "receipt_date", &d);
    });
    // From a Warracker server
    on!(win, st, phone, on_wk_back, || {
        let mut s = st.borrow_mut();
        win.set_wk_password("".into());
        s.nav.open(plenty_ui::settings::ids::YOUR_DATA);
        crate::show_settings(&win, &s, phone.as_ref());
        win.set_screen(1);
    });
    on!(win, st, phone, on_wk_start, || {
        let mut s = st.borrow_mut();
        warracker_start(&win, &mut s, phone.as_ref());
    });
    let _ = (confirm, jobs::SYNC);
}

/// The claim's ⋮: Add to calendar, Delete claim.
pub(crate) fn claim_menu(win: &WarrantyWindow, st: &mut Ui, phone: &dyn AppPhone, v: &str) {
    match v {
        "calendar" => claim_calendar(win, st, phone),
        "delete" => claim_delete(win, st, phone),
        _ => {}
    }
}
