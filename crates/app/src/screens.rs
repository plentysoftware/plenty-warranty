//! Warranties, Claims, Receipts and Stats (handover §5.1, §5.4, §5.6, §5.7) under the bottom bar, selecting by
//! long-press (§4 #10), and a warranty's own screen (§5.2) with its ⋮, Share, Reminders and Add to calendar.

use std::cell::RefCell;
use std::rc::Rc;

use slint::{ComponentHandle, Image, ModelRc, VecModel};
use warranty::record::{Status, Warranty};
use warranty::views::{self, FileHome, List};
use warranty_logic::phone::{ctx, jobs, today};
use warranty_logic::{act, count, fill, w};

use crate::{
    choose, colour, menu, on, say, say_undo, strings, AppPhone, ReceiptTileData, Ui, Undo, WCard,
    WClaim, WPair, WStat, WarrantyWindow,
};

fn soon(st: &Ui) -> i64 {
    let t = st.t();
    t.state.prefs.soon_days(&t.state.server.household())
}

/// A thumbnail of a photo kept by its hash (made once, then kept by the store).
pub(crate) fn thumb(st: &Ui, hash: &str) -> Option<Image> {
    let h = plenty_model::source::FileHash::parse(hash)?;
    let side = plenty_ui::receipts::THUMB_SIDE;
    let t = st.t();
    let bytes = match t.store.thumb(&h, side) {
        Some(b) => b,
        None => {
            let mut f = t.store.open_kept(&h).ok()?;
            let mut all = Vec::new();
            std::io::Read::read_to_end(&mut f, &mut all).ok()?;
            let b = plenty_ui::receipts::photo_thumbnail(&all, side)?;
            let _ = t.store.keep_thumb(&h, side, &b);
            b
        }
    };
    drop(t);
    crate::picture_image(&bytes, side).map(|(i, _, _)| i)
}

fn icon(name: &str) -> Image {
    plenty_ui::icons::svg(name)
        .and_then(|b| Image::load_from_svg_data(b).ok())
        .unwrap_or_default()
}

thread_local! {
    /// PDFs whose first page is being drawn (or couldn't be), so each is asked for once.
    static PDF_ASKED: std::cell::RefCell<std::collections::HashSet<String>> =
        std::cell::RefCell::new(std::collections::HashSet::new());
}

/// A PDF's thumbnail (handover §6.4, "the PDF's first page"): kept by its hash once drawn. The first time it's drawn
/// away from the screen by Android's own PDF reader and kept, then the screen shows it.
fn pdf_thumb(st: &Ui, phone: &dyn AppPhone, hash: &str) -> Option<Image> {
    let h = plenty_model::source::FileHash::parse(hash)?;
    let side = plenty_ui::receipts::THUMB_SIDE;
    let (kept, path) = {
        let t = st.t();
        (t.store.thumb(&h, side), t.store.kept_path(&h))
    };
    if let Some(b) = kept {
        return crate::picture_image(&b, side).map(|(i, _, _)| i);
    }
    // not on this phone yet (still coming from the server), or already asked
    if !path.exists() || !PDF_ASKED.with(|a| a.borrow_mut().insert(hash.to_string())) {
        return None;
    }
    let k = st.k.clone();
    phone.pdf_first_page(
        path,
        side * 2,
        Box::new(move |got| {
            let Some((wd, ht, px)) = got else { return };
            let Some(page) = plenty_ui::picture::Picture::from_argb(wd, ht, px) else {
                return;
            };
            let Ok(b) = plenty_ui::receipts::thumbnail(&page, side).to_jpeg(80) else {
                return;
            };
            if crate::kept::lock(&k).store.keep_thumb(&h, side, &b).is_ok() {
                crate::kept::refresh_ui();
            }
        }),
    );
    None
}

/// A receipt tile for the shared grid.
pub(crate) fn tile_data(
    st: &Ui,
    phone: &dyn AppPhone,
    t: &views::Tile<'_>,
    selected: bool,
) -> ReceiptTileData {
    let tile = plenty_ui::receipts::Tile::new(&t.title, &t.line, &t.badge, &t.spoken, &t.file.mime);
    let th = if t.file.is_image() {
        thumb(st, &t.file.hash)
    } else if t.file.is_pdf() {
        pdf_thumb(st, phone, &t.file.hash)
    } else {
        None
    };
    ReceiptTileData {
        title: tile.title.into(),
        line: tile.line.into(),
        badge: tile.badge.into(),
        spoken: tile.spoken.into(),
        has_thumb: th.is_some(),
        thumb: th.unwrap_or_default(),
        icon: icon(tile.icon),
        selected,
    }
}

fn card_of(st: &Ui, x: &Warranty, today: jiff::civil::Date, soon: i64, heading: &str) -> WCard {
    let c = views::card(x, today, soon);
    let pic = x.photo().and_then(|a| thumb(st, &a.hash));
    WCard {
        id: x.id.clone().into(),
        heading: heading.into(),
        name: c.name.into(),
        sub: c.sub.into(),
        left: c.left.into(),
        colour: colour(c.status.colour()),
        extra: c.extra.join(" · ").into(),
        archived: c.archived,
        has_picture: pic.is_some(),
        picture: pic.unwrap_or_default(),
        selected: st.selected.contains(&x.id),
        spoken: c.spoken.into(),
    }
}

