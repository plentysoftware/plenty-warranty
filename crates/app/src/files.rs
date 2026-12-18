//! Files in and out (handover §5.2, §5.6, §6.1–§6.3): Take a photo (the phone's camera app), Choose a file (one or
//! several), Scan a receipt (Plenty Core's scanner, Warranty's four settings), receipts shared in from any app, the
//! "Which warranty?" picker (Not on a warranty yet, A new warranty, then yours), the viewer and its ⋮, Put it on a
//! warranty, Send to a phone nearby, and Your data's files (bring in, save out).

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Mutex;

use plenty_ui::picture::{self, Picture, Read};
use plenty_ui::receipts::{self, Item, Shows};
use plenty_ui::scan::{self, Quad, Settings};
use slint::{ComponentHandle, Image, ModelRc, VecModel};
use warranty::record::{Attachment, Receipt, Warranty, RECEIPT};
use warranty_logic::phone::ctx;
use warranty_logic::{act, fill, w};

use crate::{
    choose, hand_in, menu, on, say, say_undo, strings, taken_in, AppPhone, Picked, Ui, Undo,
    WarrantyWindow,
};

/// Where files being added go.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Target {
    /// Onto the form in hand.
    Form,
    /// Onto a warranty.
    Warranty(String),
    /// Onto the claim in hand.
    Claim,
    /// Ask "Which warranty?" afterwards.
    Choose,
}

/// Files being added.
#[derive(Debug, Clone)]
pub(crate) struct Adding {
    pub(crate) target: Target,
    pub(crate) kind: String,
    /// Kept already, waiting for "Which warranty?".
    pub(crate) waiting: Vec<Attachment>,
    /// A receipt on its own being put on a warranty.
    pub(crate) receipt: Option<String>,
}

/// The file in the viewer.
#[derive(Debug, Clone)]
pub(crate) struct Viewing {
    pub(crate) warranty: Option<String>,
    pub(crate) receipt: Option<String>,
    pub(crate) claim: String,
    pub(crate) file: Attachment,
    pub(crate) shows: Shows,
    pub(crate) view_only: bool,
}

/// The scan in hand.
struct Scanning {
    photo: Picture,
    quad: Quad,
    found: bool,
    pages: Vec<Picture>,
}

static SCAN: Mutex<Option<Scanning>> = Mutex::new(None);

fn scan_lock() -> std::sync::MutexGuard<'static, Option<Scanning>> {
    SCAN.lock().unwrap_or_else(|e| e.into_inner())
}

/// Starts adding files of `kind` to `target`.
pub(crate) fn start_adding(
    _win: &WarrantyWindow,
    st: &mut Ui,
    _phone: &dyn AppPhone,
    target: Target,
    kind: &str,
) {
    st.adding = Some(Adding {
        target,
        kind: kind.into(),
        waiting: Vec::new(),
        receipt: None,
    });
}

/// Offers the ways in: Scan a receipt (receipts), Take a photo, Choose a file.
pub(crate) fn offer_ways(win: &WarrantyWindow, st: &mut Ui, _phone: &dyn AppPhone) {
    let kind = st
        .adding
        .as_ref()
        .map(|a| a.kind.clone())
        .unwrap_or_default();
    let mut items = Vec::new();
    if kind == RECEIPT {
        items.push((w("wr_scan_receipt"), "scan".to_string(), false));
    }
    items.push((w("wr_take_photo"), "photo".into(), false));
    // a photo through Android's photo picker, which shows only the photos picked (Plenty Core 0.32.0)
    items.push((w("wr_choose_photo"), "pick_photo".into(), false));
    items.push((w("wr_choose_file"), "choose".into(), false));
    menu(win, st, "add_file", items);
}

/// The base of a scan's name: the warranty's, or "Receipt 14 December 2026".
fn scan_base(st: &Ui, phone: &dyn AppPhone) -> String {
    let c = ctx(phone);
    let named = match st.adding.as_ref().map(|a| &a.target) {
        Some(Target::Warranty(id)) => st.t().warranty(id, &c).map(|x| warranty::say::name_of(&x)),
        Some(Target::Form) => st
            .form
            .as_ref()
            .map(|f| f.x.name.clone())
            .filter(|n| !n.trim().is_empty()),
        _ => None,
    };
    named.unwrap_or_else(|| fill("wr_receipt_named", &[&warranty::dates::long(c.today)]))
}

/// Scan a receipt: the camera app, then the scanner.
pub(crate) fn scan(win: &WarrantyWindow, _st: &mut Ui, phone: &dyn AppPhone) {
    *scan_lock() = None;
    take_for_scan(win, phone, false);
}

fn take_for_scan(win: &WarrantyWindow, phone: &dyn AppPhone, keep_pages: bool) {
    let weak = win.as_weak();
    crate::with_camera(
        phone,
        Box::new(move |phone: &dyn AppPhone| {
            phone.take_photo(Box::new(move |got| {
                let Some(bytes) = got else { return };
                start_scan(weak, bytes, keep_pages);
            }));
        }),
    );
}

