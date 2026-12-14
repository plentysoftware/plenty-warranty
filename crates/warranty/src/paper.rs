//! Your data's own formats (handover §7.5, §9.4): the file names, the list on paper's rows (A4, warranties that
//! aren't archived, A to Z: What with the serial, From, Bought, Ends, Price; "Made 14 December 2026 · 12
//! warranties"), and the "This file won't be locked" warning when a backup password is set. Plenty Core's PDF piece
//! draws the page.

use jiff::civil::Date;

use crate::dates;
use crate::money;
use crate::record::Warranty;
use crate::words::{fill, w};

/// The backup's name: `plenty-warranty-YYYY-MM-DD.zip`.
pub fn backup_name(today: Date) -> String {
    format!("plenty-warranty-{}.zip", dates::iso(today))
}

/// The spreadsheet's name.
pub fn sheet_name(today: Date) -> String {
    format!("warranties-{}.csv", dates::iso(today))
}

/// The list on paper's name: `warranties-YYYY-MM-DD.pdf`.
pub fn pdf_name(today: Date) -> String {
    format!("warranties-{}.pdf", dates::iso(today))
}

/// One row of the list on paper.
#[derive(Debug, Clone, PartialEq)]
pub struct Row {
    /// What · Bought · From · Ends · Price.
    pub cells: [String; 5],
    /// The small line under it: brand and model · Serial … · whose.
    pub extra: String,
}

/// The list on paper.
#[derive(Debug, Clone, PartialEq)]
pub struct Paper {
    /// "Warranties".
    pub title: String,
    /// "Made 14 December 2026 · 12 warranties".
    pub made: String,
    /// The column headings.
    pub heads: [String; 5],
    /// The rows.
    pub rows: Vec<Row>,
}

/// The list on paper for these warranties.
pub fn paper(all: &[Warranty], today: Date, home: &str, marks: bool) -> Paper {
    let mut list: Vec<&Warranty> = all.iter().filter(|x| !x.archived).collect();
    list.sort_by_key(|x| x.name.to_lowercase());
    let rows = list
        .iter()
        .map(|x| {
            let mut extra = Vec::new();
            let bm = [x.brand.as_str(), x.model.as_str()]
                .iter()
                .filter(|s| !s.is_empty())
                .copied()
                .collect::<Vec<_>>()
                .join(" ");
            if !bm.is_empty() {
                extra.push(bm);
            }
            if !x.serials.is_empty() {
                extra.push(fill("wr_pdf_serial", &[&x.serials.join(", ")]));
            }
            if !x.place.owner.is_empty() {
                extra.push(x.place.owner.clone());
            }
            Row {
                cells: [
                    x.name.clone(),
                    dates::parse(&x.purchase_date, false)
                        .map(dates::short)
                        .unwrap_or_default(),
                    x.vendor.clone(),
                    if x.lifetime {
                        w("wr_lifetime")
                    } else {
                        x.expires().map(dates::short).unwrap_or_default()
                    },
                    x.price
                        .map(|p| money::show(p, &x.currency, home, marks))
                        .unwrap_or_default(),
                ],
                extra: extra.join(" · "),
            }
        })
        .collect::<Vec<_>>();
    Paper {
        title: w("wr_pdf_title"),
        made: fill(
            "wr_pdf_made",
            &[&dates::long(today), &rows.len().to_string()],
        ),
        heads: [
            w("wr_pdf_what"),
            w("wr_pdf_bought"),
            w("wr_pdf_from"),
            w("wr_pdf_ends"),
            w("wr_pdf_price"),
        ],
        rows,
    }
}

/// The warning before saving an unlocked file while a backup password is set: title, words, and the button.
pub fn unlocked_warning() -> (String, String, String) {
    (
        w("wr_export_unlocked_title"),
        w("wr_export_unlocked_text"),
        w("wr_export_anyway"),
    )
}

/// What a bring-in added, in words ("Added 3 warranties").
pub fn added(n: usize) -> String {
    crate::words::count("wr_imported", i64::try_from(n).unwrap_or(0))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::record::Ctx;

    #[test]
    fn the_list_on_paper() {
        let today = Date::new(2026, 12, 14).unwrap();
        let c = Ctx::new(today, 0, 1);
        let mut a = Warranty::new("a", &c);
        a.name = "washing machine".into();
        a.brand = "LG".into();
        a.serials = vec!["SN1".into()];
        a.purchase_date = "2025-12-24".into();
        a.years = 1;
        a.price = Some(114_900);
        let mut b = Warranty::new("b", &c);
        b.name = "Cast iron pan".into();
        b.lifetime = true;
        let mut z = Warranty::new("z", &c);
        z.name = "Old".into();
        z.archived = true;
        let p = paper(&[a, b, z], today, "AUD", true);
        assert_eq!(p.made, "Made 14 December 2026 · 2 warranties");
        assert_eq!(p.rows[0].cells[0], "Cast iron pan");
        assert_eq!(p.rows[0].cells[3], "For life");
        assert_eq!(
            p.rows[1].cells,
            [
                "washing machine",
                "24 Dec 2025",
                "",
                "24 Dec 2026",
                "$1,149.00"
            ]
        );
        assert_eq!(p.rows[1].extra, "LG · Serial SN1");
        assert_eq!(p.heads[0], "What");
        assert_eq!(pdf_name(today), "warranties-2026-12-14.pdf");
        assert_eq!(backup_name(today), "plenty-warranty-2026-12-14.zip");
        assert_eq!(unlocked_warning().0, "This file won't be locked");
        assert_eq!(added(1), "Added 1 warranty");
    }
}