fn claim_of(st: &Ui, r: &views::ClaimRow<'_>, heading: &str) -> WClaim {
    let key = format!("{}/{}", r.warranty.id, r.claim.id);
    let status = warranty::say::claim_status(&r.claim.status);
    let title = warranty::say::name_of(r.warranty);
    WClaim {
        wid: r.warranty.id.clone().into(),
        cid: r.claim.id.clone().into(),
        heading: heading.into(),
        spoken: format!("{title}, {}, {status}. {}", r.line, r.chase).into(),
        title: title.into(),
        line: r.line.clone().into(),
        status: status.into(),
        colour: colour(warranty::say::claim_colour(&r.claim.status)),
        chase: r.chase.clone().into(),
        selected: st.selected.contains(&key),
    }
}

fn clear_empty(win: &WarrantyWindow) {
    win.set_empty_title("".into());
    win.set_empty_second("".into());
    win.set_nothing("".into());
}

/// Shows the tabs at the chosen one.
pub(crate) fn show_main(win: &WarrantyWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let tab = win.get_tab().clamp(0, 3) as usize;
    win.set_screen(0);
    win.set_across(plenty_ui::receipts::across(
        (win.window().size().width as f32 / win.window().scale_factor()).max(1.0),
    ) as i32);
    clear_empty(win);
    let c = ctx(phone);
    let today = c.today;
    let (all, own) = {
        let t = st.t();
        (t.warranties(&c), t.receipts(&c))
    };
    let q = st.query.get(tab).cloned().unwrap_or_default();
    win.set_main_search(q.clone().into());
    win.set_selecting(!st.selected.is_empty());
    win.set_select_count(count("wr_select_count", st.selected.len() as i64).into());
    let soon = soon(st);
    match tab {
        0 => {
            let (sort, filter) = {
                let t = st.t();
                (t.state.prefs.sort(), t.state.prefs.filter())
            };
            win.set_main_title(w("wr_tab_warranties").into());
            win.set_main_sub(views::warranty_count(&all).into());
            win.set_searchable(!all.is_empty());
            win.set_search_hint(w("wr_search").into());
            win.set_chips(strings(
                warranty::settings::FILTERS
                    .iter()
                    .map(|f| views::chip_name(f))
                    .collect(),
            ));
            win.set_chip(
                warranty::settings::FILTERS
                    .iter()
                    .position(|f| *f == filter)
                    .unwrap_or(0) as i32,
            );
            win.set_has_sort(!all.is_empty());
            win.set_has_add(!all.is_empty());
            win.set_add_label(w("wr_add_warranty").into());
            let mut cards = Vec::new();
            match views::warranty_list(&all, &filter, &q, &sort, today, soon) {
                List::Empty => {
                    win.set_empty_title(w("wr_empty_title").into());
                    win.set_empty_line(w("wr_empty_text").into());
                    win.set_empty_button(w("wr_add_warranty").into());
                    win.set_empty_second(w("wr_import_title").into());
                }
                List::NoMatch => win.set_nothing(w("wr_nothing_here_text").into()),
                List::Groups(groups) => {
                    for g in groups {
                        for (i, x) in g.items.iter().enumerate() {
                            let h = if i == 0 { g.heading.as_str() } else { "" };
                            cards.push(card_of(st, x, today, soon, h));
                        }
                    }
                }
            }
            win.set_cards(ModelRc::new(VecModel::from(cards)));
            win.set_select_actions(strings(views::selection_actions("warranties", true)));
        }
        1 => {
            let chip = st.t().state.own.claim_chip.clone();
            let rows = views::claim_rows(&all, &chip, &q);
            win.set_main_title(w("wr_tab_claims").into());
            win.set_main_sub(views::open_claim_count(&all).into());
            win.set_searchable(true);
            win.set_search_hint(w("wr_search_claims").into());
            win.set_chips(strings(
                views::CLAIM_CHIPS
                    .iter()
                    .map(|c| views::chip_name(c))
                    .collect(),
            ));
            win.set_chip(
                views::CLAIM_CHIPS
                    .iter()
                    .position(|x| *x == chip)
                    .unwrap_or(0) as i32,
            );
            win.set_has_sort(false);
            win.set_has_add(!rows.is_empty());
            win.set_add_label(w("wr_add_claim").into());
            if rows.is_empty() && q.is_empty() {
                win.set_empty_title(
                    w(if chip == "open" {
                        "wr_no_open_claims"
                    } else {
                        "wr_no_claims"
                    })
                    .into(),
                );
                win.set_empty_line(w("wr_no_claims_text").into());
                win.set_empty_button(w("wr_add_claim").into());
            } else if rows.is_empty() {
                win.set_nothing(w("wr_nothing_here_text").into());
            }
            let mut last_open: Option<bool> = None;
            let mut out = Vec::new();
            st.shown_claims.clear();
            for r in &rows {
                let open = r.claim.is_open();
                let h = if chip == "all" && last_open != Some(open) {
                    w(if open {
                        "wr_chip_open"
                    } else {
                        "wr_chip_closed"
                    })
                } else {
                    String::new()
                };
                last_open = Some(open);
                out.push(claim_of(st, r, &h));
                st.shown_claims
                    .push((r.warranty.id.clone(), r.claim.id.clone()));
            }
            win.set_claims(ModelRc::new(VecModel::from(out)));
            win.set_select_actions(strings(views::selection_actions("claims", false)));
        }
        2 => {
            let chip = st.t().state.own.file_chip.clone();
            let m = st.money(phone);
            let (alone, on) = views::receipt_tiles(&all, &own, &chip, &q, &m.home, m.marks);
            win.set_main_title(w("wr_tab_receipts").into());
            win.set_main_sub(views::file_count(&all, &own).into());
            win.set_searchable(true);
            win.set_search_hint(w("wr_search_receipts").into());
            win.set_chips(strings(
                views::FILE_CHIPS
                    .iter()
                    .map(|c| views::file_chip_name(c))
                    .collect(),
            ));
            win.set_chip(
                views::FILE_CHIPS
                    .iter()
                    .position(|x| *x == chip)
                    .unwrap_or(0) as i32,
            );
            win.set_has_sort(false);
            win.set_has_add(true);
            win.set_add_label(w("wr_scan_receipt").into());
            win.set_own_label(w("wr_on_own").into());
            win.set_own_hint(w("wr_on_own_hint").into());
            win.set_on_label(w("wr_on_warranty").into());
            if alone.is_empty() && on.is_empty() && q.is_empty() {
                win.set_empty_title(w("wr_no_receipts").into());
                win.set_empty_line(w("wr_no_receipts_text").into());
                win.set_empty_button(w("wr_scan_receipt").into());
                win.set_has_add(false);
            } else if alone.is_empty() && on.is_empty() {
                win.set_nothing(w("wr_nothing_here_text").into());
            }
            st.shown_own = alone
                .iter()
                .filter_map(|t| match &t.home {
                    FileHome::Own(r) => Some(r.id.clone()),
                    _ => None,
                })
                .collect();
            st.shown_on = on
                .iter()
                .map(|t| match &t.home {
                    FileHome::Warranty(x) => (x.id.clone(), t.file.id.clone()),
                    FileHome::Claim(x, _) => (x.id.clone(), t.file.id.clone()),
                    FileHome::Own(r) => (r.id.clone(), t.file.id.clone()),
                })
                .collect();
            let own_tiles: Vec<ReceiptTileData> = alone
                .iter()
                .zip(st.shown_own.iter())
                .map(|(t, id)| tile_data(st, phone, t, st.selected.contains(id)))
                .collect();
            let on_tiles: Vec<ReceiptTileData> = on
                .iter()
                .map(|t| tile_data(st, phone, t, st.selected.contains(&t.file.id)))
                .collect();
            win.set_own_tiles(ModelRc::new(VecModel::from(own_tiles)));
            win.set_on_tiles(ModelRc::new(VecModel::from(on_tiles)));
            win.set_select_actions(strings(views::selection_actions(
                "receipts",
                !st.shown_own.is_empty(),
            )));
        }
        _ => {
            let m = st.money(phone);
            win.set_main_title(w("wr_tab_stats").into());
            win.set_main_sub("".into());
            win.set_searchable(false);
            win.set_chips(strings(Vec::new()));
            win.set_has_sort(false);
            win.set_has_add(false);
            match warranty::stats::page(&all, today, soon, &m.home, m.marks) {
                None => {
                    win.set_empty_title(w("wr_stats_empty").into());
                    win.set_empty_line(w("wr_stats_empty_text").into());
                    win.set_empty_button(w("wr_add_warranty").into());
                }
                Some(s) => {
                    let tiles: Vec<WStat> = s
                        .tiles
                        .iter()
                        .map(|t| WStat {
                            n: t.n.to_string().into(),
                            label: t.label.clone().into(),
                            colour: colour(t.colour),
                        })
                        .collect();
                    win.set_stat_tiles(ModelRc::new(VecModel::from(tiles)));
                    win.set_worth_label(w("wr_stat_worth").into());
                    win.set_worth(strings(s.worth.clone()));
                    win.set_worth_info(w("wr_stat_worth_info").into());
                    win.set_months_label(w("wr_stat_ending_year").into());
                    let top = s.months.iter().map(|(_, n)| *n).max().unwrap_or(0).max(1) as f32;
                    win.set_month_heights(ModelRc::new(VecModel::from(
                        s.months
                            .iter()
                            .map(|(_, n)| *n as f32 / top)
                            .collect::<Vec<f32>>(),
                    )));
                    win.set_month_labels(strings(
                        s.months.iter().map(|(l, n)| format!("{n}\n{l}")).collect(),
                    ));
                    win.set_months_spoken(s.months_spoken.clone().into());
                    let mut bars = Vec::new();
                    for (title, list) in [
                        ("wr_stat_by_category", &s.by_category),
                        ("wr_stat_by_store", &s.by_shop),
                        ("wr_stat_by_whose", &s.by_whose),
                        ("wr_stat_claims", &s.claims),
                    ] {
                        let top = list.iter().map(|(_, n)| *n).max().unwrap_or(0).max(1) as f32;
                        for (i, (label, n)) in list.iter().enumerate() {
                            bars.push(WPair {
                                heading: if i == 0 { w(title).into() } else { "".into() },
                                label: label.clone().into(),
                                value: n.to_string().into(),
                                frac: *n as f32 / top,
                            });
                        }
                    }
                    win.set_stat_bars(ModelRc::new(VecModel::from(bars)));
                    win.set_stat_foot(s.archived.into());
                }
            }
        }
    }
}