/// A photo in hand: made a phone-screen size to fit the corners on, edges looked for.
fn start_scan(weak: slint::Weak<WarrantyWindow>, bytes: Vec<u8>, keep_pages: bool) {
    let edges = EDGES.with(|e| *e.borrow());
    std::thread::spawn(move || {
        let photo = match picture::decode(
            &bytes,
            &Read {
                max_side: 2400,
                upright: true,
            },
        ) {
            Ok(p) => p,
            Err(e) => {
                let words = e.words().to_string();
                let _ = slint::invoke_from_event_loop(move || {
                    if let Some(win) = weak.upgrade() {
                        win.set_message(words.into());
                    }
                });
                return;
            }
        };
        let found = if edges {
            scan::find_edges(&photo)
        } else {
            None
        };
        let quad = found.unwrap_or_else(|| Quad::whole(photo.width, photo.height));
        {
            let mut guard = scan_lock();
            let pages = if keep_pages {
                guard.take().map(|s| s.pages).unwrap_or_default()
            } else {
                Vec::new()
            };
            *guard = Some(Scanning {
                photo,
                quad,
                found: found.is_some(),
                pages,
            });
        }
        let _ = slint::invoke_from_event_loop(move || {
            if let Some(win) = weak.upgrade() {
                show_scan(&win);
            }
        });
    });
}

thread_local! {
    /// Find the edges (Settings › Receipts), as the scanner starts.
    static EDGES: RefCell<bool> = const { RefCell::new(true) };
}

fn image_of(p: &Picture) -> Image {
    let px = p.to_rgba();
    Image::from_rgba8(
        slint::SharedPixelBuffer::<slint::Rgba8Pixel>::clone_from_slice(&px, p.width, p.height),
    )
}

fn show_scan(win: &WarrantyWindow) {
    let guard = scan_lock();
    let Some(s) = guard.as_ref() else { return };
    win.set_sc_photo(image_of(&s.photo));
    win.set_sc_width(s.photo.width as f32);
    win.set_sc_height(s.photo.height as f32);
    let c: Vec<f32> = s.quad.corners.iter().flat_map(|(x, y)| [*x, *y]).collect();
    win.set_sc_corners(ModelRc::new(VecModel::from(c)));
    let n = s.pages.len() + 1;
    win.set_sc_line(scan::title_line(n, n, s.found).into());
    win.set_sc_busy(false);
    win.set_screen(11);
}

fn scan_keep(win: &WarrantyWindow, st: &mut Ui, phone: &dyn AppPhone) {
    win.set_sc_busy(true);
    let pdf = st.t().state.prefs.scan_as() != "jpeg";
    let edges = st.t().state.prefs.scan_edges();
    let base = scan_base(st, phone);
    let weak = win.as_weak();
    std::thread::spawn(move || {
        let taken = scan_lock().take();
        let Some(s) = taken else { return };
        let mut pages = s.pages;
        pages.push(scan::clean(&scan::straighten(&s.photo, &s.quad, 0), false));
        let made = scan::finish(&pages, &Settings::warranty(pdf, edges), &base);
        let got: Vec<Picked> = match made {
            Ok(m) => m
                .into_iter()
                .map(|m| Picked {
                    bytes: m.bytes,
                    name: m.name,
                    mime: m.mime.to_string(),
                    address: String::new(),
                })
                .collect(),
            Err(e) => {
                let _ = slint::invoke_from_event_loop(move || {
                    if let Some(win) = weak.upgrade() {
                        win.set_sc_busy(false);
                        win.set_message(e.into());
                    }
                });
                return;
            }
        };
        hand_in(&weak, "scanned:", got);
    });
}

fn back_from_adding(win: &WarrantyWindow, st: &mut Ui, phone: &dyn AppPhone) {
    match st.adding.as_ref().map(|a| a.target.clone()) {
        Some(Target::Form) => {
            crate::forms::show_form(win, st, phone);
            win.set_screen(4);
        }
        Some(Target::Claim) => crate::forms::show_claim(win, st, phone),
        Some(Target::Warranty(_)) => crate::screens::show_warranty(win, st, phone),
        _ => crate::screens::show_main(win, st, phone),
    }
}

fn mime_of(f: &Picked) -> String {
    if !f.mime.is_empty() && f.mime != "application/octet-stream" {
        return f.mime.clone();
    }
    if let Some(m) = warranty::find::sniff_image(&f.bytes, "") {
        return m.to_string();
    }
    if f.bytes.starts_with(b"%PDF") {
        return "application/pdf".into();
    }
    warranty::record::mime_of(&f.name).to_string()
}

