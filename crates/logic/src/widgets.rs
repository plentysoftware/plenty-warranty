//! The Ending soon widget (handover §6.6: up to six warranties not archived and not ended, ending soonest first, each
//! with its name and "Ends in 15 days" in its status colour; a + for Add a warranty; "Nothing ending soon" with none)
//! and the icon's three shortcuts (Add a warranty, Add a receipt, Find my product).

use plenty_shell::shortcut::{Shortcut, ShortcutIcon};
use plenty_shell::widget::{Backdrop, WidgetView};
use warranty::views;

use crate::keep::Kept;
use crate::phone::{ctx, Phone};
use crate::w;

/// The widget's layout (`res/layout/warranty_widget.xml`).
pub const LAYOUT: &str = "warranty_widget";
/// The widget's class (new in 0.21.0).
pub const CLASS: &str = "org.plentysoftware.warranty.EndingSoonWidget";
/// The most rows the layout holds.
pub const ROWS: usize = 6;
/// Where a widget row, a reminder or a shortcut opens a warranty.
pub fn place(id: &str) -> String {
    format!("warranty:{id}")
}

/// What the widget shows; `style` is Make it yours's Widget style (0 the app, 1 light, 2 dark).
pub fn widget(k: &Kept, phone: &dyn Phone, style: i32) -> WidgetView {
    let c = ctx(phone);
    let all = k.warranties(&c);
    let soon = k.state.prefs.soon_days(&k.state.server.household());
    let rows = views::widget_rows(&all, c.today, soon, ROWS);
    let backdrop = match style {
        1 => Backdrop::Light,
        2 => Backdrop::Dark,
        _ => Backdrop::App(crate::BAR),
    };
    let ink = if style == 1 { 0xFF16_1A1F } else { 0xFFFF_FFFF };
    let mut v = WidgetView::new(LAYOUT)
        .backdrop("widget_root", backdrop)
        .text("widget_title", &w("wr_widget_name"))
        .text_colour("widget_title", ink)
        .open("widget_title", "")
        .spoken("widget_add", &w("wr_add_warranty"))
        .open("widget_add", "add")
        .shown("widget_empty", rows.is_empty())
        .text("widget_empty", &w("wr_widget_none"))
        .text_colour("widget_empty", ink)
        .open("widget_empty", "");
    for i in 1..=ROWS {
        let slot = format!("row{i}");
        match rows.get(i - 1) {
            Some(r) => {
                v = v
                    .shown(&slot, true)
                    .text(&format!("{slot}_name"), &r.name)
                    .text_colour(&format!("{slot}_name"), ink)
                    .text(&format!("{slot}_left"), &r.left)
                    .text_colour(&format!("{slot}_left"), r.colour | 0xFF00_0000)
                    .spoken(&slot, &format!("{}, {}", r.name, r.left))
                    .open(&slot, &place(&r.id));
            }
            None => v = v.shown(&slot, false),
        }
    }
    v
}

/// The icon's shortcuts (handover §6.6): Add a warranty, Add a receipt (the scanner), Find my product.
pub fn shortcuts() -> Vec<Shortcut> {
    views::SHORTCUTS
        .iter()
        .map(|(id, words, opens)| {
            Shortcut::new(id, &w(words), opens).icon(ShortcutIcon::Drawable(format!("wr_sc_{id}")))
        })
        .collect()
}

/// After a change: the widget and shortcuts drawn again.
pub fn changed(phone: &dyn Phone) {
    phone.widgets_changed();
    phone.set_shortcuts(&shortcuts());
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fake::Fake;
    use warranty::record::Warranty;

    #[test]
    fn ending_soonest_first_and_the_shortcuts() {
        let dir = tempfile::tempdir().unwrap();
        let k = Kept::open(dir.path()).unwrap();
        let f = Fake::new(1_797_285_600_000, None);
        let c = ctx(&f);
        for (id, name, ends) in [
            ("a", "Kettle", "2027-06-01"),
            ("b", "Washing machine", "2026-12-24"),
            ("c", "Old phone", "2025-01-01"),
        ] {
            let mut x = Warranty::new(id, &c);
            x.name = name.into();
            x.expires_on = ends.into();
            k.save_warranty(&x, 1).unwrap();
        }
        let enc = widget(&k, &f, 0).encode().join("\n");
        let wm = enc.find("Washing machine").unwrap();
        let ke = enc.find("Kettle").unwrap();
        assert!(wm < ke);
        assert!(!enc.contains("Old phone"));
        assert!(enc.contains("warranty:b"));
        let s = shortcuts();
        assert_eq!(s.len(), 3);
        assert_eq!(s[1].place, "scan");
    }
}