/// Opens a warranty's own screen.
pub(crate) fn open_warranty(win: &WarrantyWindow, st: &mut Ui, phone: &dyn AppPhone, id: &str) {
    st.warranty = Some(id.to_string());
    st.selected.clear();
    show_warranty(win, st, phone);
}

/// Shows the open warranty (or the list, when it's gone).
pub(crate) fn show_warranty(win: &WarrantyWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let c = ctx(phone);
    let Some(x) = st.warranty.clone().and_then(|id| st.t().warranty(&id, &c)) else {
        show_main(win, st, phone);
        return;
    };
    let today = c.today;
    let soon = soon(st);
    let m = st.money(phone);
    let joined = Ui::joined(phone);
    let status = x.status(today, soon);
    win.set_x_name(warranty::say::name_of(&x).into());
    win.set_x_whose(views::top_line(&x).into());
    win.set_x_can_edit(!x.place.view_only);
    let pic = x.photo().and_then(|a| thumb(st, &a.hash));
    win.set_x_has_picture(pic.is_some());
    win.set_x_picture(pic.unwrap_or_default());
    win.set_x_status(warranty::say::status(status).into());
    win.set_x_colour(colour(status.colour()));
    win.set_x_big(warranty::say::top_card(&x, today).into());
    win.set_x_ends(
        x.expires()
            .filter(|_| status != Status::Lifetime)
            .map(|d| fill("wr_ends_on", &[&warranty::dates::long(d)]))
            .unwrap_or_default()
            .into(),
    );
    win.set_x_brand(views::brand_model(&x).into());
    win.set_x_archived_line(
        if x.archived {
            w("wr_is_archived")
        } else {
            String::new()
        }
        .into(),
    );
    win.set_x_details_label(w("wr_details").into());
    let details: Vec<WPair> = views::details(&x, &m.home, m.marks)
        .into_iter()
        .map(|(l, v)| WPair {
            // a web page opens with a tap ("link")
            heading: if v.starts_with("https://") || v.starts_with("http://") {
                "link".into()
            } else {
                "".into()
            },
            label: l.into(),
            value: v.into(),
            frac: 0.0,
        })
        .collect();
    win.set_x_details(ModelRc::new(VecModel::from(details)));
    win.set_x_no_details(w("wr_no_details").into());
    let usual = {
        let t = st.t();
        t.state.prefs.remind_days(&t.state.server.household())
    };
    win.set_x_reminders_label(w("wr_reminders").into());
    let quiet = !x.lifetime
        && x.remind.as_ref().is_none_or(|d| !d.is_empty())
        && !phone.notifications_allowed();
    win.set_x_reminders(
        if quiet {
            format!(
                "{} · {}",
                warranty::remind::row(&x, &usual),
                w("wr_remind_allow")
            )
        } else {
            warranty::remind::row(&x, &usual)
        }
        .into(),
    );
    win.set_x_files_label(w("wr_files").into());
    win.set_x_no_files(w("wr_no_files").into());
    st.warranty_tiles.clear();
    let mut tiles = Vec::new();
    for a in &x.files {
        let t = views::tile(a, FileHome::Warranty(&x), &m.home, m.marks);
        tiles.push(tile_data(st, phone, &t, false));
        st.warranty_tiles.push((a.id.clone(), String::new()));
    }
    for cl in &x.claims {
        for a in &cl.files {
            let t = views::tile(a, FileHome::Claim(&x, cl), &m.home, m.marks);
            tiles.push(tile_data(st, phone, &t, false));
            st.warranty_tiles.push((a.id.clone(), cl.id.clone()));
        }
    }
    win.set_x_tiles(ModelRc::new(VecModel::from(tiles)));
    win.set_x_add_files(strings(
        warranty::record::KINDS
            .iter()
            .map(|k| fill("wr_add_x", &[&warranty::say::file_kind(k)]))
            .collect(),
    ));
    win.set_x_claims_label(w("wr_claims").into());
    let rows: Vec<WClaim> = views::claim_rows(std::slice::from_ref(&x), "all", "")
        .iter()
        .map(|r| {
            let mut c = claim_of(st, r, "");
            c.title = warranty::say::claim_status(&r.claim.status).into();
            c
        })
        .collect();
    win.set_x_claims(ModelRc::new(VecModel::from(rows)));
    win.set_x_no_claims(w("wr_no_claims_here").into());
    win.set_x_add_claim(w("wr_add_claim").into());
    let offset = warranty_logic::phone::tz(phone)
        .to_offset(
            jiff::Timestamp::from_millisecond(phone.now()).unwrap_or(jiff::Timestamp::UNIX_EPOCH),
        )
        .seconds()
        / 60;
    win.set_x_foot(views::foot(&x, joined, i64::from(offset)).into());
    win.set_screen(3);
}