/// Files in hand (picked, photographed, scanned, shared in): kept by their hash, then put where they go.
pub(crate) fn take_files(
    win: &WarrantyWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    files: Vec<Picked>,
) {
    let c = ctx(phone);
    let Some(adding) = st.adding.clone() else {
        return;
    };
    let mut kept = Vec::new();
    for f in files {
        let mime = mime_of(&f);
        let name = if f.name.is_empty() {
            format!(
                "{}.{}",
                warranty::say::file_kind(&adding.kind),
                warranty::record::ext(&mime, "")
            )
        } else {
            f.name.clone()
        };
        match st.t().keep_file(
            &mut f.bytes.as_slice(),
            &c.new_id(),
            &name,
            &adding.kind,
            &mime,
        ) {
            Ok(a) => kept.push(a),
            Err(p) => say(win, Some(p.0)),
        }
    }
    if kept.is_empty() {
        back_from_adding(win, st, phone);
        return;
    }
    match adding.target {
        Target::Form => {
            if let Some(f) = st.form.as_mut() {
                f.x.files.extend(kept);
            }
            crate::forms::show_form(win, st, phone);
            win.set_screen(4);
        }
        Target::Claim => {
            if let Some(cl) = st.claim.as_mut() {
                cl.claim.files.extend(kept);
            }
            crate::forms::show_claim(win, st, phone);
        }
        Target::Warranty(id) => {
            let x = st.t().warranty(&id, &c);
            if let Some(mut x) = x {
                x.files.extend(kept);
                let _ = act::save(&st.t(), phone, &x);
                say(win, Some(w("wr_added_to_warranty")));
            }
            crate::screens::show_warranty(win, st, phone);
        }
        Target::Choose => {
            if let Some(a) = st.adding.as_mut() {
                a.waiting = kept;
            }
            which_warranty(win, st, phone);
        }
    }
}

/// "Which warranty?": Not on a warranty yet, A new warranty, then yours (newest changed first).
fn which_warranty(win: &WarrantyWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let c = ctx(phone);
    let all = st.t().warranties(&c);
    let mut options = Vec::new();
    if st.adding.as_ref().is_some_and(|a| a.receipt.is_none()) {
        options.push(("own".to_string(), w("wr_on_own")));
    }
    options.push((
        "new".to_string(),
        format!(
            "{} · {}",
            w("wr_new_warranty_from_file"),
            w("wr_new_warranty_from_file_info")
        ),
    ));
    for x in warranty::views::pick_warranties(&all) {
        options.push((x.id.clone(), warranty::say::name_of(x)));
    }
    choose(
        win,
        st,
        "which_warranty",
        &w("wr_which_warranty"),
        options,
        "",
    );
}

/// Put a receipt on its own on a warranty: the picker.
pub(crate) fn ask_which_warranty(
    win: &WarrantyWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    receipt_id: &str,
) {
    st.adding = Some(Adding {
        target: Target::Choose,
        kind: RECEIPT.into(),
        waiting: Vec::new(),
        receipt: Some(receipt_id.into()),
    });
    which_warranty(win, st, phone);
}

fn which_chosen(win: &WarrantyWindow, st: &mut Ui, phone: &dyn AppPhone, v: &str) {
    let Some(adding) = st.adding.take() else {
        return;
    };
    let c = ctx(phone);
    if let Some(rid) = adding.receipt {
        let r = {
            let mut t = st.t();
            act::put_on(&mut t, phone, &rid, if v == "new" { None } else { Some(v) })
        };
        match r {
            Ok((wid, words)) => {
                crate::screens::open_warranty(win, st, phone, &wid);
                say(win, Some(words));
                if v == "new" {
                    crate::forms::open_form(win, st, phone, Some(&wid));
                }
            }
            Err(p) => say(win, Some(p.0)),
        }
        return;
    }
    match v {
        "own" => {
            for a in adding.waiting {
                let mut r = Receipt::new(&c.new_id(), a, c.today, &c);
                let t = st.t();
                let place = t.state.prefs.new_place(&t.state.server.household());
                r.place.share = if place == "household" {
                    "household".into()
                } else {
                    "private".into()
                };
                r.place.phone_only = place == "phone";
                let _ = act::save_receipt(&t, phone, &r);
            }
            win.set_tab(2);
            crate::screens::show_main(win, st, phone);
        }
        "new" => {
            crate::forms::open_form(win, st, phone, None);
            if let Some(f) = st.form.as_mut() {
                f.x.files.extend(adding.waiting);
            }
            crate::forms::show_form(win, st, phone);
        }
        id => {
            let x = st.t().warranty(id, &c);
            if let Some(mut x) = x {
                let name = warranty::say::name_of(&x);
                x.files.extend(adding.waiting);
                let _ = act::save(&st.t(), phone, &x);
                crate::screens::open_warranty(win, st, phone, id);
                say(win, Some(fill("wr_put_on", &[&name])));
            }
        }
    }
}

/// Receipts (photos or PDFs, one or several) shared in from another app: "Which warranty?".
pub(crate) fn handed_in(
    win: &WarrantyWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    files: Vec<Picked>,
) {
    start_adding(win, st, phone, Target::Choose, RECEIPT);
    take_files(win, st, phone, files);
}

