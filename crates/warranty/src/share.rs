//! Sharing one warranty (handover §5.2 Share, §9.4): Send to a phone nearby (`PLENTYWARRANTY1:` and a backup in
//! base64, its files only when they fit in 40 MB), and its details as words for an email to the shop.

use std::io::{Cursor, Read};

use base64::Engine;

use crate::backup;
use crate::dates;
use crate::money;
use crate::record::{Attachment, Place, Warranty};
use crate::say;
use crate::words::{fill, w};

/// What starts a warranty sent to a phone nearby.
pub const PREFIX: &str = "PLENTYWARRANTY1:";
/// The most a warranty sent with its files may carry (more: sent without them).
pub const SEND_MAX: i64 = 40 * 1024 * 1024;
/// The most a payload read back may be.
pub const MAX_PAYLOAD: usize = 64 * 1024 * 1024;

/// The text for Send to a phone nearby, and whether its files went too. Who it's shared with doesn't go.
pub fn send_text(
    x: &Warranty,
    files_size: i64,
    open: &mut backup::Opener<'_>,
) -> std::io::Result<(String, bool)> {
    let mut clean = x.clone();
    clean.place = Place {
        share: "private".into(),
        ..Place::default()
    };
    let with_files = files_size <= SEND_MAX;
    let mut buf = Cursor::new(Vec::new());
    let mut none = |_: &Attachment| -> Option<Box<dyn Read>> { None };
    if with_files {
        backup::write(&mut buf, &[&clean], &[], open)?;
    } else {
        backup::write(&mut buf, &[&clean], &[], &mut none)?;
    }
    let b64 = base64::engine::general_purpose::STANDARD.encode(buf.into_inner());
    Ok((format!("{PREFIX}{b64}"), with_files))
}

/// A payload's backup bytes, when the text is one.
pub fn read_text(text: &str) -> Option<Vec<u8>> {
    let body = text.trim().strip_prefix(PREFIX)?;
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(body)
        .ok()?;
    (bytes.len() <= MAX_PAYLOAD).then_some(bytes)
}

/// Its details as words: name, brand and model, serials, bought, from, price, warranty, ends, web page.
pub fn details(x: &Warranty, home: &str, marks: bool) -> String {
    let mut lines = vec![x.name.clone()];
    let bm = [x.brand.as_str(), x.model.as_str()]
        .iter()
        .filter(|s| !s.is_empty())
        .copied()
        .collect::<Vec<_>>()
        .join(" ");
    if !bm.is_empty() {
        lines.push(bm);
    }
    if !x.serials.is_empty() {
        lines.push(format!("{}: {}", w("wr_f_serials"), x.serials.join(", ")));
    }
    if let Some(d) = dates::parse(&x.purchase_date, false) {
        lines.push(format!("{}: {}", w("wr_f_bought"), dates::long(d)));
    }
    if !x.vendor.is_empty() {
        lines.push(format!("{}: {}", w("wr_f_store"), x.vendor));
    }
    if let Some(p) = x.price {
        lines.push(format!(
            "{}: {}",
            w("wr_f_price"),
            money::show(p, &x.currency, home, marks)
        ));
    }
    let len = say::length(x);
    if !len.is_empty() {
        lines.push(format!("{}: {len}", w("wr_f_length")));
    }
    if let Some(e) = x.expires() {
        lines.push(fill("wr_ends_on", &[&dates::long(e)]));
    }
    if !x.url.is_empty() {
        lines.push(x.url.clone());
    }
    lines.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::record::{Ctx, RECEIPT};
    use jiff::civil::Date;

    #[test]
    fn send_and_read_back() {
        let c = Ctx::new(Date::new(2026, 12, 5).unwrap(), 0, 2);
        let mut x = Warranty::new("w", &c);
        x.name = "Kettle".into();
        x.place.share = "household".into();
        x.place.remote = "dev.k".into();
        x.files
            .push(Attachment::new("f", "r.jpg", RECEIPT, "image/jpeg", 3));
        let mut open =
            |_: &Attachment| Some(Box::new(Cursor::new(b"abc".to_vec())) as Box<dyn Read>);
        let (text, with) = send_text(&x, 3, &mut open).unwrap();
        assert!(with);
        assert!(text.starts_with(PREFIX));
        let bytes = read_text(&text).unwrap();
        let mut files = 0;
        let back = backup::read_zip(
            Cursor::new(bytes),
            backup::MAX_FILE,
            &c,
            &mut |_: &str, _: &mut dyn Read| {
                files += 1;
                Ok(())
            },
        )
        .unwrap();
        assert_eq!(files, 1);
        assert_eq!(back.warranties[0].name, "Kettle");
        assert_eq!(back.warranties[0].place.share, "private");
        let (_, with) = send_text(&x, SEND_MAX + 1, &mut open).unwrap();
        assert!(!with);
        assert!(read_text("hello").is_none());
    }

    #[test]
    fn details_as_words() {
        let c = Ctx::new(Date::new(2026, 12, 5).unwrap(), 0, 2);
        let mut x = Warranty::new("w", &c);
        x.name = "Washing machine".into();
        x.brand = "LG".into();
        x.purchase_date = "2025-12-24".into();
        x.price = Some(114_900);
        x.years = 1;
        assert_eq!(
            details(&x, "AUD", true),
            "Washing machine\nLG\nBought: 24 December 2025\nPrice: $1,149.00\nWarranty: 1 year\nEnds 24 December 2026"
        );
    }
}