fn current(st: &Ui, phone: &dyn AppPhone) -> Option<Warranty> {
    let id = st.warranty.clone()?;
    st.t().warranty(&id, &ctx(phone))
}

/// Add to calendar for the open warranty: Plenty Connect's calendar bridge, else the phone's calendar chooser.
pub(crate) fn add_to_calendar(win: &WarrantyWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let Some(x) = current(st, phone) else { return };
    let usual = {
        let t = st.t();
        t.state.prefs.remind_days(&t.state.server.household())
    };
    let Some(e) = warranty::calendar::warranty_event(&x, &usual) else {
        say(win, Some(w("wr_add_bought_date")));
        return;
    };
    let days = warranty::calendar::reminder_days(&x, &usual);
    if put_on_calendar(phone, &e) {
        say(
            win,
            Some(if e.added.is_empty() {
                count("wr_cal_added", days)
            } else {
                e.added.clone()
            }),
        );
    }
}

/// An event onto the person's calendar; true when it went straight on (Plenty Connect), false when the phone's
/// chooser took it over.
pub(crate) fn put_on_calendar(phone: &dyn AppPhone, e: &warranty::calendar::Event) -> bool {
    let start = warranty::calendar::utc_midnight(e.day);
    let bridge = plenty_sync::calendar_bridge::Event {
        title: e.title.clone(),
        start,
        end: start + 86_400_000,
        all_day: true,
        location: None,
        notes: Some(e.notes.clone()),
        reminder_minutes: Some(e.reminder_minutes),
    };
    if phone.calendar_on_server(&bridge) {
        return true;
    }
    let ne = plenty_shell::calendar::NewEvent {
        title: e.title.clone(),
        notes: e.notes.clone(),
        start,
        end: start + 86_400_000,
        all_day: true,
        ..Default::default()
    };
    phone.calendar_chooser(&ne, &w("wr_add_to_calendar"));
    false
}