fn read_kept(st: &Ui, a: &Attachment) -> Option<Vec<u8>> {
    let h = plenty_model::source::FileHash::parse(&a.hash)?;
    let mut f = st.t().store.open_kept(&h).ok()?;
    let mut all = Vec::new();
    std::io::Read::read_to_end(&mut f, &mut all).ok()?;
    Some(all)
}

/// Opens a file in another app.
pub(crate) fn open_attachment_elsewhere(
    win: &WarrantyWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    a: &Attachment,
) {
    match read_kept(st, a) {
        Some(b) => {
            if let Err(e) = phone.open_elsewhere(&a.name, &a.mime, &b) {
                say(win, Some(e));
            }
        }
        None => say(win, Some(w("wr_file_not_here_yet"))),
    }
}

fn show_viewer(win: &WarrantyWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let Some(v) = st.viewer.clone() else { return };
    let c = ctx(phone);
    let m = st.money(phone);
    let x = v.warranty.as_ref().and_then(|id| st.t().warranty(id, &c));
    let r = v.receipt.as_ref().and_then(|id| st.t().receipt(id, &c));
    win.set_v_title(warranty::say::file_kind(&v.file.kind).into());
    win.set_v_sub(
        x.as_ref()
            .map(warranty::say::name_of)
            .or_else(|| r.as_ref().map(|r| r.shop.clone()))
            .unwrap_or_default()
            .into(),
    );
    win.set_v_open_label(receipts::open_elsewhere().into());
    win.set_v_waiting(receipts::not_here_yet().into());
    win.set_v_file_name(v.file.name.clone().into());
    win.set_v_file_size(warranty::say::size(v.file.size).into());
    win.set_v_has_menu(true);
    // the card under it: where it's from, and Go to the warranty (or Put it on a warranty)
    let tile = match (&x, &r) {
        (Some(x), _) => {
            let claim = x.claims.iter().find(|cl| cl.id == v.claim);
            match claim {
                Some(cl) => warranty::views::tile(
                    &v.file,
                    warranty::views::FileHome::Claim(x, cl),
                    &m.home,
                    m.marks,
                ),
                None => warranty::views::tile(
                    &v.file,
                    warranty::views::FileHome::Warranty(x),
                    &m.home,
                    m.marks,
                ),
            }
        }
        (None, Some(r)) => {
            warranty::views::tile(&v.file, warranty::views::FileHome::Own(r), &m.home, m.marks)
        }
        _ => return,
    };
    win.set_v_from(fill("wr_from", &[&tile.line]).into());
    win.set_v_card_button(
        w(if x.is_some() {
            "wr_go_to_warranty"
        } else {
            "wr_put_on_warranty"
        })
        .into(),
    );
    win.set_v_card_line(
        x.as_ref()
            .and_then(|x| x.claims.iter().find(|cl| cl.id == v.claim))
            .map(|cl| fill("wr_on_claim", &[&cl.number]))
            .unwrap_or_default()
            .into(),
    );
    let bytes = read_kept(st, &v.file);
    win.set_screen(10);
    let Some(bytes) = bytes else {
        win.set_v_shows(3);
        phone.run_job(warranty_logic::phone::jobs::SYNC, true);
        return;
    };
    match v.shows {
        Shows::Photo => match crate::picture_image(&bytes, 2400) {
            Some((img, wd, ht)) => {
                win.set_v_photo(img);
                win.set_v_aspect(ht as f32 / wd.max(1) as f32);
                win.set_v_shows(0);
            }
            None => win.set_v_shows(2),
        },
        Shows::Pdf => {
            win.set_v_shows(2);
            let weak = win.as_weak();
            phone.pdf_pages(
                bytes,
                1200,
                Box::new(move |got| {
                    let _ = slint::invoke_from_event_loop(move || {
                        let Some(win) = weak.upgrade() else { return };
                        if let Ok(pages) = got {
                            let images: Vec<Image> = pages
                                .iter()
                                .map(|(wd, ht, px)| crate::argb_image(px, *wd, *ht))
                                .collect();
                            let aspects: Vec<f32> = pages
                                .iter()
                                .map(|(wd, ht, _)| *ht as f32 / (*wd).max(1) as f32)
                                .collect();
                            win.set_v_page_line(receipts::pdf_line(1, images.len()).into());
                            win.set_v_pages(ModelRc::new(VecModel::from(images)));
                            win.set_v_page_aspects(ModelRc::new(VecModel::from(aspects)));
                            if win.get_screen() == 10 {
                                win.set_v_shows(1);
                            }
                        }
                    });
                }),
            );
        }
        Shows::Other => win.set_v_shows(2),
    }
}

/// Opens a file of a warranty (or one of its claims) in the viewer.
pub(crate) fn view_file(
    win: &WarrantyWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    wid: &str,
    fid: &str,
) {
    let Some(x) = st.t().warranty(wid, &ctx(phone)) else {
        return;
    };
    let mut found: Option<(Attachment, String)> = x
        .files
        .iter()
        .find(|a| a.id == fid)
        .map(|a| (a.clone(), String::new()));
    if found.is_none() {
        for cl in &x.claims {
            if let Some(a) = cl.files.iter().find(|a| a.id == fid) {
                found = Some((a.clone(), cl.id.clone()));
            }
        }
    }
    let Some((file, claim)) = found else { return };
    st.viewer = Some(Viewing {
        warranty: Some(wid.into()),
        receipt: None,
        claim,
        shows: Shows::of(&file.mime),
        file,
        view_only: x.place.view_only,
    });
    show_viewer(win, st, phone);
}

/// Opens a receipt on its own in the viewer.
pub(crate) fn view_receipt(win: &WarrantyWindow, st: &mut Ui, phone: &dyn AppPhone, rid: &str) {
    let Some(r) = st.t().receipt(rid, &ctx(phone)) else {
        crate::screens::show_main(win, st, phone);
        return;
    };
    st.viewer = Some(Viewing {
        warranty: None,
        receipt: Some(rid.into()),
        claim: String::new(),
        shows: Shows::of(&r.file.mime),
        view_only: r.place.view_only,
        file: r.file,
    });
    show_viewer(win, st, phone);
}

fn viewer_back(win: &WarrantyWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let v = st.viewer.take();
    match v.and_then(|v| v.warranty) {
        Some(_) if st.warranty.is_some() => crate::screens::show_warranty(win, st, phone),
        _ => crate::screens::show_main(win, st, phone),
    }
}

fn viewer_item(win: &WarrantyWindow, st: &mut Ui, phone: &dyn AppPhone, v: &str) {
    let Some(view) = st.viewer.clone() else {
        return;
    };
    let c = ctx(phone);
    match v {
        "elsewhere" => open_attachment_elsewhere(win, st, phone, &view.file),
        "what" => {
            let options = warranty::record::KINDS
                .iter()
                .map(|k| ((*k).to_string(), warranty::say::file_kind(k)))
                .collect();
            choose(
                win,
                st,
                "file_kind",
                &w("wr_change_kind"),
                options,
                &view.file.kind,
            );
        }
        "picture" => {
            if let Some(wid) = &view.warranty {
                let x = st.t().warranty(wid, &c);
                if let Some(mut x) = x {
                    x.cover = view.file.id.clone();
                    let _ = act::save(&st.t(), phone, &x);
                }
            }
        }
        "scan" => {
            if let Some(bytes) = read_kept(st, &view.file) {
                let target = match &view.warranty {
                    Some(wid) => Target::Warranty(wid.clone()),
                    None => Target::Choose,
                };
                start_adding(win, st, phone, target, &view.file.kind);
                *scan_lock() = None;
                start_scan(win.as_weak(), bytes, false);
            }
        }
        "details" => {
            if let Some(rid) = &view.receipt {
                crate::forms::open_receipt(win, st, phone, rid);
            }
        }
        "remove" => {
            if let Some(rid) = &view.receipt {
                crate::screens::delete(win, st, phone, vec![rid.clone()]);
            } else if let Some(wid) = &view.warranty {
                let r = act::remove_file(&st.t(), phone, wid, &view.file.id);
                match r {
                    Ok(bid) => say_undo(win, st, &w("wr_moved_to_bin"), Undo::Part(bid)),
                    Err(p) => say(win, Some(p.0)),
                }
            }
            let undo = st.undo.clone();
            viewer_back(win, st, phone);
            st.undo = undo;
        }
        _ => {}
    }
}

/// A file's kind changed (What is this file?).
fn kind_chosen(win: &WarrantyWindow, st: &mut Ui, phone: &dyn AppPhone, kind: &str) {
    let Some(mut view) = st.viewer.clone() else {
        return;
    };
    let c = ctx(phone);
    if let Some(wid) = &view.warranty {
        let x = st.t().warranty(wid, &c);
        if let Some(mut x) = x {
            for a in x
                .files
                .iter_mut()
                .chain(x.claims.iter_mut().flat_map(|cl| cl.files.iter_mut()))
            {
                if a.id == view.file.id {
                    a.kind = kind.into();
                }
            }
            let _ = act::save(&st.t(), phone, &x);
        }
    } else if let Some(rid) = &view.receipt {
        let r = st.t().receipt(rid, &c);
        if let Some(mut r) = r {
            r.file.kind = kind.into();
            let _ = act::save_receipt(&st.t(), phone, &r);
        }
    }
    view.file.kind = kind.into();
    st.viewer = Some(view);
    show_viewer(win, st, phone);
}

fn files_of(st: &Ui, list: &[&Attachment]) -> Vec<(String, String, Vec<u8>)> {
    list.iter()
        .filter_map(|a| read_kept(st, a).map(|b| (a.name.clone(), a.mime.clone(), b)))
        .collect()
}

/// Send its files.
pub(crate) fn share_files_of(
    win: &WarrantyWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    x: &Warranty,
) {
    let list: Vec<&Attachment> = x.all_files().collect();
    let files = files_of(st, &list);
    if let Err(e) = phone.share_files(&files) {
        say(win, Some(e));
    }
}