/// Send its details: the words for an email to the shop.
pub(crate) fn details_text(st: &Ui, phone: &dyn AppPhone) -> Option<String> {
    let x = current(st, phone)?;
    let m = st.money(phone);
    Some(warranty::share::details(&x, &m.home, m.marks))
}

/// Shows the share sheet's choices.
pub(crate) fn show_sheet(win: &WarrantyWindow, st: &Ui) {
    let Some(s) = &st.sheet else { return };
    win.set_sh_title(w("wr_kept").into());
    win.set_sh_places(ModelRc::new(VecModel::from(
        s.place_rows()
            .into_iter()
            .map(|p| crate::SharePlace {
                title: p.title.into(),
                info: p.info.into(),
                on: p.on,
                warn: p.warn,
            })
            .collect::<Vec<_>>(),
    )));
    win.set_sh_family_note(s.family_note().unwrap_or_default().into());
    win.set_sh_people(ModelRc::new(VecModel::from(
        s.people_rows()
            .into_iter()
            .map(|p| crate::SharePerson {
                name: p.name.into(),
                sub: p.sub.into(),
                right: p.right,
                allow_off: p.allow_off,
            })
            .collect::<Vec<_>>(),
    )));
    win.set_sh_rights_info(w("plenty_share_rights_info").into());
    win.set_sh_off(w("plenty_share_off").into());
    win.set_sh_view(w("plenty_share_view").into());
    win.set_sh_edit(w("plenty_share_edit").into());
}

/// Opens the share sheet on a place (Where it's kept, Share on Plenty Connect).
pub(crate) fn open_sheet(
    win: &WarrantyWindow,
    st: &mut Ui,
    share: &str,
    phone_only: bool,
    joined: bool,
    for_form: bool,
) {
    let place = if phone_only {
        plenty_ui::share::Place::Device
    } else if warranty::sync::is_shared(share) {
        plenty_ui::share::Place::Family
    } else {
        plenty_ui::share::Place::Account
    };
    st.sheet = Some(plenty_ui::share::Sheet::new(
        Some(share),
        place,
        &st.people,
        joined,
        true,
        joined,
    ));
    st.sheet_for_form = for_form;
    show_sheet(win, st);
    win.set_dialog(12);
}

pub(crate) fn sheet_done(win: &WarrantyWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let Some(sheet) = st.sheet.take() else { return };
    let (share, place) = sheet.result();
    let local = place == plenty_ui::share::Place::Device;
    if st.sheet_for_form {
        crate::forms::place_chosen(win, st, phone, &share, local);
        return;
    }
    let Some(mut x) = current(st, phone) else {
        return;
    };
    x.place.share = share;
    x.place.phone_only = local;
    x.place.dirty = true;
    let _ = act::save(&st.t(), phone, &x);
    show_warranty(win, st, phone);
}

/// Bring it back from the bin (`w:<id>` or `b:<id>`).
pub(crate) fn bring_back(st: &mut Ui, phone: &dyn AppPhone, id: &str) -> bool {
    let mut t = st.t();
    if let Some(wid) = id.strip_prefix("w:") {
        return act::undo_delete(&mut t, phone, &[wid.to_string()]).is_ok();
    }
    if let Some(bid) = id.strip_prefix("b:") {
        return matches!(
            act::bring_back(&mut t, phone, bid),
            Ok(act::Back::OnWarranty(_) | act::Back::AsReceipt(_))
        );
    }
    false
}

/// Deletes warranties (or receipts on their own) to the bin with Undo.
pub(crate) fn delete(win: &WarrantyWindow, st: &mut Ui, phone: &dyn AppPhone, ids: Vec<String>) {
    let r = {
        let mut t = st.t();
        act::delete(&mut t, phone, &ids)
    };
    match r {
        Ok(words) => say_undo(win, st, &words, Undo::Deleted(ids)),
        Err(p) => say(win, Some(p.0)),
    }
}

/// A menu's item picked; false when the menu isn't one of these.
pub(crate) fn menu_picked(
    win: &WarrantyWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    what: &str,
    v: &str,
) -> bool {
    match what {
        "warranty" => {
            let Some(id) = st.warranty.clone() else {
                return true;
            };
            match v {
                "archive" | "unarchive" => {
                    {
                        let mut t = st.t();
                        let _ = act::archive(&mut t, phone, &id, v == "archive");
                    }
                    if v == "archive" {
                        say_undo(win, st, &w("wr_archived_done"), Undo::Archived(vec![id]));
                    }
                    show_warranty(win, st, phone);
                }
                "calendar" => add_to_calendar(win, st, phone),
                "copy" => {
                    let made = act::make_copy(&st.t(), phone, &id);
                    match made {
                        Ok(nid) => open_warranty(win, st, phone, &nid),
                        Err(p) => say(win, Some(p.0)),
                    }
                }
                "delete" => {
                    delete(win, st, phone, vec![id]);
                    st.warranty = None;
                    show_main(win, st, phone);
                }
                _ => {}
            }
            true
        }
        "share" => {
            let Some(x) = current(st, phone) else {
                return true;
            };
            match v {
                "connect" => open_sheet(win, st, &x.place.share, x.place.phone_only, true, false),
                // "Getting it ready…" first, then the work once it's on screen (0.20.4 said so)
                "nearby" => {
                    say(win, Some(w("wr_preparing")));
                    let x = x.clone();
                    slint::Timer::single_shot(std::time::Duration::from_millis(120), move || {
                        crate::with_app(move |win, st, phone| {
                            crate::files::send_nearby(win, st, phone, &x)
                        });
                    });
                }
                "details" => {
                    if let Some(text) = details_text(st, phone) {
                        phone.share_text(&w("wr_share_details"), &text);
                    }
                }
                "files" => crate::files::share_files_of(win, st, phone, &x),
                _ => {}
            }
            true
        }
        "sort" => {
            {
                let mut t = st.t();
                t.state
                    .prefs
                    .values
                    .insert("sort".into(), serde_json::json!(v));
                let _ = t.save_state();
            }
            show_main(win, st, phone);
            true
        }
        _ => false,
    }
}