/// Share the selected files (Receipts tab).
pub(crate) fn share_selected(
    win: &WarrantyWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    ids: &[String],
) {
    let c = ctx(phone);
    let all = st.t().warranties(&c);
    let own = st.t().receipts(&c);
    let list: Vec<&Attachment> = all
        .iter()
        .flat_map(|x| x.all_files())
        .chain(own.iter().map(|r| &r.file))
        .filter(|a| ids.contains(&a.id))
        .collect();
    let mut wanted = files_of(st, &list);
    for r in own.iter().filter(|r| ids.contains(&r.id)) {
        if let Some(b) = read_kept(st, &r.file) {
            wanted.push((r.file.name.clone(), r.file.mime.clone(), b));
        }
    }
    if let Err(e) = phone.share_files(&wanted) {
        say(win, Some(e));
    }
}

/// Remove the selected files and receipts (to the bin with Undo).
pub(crate) fn remove_selected(
    win: &WarrantyWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    ids: &[String],
) {
    let c = ctx(phone);
    let own: Vec<String> = st
        .t()
        .receipts(&c)
        .into_iter()
        .map(|r| r.id)
        .filter(|id| ids.contains(id))
        .collect();
    if !own.is_empty() {
        crate::screens::delete(win, st, phone, own.clone());
    }
    let all = st.t().warranties(&c);
    let mut last = None;
    for x in &all {
        for a in x.all_files() {
            if ids.contains(&a.id) && !own.contains(&a.id) {
                if let Ok(bid) = act::remove_file(&st.t(), phone, &x.id, &a.id) {
                    last = Some(bid);
                }
            }
        }
    }
    if let Some(bid) = last {
        say_undo(win, st, &w("wr_moved_to_bin"), Undo::Part(bid));
    }
}

/// Send to a phone nearby: `PLENTYWARRANTY1:` in a QR code, or over the Wi-Fi, with its files under the limit.
pub(crate) fn send_nearby(win: &WarrantyWindow, st: &mut Ui, phone: &dyn AppPhone, x: &Warranty) {
    let size: i64 = x.all_files().map(|a| a.size.max(0)).sum();
    let r = {
        let t = st.t();
        let mut open = |a: &Attachment| -> Option<Box<dyn std::io::Read>> {
            let h = plenty_model::source::FileHash::parse(&a.hash)?;
            let f = t.store.open_kept(&h).ok()?;
            Some(Box::new(f))
        };
        warranty::share::send_text(x, size, &mut open)
    };
    match r {
        Ok((text, with_files)) => {
            if !with_files {
                say(win, Some(w("wr_send_without_files")));
            }
            crate::send_once(win, phone, &w("wr_send_nearby"), &text);
        }
        Err(_) => say(win, Some(w("wr_went_wrong"))),
    }
}

/// A code scanned in Transfer between devices: a warranty sent from a phone nearby, or a whole copy over the Wi-Fi.
pub(crate) fn received_code(win: &WarrantyWindow, st: &mut Ui, phone: &dyn AppPhone, code: &str) {
    if let Some(bytes) = warranty::share::read_text(code) {
        let m = st.money(phone);
        let r = warranty_logic::data::bring_in(&st.t(), phone, &bytes, &m);
        say(win, Some(r.unwrap_or_else(|e| e)));
        crate::screens::show_main(win, st, phone);
        return;
    }
    let Some(offer) = plenty_backup::lan::Offer::parse(code) else {
        say(win, Some(w("plenty_move_not_understood")));
        return;
    };
    let weak = win.as_weak();
    std::thread::spawn(move || {
        let mut got = Vec::new();
        match plenty_backup::lan::receive(&offer, &mut got) {
            Ok(()) => hand_in(
                &weak,
                "import:",
                vec![Picked {
                    bytes: got,
                    ..Picked::default()
                }],
            ),
            Err(e) => {
                let words = e.to_string();
                let _ = slint::invoke_from_event_loop(move || {
                    if let Some(win) = weak.upgrade() {
                        win.set_message(words.into());
                    }
                });
            }
        }
    });
}

fn bring_in_files(win: &WarrantyWindow, _st: &mut Ui, _phone: &dyn AppPhone, files: Vec<Picked>) {
    // "Bringing them in…" first, then the work once it's on screen (0.20.4 said so; a big backup took a moment)
    say(win, Some(w("wr_importing")));
    slint::Timer::single_shot(std::time::Duration::from_millis(120), move || {
        crate::with_app(move |win, st, phone| {
            let m = st.money(phone);
            for f in files {
                let r = warranty_logic::data::bring_in(&st.t(), phone, &f.bytes, &m);
                say(win, Some(r.unwrap_or_else(|e| e)));
            }
        });
    });
}

/// Files handed back from a picker or the scanner.
pub(crate) fn file_in(win: &WarrantyWindow, st: &mut Ui, phone: &dyn AppPhone, tag: &str) {
    if tag == "found:" {
        crate::forms::found(win, st, phone);
        return;
    }
    let files = taken_in();
    match tag {
        "import:" | "first:" => bring_in_files(win, st, phone, files),
        "add:" | "scanned:" => take_files(win, st, phone, files),
        _ => {}
    }
}

/// Settings rows of Warranty's own in Your data; false when it isn't one.
pub(crate) fn settings_action(
    win: &WarrantyWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    id: &str,
) -> bool {
    match id {
        "wr_from_warracker" => crate::forms::open_warracker(win, st),
        "wr_from_sheet" | "wr_from_backup" | "choose_import" | "move_from_file" => {
            let weak = win.as_weak();
            phone.pick_file(
                "*/*",
                Box::new(move |got| {
                    if let Some(got) = got {
                        hand_in(&weak, "import:", vec![got]);
                    }
                }),
            );
        }
        // Choose what to export: which kind of file (a backup, the spreadsheet or the list on paper), then as each
        // of Save out's rows (the Pixel check, 15 Dec 2026: it went straight to a backup)
        "choose_export" => choose(
            win,
            st,
            "export_kind",
            &w("wr_export_pick_title"),
            ["wr_to_backup", "wr_to_sheet", "wr_to_pdf"]
                .iter()
                .map(|k| ((*k).to_string(), w(k)))
                .collect(),
            "wr_to_backup",
        ),
        "wr_to_sheet" | "wr_to_backup" | "wr_to_pdf" => {
            if phone.has_backup_password() && id != "wr_to_pdf" {
                st.pending_export = Some(id.into());
                crate::confirm(
                    win,
                    st,
                    "export_unlocked",
                    &w("wr_export_unlocked_title"),
                    &w("wr_export_unlocked_text"),
                    &w("wr_export_anyway"),
                    &w("cancel"),
                    false,
                );
            } else {
                export(win, st, phone, id);
            }
        }
        _ => return false,
    }
    true
}

fn export(win: &WarrantyWindow, st: &mut Ui, phone: &dyn AppPhone, id: &str) {
    let m = st.money(phone);
    let made = {
        let t = st.t();
        match id {
            "wr_to_sheet" => {
                let (n, b) = warranty_logic::data::sheet(&t, phone);
                Some((n, "text/csv".to_string(), b))
            }
            "wr_to_pdf" => {
                let (n, b) = warranty_logic::data::paper(&t, phone, &m);
                Some((n, "application/pdf".to_string(), b))
            }
            _ => warranty_logic::data::backup(&t, phone)
                .map(|(n, b)| (n, "application/zip".to_string(), b)),
        }
    };
    match made {
        Some((name, mime, bytes)) => crate::save_then_say(win, phone, &name, &mime, bytes),
        None => say(win, Some(w("wr_went_wrong"))),
    }
}

/// A confirm dialog's yes; false when it isn't one of these.
pub(crate) fn confirmed(
    win: &WarrantyWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    what: &str,
) -> bool {
    if what == "export_unlocked" {
        if let Some(id) = st.pending_export.take() {
            export(win, st, phone, &id);
        }
        return true;
    }
    false
}

/// A menu's item picked (adding a file, the viewer's ⋮, a claim's ⋮).
pub(crate) fn menu_picked(
    win: &WarrantyWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    what: &str,
    v: &str,
) {
    match what {
        "add_file" => {
            EDGES.with(|e| *e.borrow_mut() = st.t().state.prefs.scan_edges());
            match v {
                "scan" => scan(win, st, phone),
                "photo" => {
                    let weak = win.as_weak();
                    crate::with_camera(
                        phone,
                        Box::new(move |phone: &dyn AppPhone| {
                            phone.take_photo(Box::new(move |got| {
                                if let Some(bytes) = got {
                                    hand_in(
                                        &weak,
                                        "add:",
                                        vec![Picked {
                                            bytes,
                                            name: String::new(),
                                            mime: "image/jpeg".into(),
                                            address: String::new(),
                                        }],
                                    );
                                }
                            }));
                        }),
                    );
                }
                "pick_photo" => {
                    let weak = win.as_weak();
                    phone.pick_file(
                        "image/*",
                        Box::new(move |got| {
                            if let Some(p) = got {
                                hand_in(&weak, "add:", vec![p]);
                            }
                        }),
                    );
                }
                _ => {
                    let weak = win.as_weak();
                    phone.pick_files(
                        "*/*",
                        Box::new(move |got| {
                            if !got.is_empty() {
                                hand_in(&weak, "add:", got);
                            }
                        }),
                    );
                }
            }
        }
        "viewer" => viewer_item(win, st, phone, v),
        "claim" => crate::forms::claim_menu(win, st, phone, v),
        _ => {}
    }
}