/// A choice made; false when it isn't one of these.
pub(crate) fn chose(
    win: &WarrantyWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    what: &str,
    v: &str,
) -> bool {
    match what {
        "reminders" => {
            let Some(mut x) = current(st, phone) else {
                return true;
            };
            x.remind = if v == "usual" {
                None
            } else {
                Some(warranty::remind::parse(Some(v)).unwrap_or_default())
            };
            let _ = act::save(&st.t(), phone, &x);
            if x.remind.as_ref().is_some_and(|d| !d.is_empty()) && !phone.notifications_allowed() {
                phone.ask("notifications");
            }
            show_warranty(win, st, phone);
            true
        }
        "claim_on" => {
            crate::forms::open_claim(win, st, phone, v, None);
            true
        }
        _ => false,
    }
}

/// A confirm dialog's yes; false when it isn't one of these.
pub(crate) fn confirmed(
    _win: &WarrantyWindow,
    _st: &mut Ui,
    _phone: &dyn AppPhone,
    _what: &str,
) -> bool {
    false
}

fn undo(win: &WarrantyWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let Some(u) = st.undo.take() else { return };
    {
        let mut t = st.t();
        match u {
            Undo::Deleted(ids) => {
                let _ = act::undo_delete(&mut t, phone, &ids);
            }
            Undo::Part(bid) => {
                let _ = act::bring_back(&mut t, phone, &bid);
            }
            Undo::Archived(ids) => {
                for id in ids {
                    let _ = act::archive(&mut t, phone, &id, false);
                }
            }
        }
    }
    win.set_message("".into());
    crate::refresh(win, st, phone);
}

/// Long-press or tap while selecting: adds or takes away.
fn toggle_selected(win: &WarrantyWindow, st: &mut Ui, phone: &dyn AppPhone, key: String) {
    if let Some(p) = st.selected.iter().position(|s| *s == key) {
        st.selected.remove(p);
    } else {
        st.selected.push(key);
    }
    show_main(win, st, phone);
}

fn selection_action(win: &WarrantyWindow, st: &mut Ui, phone: &dyn AppPhone, i: usize) {
    let tab = win.get_tab();
    let list = match tab {
        0 => "warranties",
        1 => "claims",
        _ => "receipts",
    };
    let keys = views::selection_actions(list, !st.shown_own.is_empty());
    let Some(key) = keys.get(i).cloned() else {
        return;
    };
    let chosen = std::mem::take(&mut st.selected);
    let c = ctx(phone);
    match (tab, key.as_str()) {
        (0, "wr_archive") => {
            {
                let mut t = st.t();
                for id in &chosen {
                    let _ = act::archive(&mut t, phone, id, true);
                }
            }
            say_undo(win, st, &w("wr_archived_done"), Undo::Archived(chosen));
        }
        (0, "wr_delete") => delete(win, st, phone, chosen),
        (0, "wr_share") => {
            let all: Vec<Warranty> = chosen
                .iter()
                .filter_map(|id| st.t().warranty(id, &c))
                .collect();
            let m = st.money(phone);
            let text = all
                .iter()
                .map(|x| warranty::share::details(x, &m.home, m.marks))
                .collect::<Vec<_>>()
                .join("\n\n");
            phone.share_text(&w("wr_share_details"), &text);
        }
        (1, _) => {
            let mut last = None;
            for key in &chosen {
                if let Some((wid, cid)) = key.split_once('/') {
                    if let Ok(bid) = act::delete_claim(&st.t(), phone, wid, cid) {
                        last = Some(bid);
                    }
                }
            }
            if let Some(bid) = last {
                say_undo(win, st, &act::moved_words(chosen.len()), Undo::Part(bid));
            }
        }
        (_, "wr_put_on_warranty") => {
            if let Some(id) = chosen.iter().find(|id| st.shown_own.contains(id)).cloned() {
                crate::files::ask_which_warranty(win, st, phone, &id);
            }
        }
        (_, "wr_share") => crate::files::share_selected(win, st, phone, &chosen),
        (_, _) => crate::files::remove_selected(win, st, phone, &chosen),
    }
    show_main(win, st, phone);
}