pub(crate) fn words(win: &WarrantyWindow) {
    let [hint, turn, whole, add, again, keep] = scan::tool_words();
    win.set_sc_title(w("wr_scan_receipt").into());
    win.set_sc_hint(hint.into());
    win.set_sc_turn(turn.into());
    win.set_sc_whole(whole.into());
    win.set_sc_add(add.into());
    win.set_sc_again(again.into());
    win.set_sc_keep(keep.into());
    win.set_sc_corner_labels(strings(
        [
            "plenty_core_scan_corner_tl",
            "plenty_core_scan_corner_tr",
            "plenty_core_scan_corner_br",
            "plenty_core_scan_corner_bl",
        ]
        .iter()
        .map(|k| plenty_ui::words::word(k).to_string())
        .collect(),
    ));
}

pub(crate) fn wire(win: &WarrantyWindow, st: &Rc<RefCell<Ui>>, phone: &Rc<dyn AppPhone>) {
    on!(win, st, phone, on_scan_back, || {
        let mut s = st.borrow_mut();
        *scan_lock() = None;
        back_from_adding(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_scan_corner, |i, x, y| {
        let mut guard = scan_lock();
        let Some(s) = guard.as_mut() else { return };
        s.quad = s
            .quad
            .moved(i.max(0) as usize, (x, y), s.photo.width, s.photo.height);
        let c: Vec<f32> = s.quad.corners.iter().flat_map(|(x, y)| [*x, *y]).collect();
        win.set_sc_corners(ModelRc::new(VecModel::from(c)));
        let _ = (&st, &phone);
    });
    on!(win, st, phone, on_scan_turn, || {
        {
            let mut guard = scan_lock();
            let Some(s) = guard.as_mut() else { return };
            s.quad = s.quad.turned(s.photo.height);
            s.photo = scan::turn(&s.photo);
        }
        show_scan(&win);
    });
    on!(win, st, phone, on_scan_whole, || {
        {
            let mut guard = scan_lock();
            let Some(s) = guard.as_mut() else { return };
            s.quad = Quad::whole(s.photo.width, s.photo.height);
        }
        show_scan(&win);
    });
    on!(win, st, phone, on_scan_again, || {
        take_for_scan(&win, phone.as_ref(), true);
    });
    on!(win, st, phone, on_scan_add, || {
        {
            let mut guard = scan_lock();
            if let Some(s) = guard.as_mut() {
                let page = scan::clean(&scan::straighten(&s.photo, &s.quad, 0), false);
                s.pages.push(page);
            }
        }
        take_for_scan(&win, phone.as_ref(), true);
    });
    on!(win, st, phone, on_scan_keep, || {
        let mut s = st.borrow_mut();
        scan_keep(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_viewer_back, || {
        let mut s = st.borrow_mut();
        viewer_back(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_viewer_share, || {
        let s = st.borrow();
        if let Some(v) = s.viewer.clone() {
            match read_kept(&s, &v.file) {
                Some(b) => {
                    if let Err(e) =
                        phone.share_files(&[(v.file.name.clone(), v.file.mime.clone(), b)])
                    {
                        say(&win, Some(e));
                    }
                }
                None => say(&win, Some(w("wr_file_not_here_yet"))),
            }
        }
    });
    on!(win, st, phone, on_viewer_more, || {
        let mut s = st.borrow_mut();
        let Some(v) = s.viewer.clone() else { return };
        let items = receipts::menu(v.shows, v.receipt.is_some(), v.view_only)
            .into_iter()
            .map(|i| match i {
                Item::OpenElsewhere => (receipts::open_elsewhere(), "elsewhere".to_string(), false),
                Item::WhatIsIt => (w("wr_change_kind"), "what".into(), false),
                Item::UseAsPicture => (w("wr_use_as_picture"), "picture".into(), false),
                Item::ScanThis => (w("wr_scan_this"), "scan".into(), false),
                Item::Details => (w("wr_receipt_details"), "details".into(), false),
                Item::Remove => (w("wr_remove"), "remove".into(), true),
            })
            .collect();
        menu(&win, &mut s, "viewer", items);
    });
    on!(win, st, phone, on_viewer_elsewhere, || {
        let mut s = st.borrow_mut();
        if let Some(v) = s.viewer.clone() {
            open_attachment_elsewhere(&win, &mut s, phone.as_ref(), &v.file);
        }
    });
    on!(win, st, phone, on_viewer_card, || {
        let mut s = st.borrow_mut();
        let Some(v) = s.viewer.clone() else { return };
        if let Some(wid) = v.warranty {
            crate::screens::open_warranty(&win, &mut s, phone.as_ref(), &wid);
        } else if let Some(rid) = v.receipt {
            ask_which_warranty(&win, &mut s, phone.as_ref(), &rid);
        }
    });
}

/// A choice for files (which warranty, what kind of file); called from forms' and screens' choices.
pub(crate) fn chose(
    win: &WarrantyWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    what: &str,
    v: &str,
) -> bool {
    match what {
        "which_warranty" => which_chosen(win, st, phone, v),
        "file_kind" => kind_chosen(win, st, phone, v),
        "export_kind" => {
            settings_action(win, st, phone, v);
        }
        _ => return false,
    }
    true
}