pub(crate) fn wire(win: &WarrantyWindow, st: &Rc<RefCell<Ui>>, phone: &Rc<dyn AppPhone>) {
    on!(win, st, phone, on_tab_chosen, |_i| {
        let mut s = st.borrow_mut();
        s.selected.clear();
        show_main(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_main_shown, || {
        let mut s = st.borrow_mut();
        show_main(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_main_searched, |q| {
        let mut s = st.borrow_mut();
        let tab = win.get_tab().clamp(0, 3) as usize;
        if let Some(slot) = s.query.get_mut(tab) {
            *slot = q.to_string();
        }
        show_main(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_chip_chosen, |i| {
        let mut s = st.borrow_mut();
        let i = usize::try_from(i).unwrap_or(0);
        {
            let mut t = s.t();
            match win.get_tab() {
                0 => {
                    if let Some(f) = warranty::settings::FILTERS.get(i) {
                        t.state
                            .prefs
                            .values
                            .insert("filter".into(), serde_json::json!(f));
                    }
                }
                1 => {
                    if let Some(f) = views::CLAIM_CHIPS.get(i) {
                        t.state.own.claim_chip = (*f).into();
                    }
                }
                _ => {
                    if let Some(f) = views::FILE_CHIPS.get(i) {
                        t.state.own.file_chip = (*f).into();
                    }
                }
            }
            let _ = t.save_state();
        }
        show_main(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_sort_tapped, || {
        let mut s = st.borrow_mut();
        let now = s.t().state.prefs.sort();
        let items = warranty::settings::SORTS
            .iter()
            .map(|x| {
                let mut n = views::sort_name(x);
                if *x == now {
                    n = format!("✓ {n}");
                }
                (n, (*x).to_string(), false)
            })
            .collect();
        menu(&win, &mut s, "sort", items);
    });
    on!(win, st, phone, on_add_tapped, || {
        let mut s = st.borrow_mut();
        match win.get_tab() {
            1 => {
                let c = ctx(phone.as_ref());
                let all = s.t().warranties(&c);
                let list = views::claim_warranties(&all);
                if list.is_empty() {
                    say(&win, Some(w("wr_add_warranty_first")));
                    return;
                }
                let options = list
                    .iter()
                    .map(|x| (x.id.clone(), warranty::say::name_of(x)))
                    .collect();
                choose(&win, &mut s, "claim_on", &w("wr_claim_for"), options, "");
            }
            2 => {
                crate::files::start_adding(
                    &win,
                    &mut s,
                    phone.as_ref(),
                    crate::files::Target::Choose,
                    warranty::record::RECEIPT,
                );
                crate::files::offer_ways(&win, &mut s, phone.as_ref());
            }
            _ => crate::forms::open_form(&win, &mut s, phone.as_ref(), None),
        }
    });
    on!(win, st, phone, on_empty_second_tapped, || {
        let mut s = st.borrow_mut();
        s.nav = plenty_ui::shared::Nav::default();
        s.nav.open(plenty_ui::settings::ids::YOUR_DATA);
        crate::show_settings(&win, &s, phone.as_ref());
        win.set_screen(1);
    });
    on!(win, st, phone, on_select_close, || {
        let mut s = st.borrow_mut();
        s.selected.clear();
        show_main(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_select_action, |i| {
        let mut s = st.borrow_mut();
        selection_action(
            &win,
            &mut s,
            phone.as_ref(),
            usize::try_from(i).unwrap_or(0),
        );
    });
    on!(win, st, phone, on_card_opened, |id| {
        let mut s = st.borrow_mut();
        if s.selected.is_empty() {
            open_warranty(&win, &mut s, phone.as_ref(), &id);
        } else {
            toggle_selected(&win, &mut s, phone.as_ref(), id.to_string());
        }
    });
    on!(win, st, phone, on_card_held, |id| {
        let mut s = st.borrow_mut();
        toggle_selected(&win, &mut s, phone.as_ref(), id.to_string());
    });
    on!(win, st, phone, on_claim_opened, |i| {
        let mut s = st.borrow_mut();
        let Some((wid, cid)) = s
            .shown_claims
            .get(usize::try_from(i).unwrap_or(usize::MAX))
            .cloned()
        else {
            return;
        };
        if s.selected.is_empty() {
            crate::forms::open_claim(&win, &mut s, phone.as_ref(), &wid, Some(&cid));
        } else {
            toggle_selected(&win, &mut s, phone.as_ref(), format!("{wid}/{cid}"));
        }
    });
    on!(win, st, phone, on_claim_held, |i| {
        let mut s = st.borrow_mut();
        if let Some((wid, cid)) = s
            .shown_claims
            .get(usize::try_from(i).unwrap_or(usize::MAX))
            .cloned()
        {
            toggle_selected(&win, &mut s, phone.as_ref(), format!("{wid}/{cid}"));
        }
    });
    on!(win, st, phone, on_own_tapped, |i| {
        let mut s = st.borrow_mut();
        let Some(id) = s
            .shown_own
            .get(usize::try_from(i).unwrap_or(usize::MAX))
            .cloned()
        else {
            return;
        };
        if s.selected.is_empty() {
            crate::files::view_receipt(&win, &mut s, phone.as_ref(), &id);
        } else {
            toggle_selected(&win, &mut s, phone.as_ref(), id);
        }
    });
    on!(win, st, phone, on_own_held, |i| {
        let mut s = st.borrow_mut();
        if let Some(id) = s
            .shown_own
            .get(usize::try_from(i).unwrap_or(usize::MAX))
            .cloned()
        {
            toggle_selected(&win, &mut s, phone.as_ref(), id);
        }
    });
    on!(win, st, phone, on_on_tapped, |i| {
        let mut s = st.borrow_mut();
        let Some((wid, fid)) = s
            .shown_on
            .get(usize::try_from(i).unwrap_or(usize::MAX))
            .cloned()
        else {
            return;
        };
        if s.selected.is_empty() {
            crate::files::view_file(&win, &mut s, phone.as_ref(), &wid, &fid);
        } else {
            toggle_selected(&win, &mut s, phone.as_ref(), fid);
        }
    });
    on!(win, st, phone, on_on_held, |i| {
        let mut s = st.borrow_mut();
        if let Some((_, fid)) = s
            .shown_on
            .get(usize::try_from(i).unwrap_or(usize::MAX))
            .cloned()
        {
            toggle_selected(&win, &mut s, phone.as_ref(), fid);
        }
    });
    on!(win, st, phone, on_undo, || {
        let mut s = st.borrow_mut();
        undo(&win, &mut s, phone.as_ref());
    });
    // a warranty's own screen
    on!(win, st, phone, on_warranty_back, || {
        let mut s = st.borrow_mut();
        s.warranty = None;
        show_main(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_warranty_edit, || {
        let mut s = st.borrow_mut();
        let id = s.warranty.clone();
        crate::forms::open_form(&win, &mut s, phone.as_ref(), id.as_deref());
    });
    on!(win, st, phone, on_warranty_share, || {
        let mut s = st.borrow_mut();
        let Some(x) = current(&s, phone.as_ref()) else {
            return;
        };
        let mut items = Vec::new();
        if x.is_mine() && Ui::joined(phone.as_ref()) {
            items.push((w("wr_share_family"), "connect".to_string(), false));
        }
        items.push((w("wr_send_nearby"), "nearby".into(), false));
        items.push((w("wr_share_details"), "details".into(), false));
        if x.all_files().next().is_some() {
            items.push((w("wr_share_files"), "files".into(), false));
        }
        menu(&win, &mut s, "share", items);
    });
    on!(win, st, phone, on_warranty_more, || {
        let mut s = st.borrow_mut();
        let Some(x) = current(&s, phone.as_ref()) else {
            return;
        };
        let mut items = Vec::new();
        if !x.place.view_only {
            items.push(if x.archived {
                (w("wr_unarchive"), "unarchive".to_string(), false)
            } else {
                (w("wr_archive"), "archive".to_string(), false)
            });
        }
        items.push((w("wr_add_to_calendar"), "calendar".into(), false));
        if !x.place.view_only {
            items.push((w("wr_copy"), "copy".into(), false));
            items.push((w("wr_delete"), "delete".into(), true));
        }
        menu(&win, &mut s, "warranty", items);
    });
    on!(win, st, phone, on_warranty_picture, || {
        let mut s = st.borrow_mut();
        let Some(x) = current(&s, phone.as_ref()) else {
            return;
        };
        if let Some(a) = x.photo() {
            let fid = a.id.clone();
            crate::files::view_file(&win, &mut s, phone.as_ref(), &x.id, &fid);
        }
    });
    on!(win, st, phone, on_warranty_link, |url| {
        let _ = &st;
        phone.open_link(&url);
    });
    on!(win, st, phone, on_warranty_reminders, || {
        let mut s = st.borrow_mut();
        let Some(x) = current(&s, phone.as_ref()) else {
            return;
        };
        if x.place.view_only {
            return;
        }
        if x.lifetime {
            say(&win, Some(w("wr_remind_lifetime")));
            return;
        }
        // reminders on but notifications not allowed: the tap asks Android first
        if x.remind.as_ref().is_none_or(|d| !d.is_empty()) && !phone.notifications_allowed() {
            phone.ask("notifications");
            return;
        }
        let mut options = vec![("usual".to_string(), w("wr_remind_usual"))];
        for d in warranty::remind::OWN_CHOICES {
            let text = d.iter().map(i64::to_string).collect::<Vec<_>>().join(",");
            let words = if d.is_empty() {
                w("wr_remind_none")
            } else {
                warranty::say::reminders(d)
            };
            options.push((if d.is_empty() { "none".into() } else { text }, words));
        }
        let now = match &x.remind {
            None => "usual".to_string(),
            Some(d) if d.is_empty() => "none".into(),
            Some(d) => d.iter().map(i64::to_string).collect::<Vec<_>>().join(","),
        };
        choose(
            &win,
            &mut s,
            "reminders",
            &w("wr_remind_this"),
            options,
            &now,
        );
    });
    on!(win, st, phone, on_warranty_tile, |i| {
        let mut s = st.borrow_mut();
        let Some(wid) = s.warranty.clone() else {
            return;
        };
        if let Some((fid, _)) = s
            .warranty_tiles
            .get(usize::try_from(i).unwrap_or(usize::MAX))
            .cloned()
        {
            crate::files::view_file(&win, &mut s, phone.as_ref(), &wid, &fid);
        }
    });
    on!(win, st, phone, on_warranty_tile_held, |i| {
        let mut s = st.borrow_mut();
        let Some(wid) = s.warranty.clone() else {
            return;
        };
        if let Some((fid, _)) = s
            .warranty_tiles
            .get(usize::try_from(i).unwrap_or(usize::MAX))
            .cloned()
        {
            crate::files::view_file(&win, &mut s, phone.as_ref(), &wid, &fid);
        }
    });
    on!(win, st, phone, on_warranty_add_file, |i| {
        let mut s = st.borrow_mut();
        let Some(wid) = s.warranty.clone() else {
            return;
        };
        let kind = warranty::record::KINDS
            .get(usize::try_from(i).unwrap_or(0))
            .copied()
            .unwrap_or("receipt");
        crate::files::start_adding(
            &win,
            &mut s,
            phone.as_ref(),
            crate::files::Target::Warranty(wid),
            kind,
        );
        crate::files::offer_ways(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_warranty_claim, |i| {
        let mut s = st.borrow_mut();
        let Some(x) = current(&s, phone.as_ref()) else {
            return;
        };
        let rows = views::claim_rows(std::slice::from_ref(&x), "all", "");
        if let Some(r) = rows.get(usize::try_from(i).unwrap_or(usize::MAX)) {
            let cid = r.claim.id.clone();
            crate::forms::open_claim(&win, &mut s, phone.as_ref(), &x.id, Some(&cid));
        }
    });
    on!(win, st, phone, on_warranty_add_claim, || {
        let mut s = st.borrow_mut();
        if let Some(wid) = s.warranty.clone() {
            crate::forms::open_claim(&win, &mut s, phone.as_ref(), &wid, None);
        }
    });
    let _ = jobs::SYNC;
    let _ = today;
}
