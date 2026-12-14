//! The Stats page (handover §5.7, 0.20.4's `Stats.page`): four tiles, what's still covered is worth per currency,
//! the next 12 months, the bar rows (top 8 each) and the archived count. The numbers and words only; `plenty-ui`'s
//! chart pieces draw them.

use std::collections::HashMap;

use jiff::civil::Date;
use jiff::ToSpan;

use crate::money;
use crate::record::{Status, Warranty};
use crate::say;
use crate::words::{count, fill, w};

/// One of the four tiles.
#[derive(Debug, Clone, PartialEq)]
pub struct StatTile {
    /// The number.
    pub n: i64,
    /// Its words.
    pub label: String,
    /// Its colour.
    pub colour: u32,
}

/// A bar row: a label and a count.
pub type Bar = (String, i64);

/// The whole page.
#[derive(Debug, Clone, PartialEq)]
pub struct Stats {
    /// Covered (for life counted in) · Ending soon · Ended · Open claims.
    pub tiles: Vec<StatTile>,
    /// What's still covered cost, per currency, biggest first.
    pub worth: Vec<String>,
    /// The next 12 months: short month name and how many end in it.
    pub months: Vec<Bar>,
    /// What a screen reader hears for the months ("Dec: 1, Jan: 0, …").
    pub months_spoken: String,
    /// By category.
    pub by_category: Vec<Bar>,
    /// By shop.
    pub by_shop: Vec<Bar>,
    /// Whose.
    pub by_whose: Vec<Bar>,
    /// Claims by status.
    pub claims: Vec<Bar>,
    /// "2 archived, not counted".
    pub archived: String,
}

fn top8(map: HashMap<String, i64>) -> Vec<Bar> {
    let mut v: Vec<Bar> = map.into_iter().collect();
    v.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    v.truncate(8);
    v
}

/// The page; `None` when there's nothing to count ("Nothing to count yet").
pub fn page(all: &[Warranty], today: Date, soon: i64, home: &str, marks: bool) -> Option<Stats> {
    let live: Vec<&Warranty> = all.iter().filter(|x| !x.archived).collect();
    if live.is_empty() {
        return None;
    }
    let mut by: HashMap<Status, i64> = HashMap::new();
    for x in &live {
        *by.entry(x.status(today, soon)).or_default() += 1;
    }
    let n = |s: Status| by.get(&s).copied().unwrap_or(0);
    let open: i64 = live
        .iter()
        .map(|x| i64::try_from(x.open_claims()).unwrap_or(0))
        .sum();
    let tiles = vec![
        StatTile {
            n: n(Status::Active) + n(Status::Lifetime),
            label: w("wr_stat_covered"),
            colour: Status::Active.colour(),
        },
        StatTile {
            n: n(Status::Soon),
            label: w("wr_stat_soon"),
            colour: Status::Soon.colour(),
        },
        StatTile {
            n: n(Status::Expired),
            label: w("wr_stat_ended"),
            colour: Status::Expired.colour(),
        },
        StatTile {
            n: open,
            label: w("wr_stat_open_claims"),
            colour: Status::Soon.colour(),
        },
    ];
    let mut sums: HashMap<String, i64> = HashMap::new();
    for x in &live {
        if matches!(
            x.status(today, soon),
            Status::Active | Status::Soon | Status::Lifetime
        ) {
            if let Some(p) = x.price {
                let c = if x.currency.is_empty() {
                    home.to_string()
                } else {
                    x.currency.clone()
                };
                *sums.entry(c).or_default() += p;
            }
        }
    }
    let mut sums: Vec<(String, i64)> = sums.into_iter().collect();
    sums.sort_by_key(|s| std::cmp::Reverse(s.1));
    let worth = sums
        .iter()
        .map(|(c, s)| money::show(*s, c, home, marks))
        .collect();
    let first = today.first_of_month();
    let mut months = Vec::new();
    for i in 0..12 {
        let m = first.checked_add(i.months()).unwrap_or(first);
        let c = live
            .iter()
            .filter(|x| {
                x.expires()
                    .is_some_and(|e| e.year() == m.year() && e.month() == m.month())
            })
            .count();
        months.push((
            crate::dates::month_short(m).to_string(),
            i64::try_from(c).unwrap_or(0),
        ));
    }
    let months_spoken = months
        .iter()
        .map(|(m, c)| fill("wr_stat_month_spoken", &[m, &c.to_string()]))
        .collect::<Vec<_>>()
        .join(", ");
    let mut cat = HashMap::new();
    let mut shop = HashMap::new();
    let mut whose = HashMap::new();
    for x in &live {
        let c = if x.category.is_empty() {
            w("wr_no_category")
        } else {
            x.category.clone()
        };
        *cat.entry(c).or_default() += 1;
        if !x.vendor.is_empty() {
            *shop.entry(x.vendor.clone()).or_default() += 1;
        }
        let who = if x.is_mine() {
            if x.place.is_household() {
                w("wr_household")
            } else {
                w("wr_yours")
            }
        } else {
            x.place.owner.clone()
        };
        *whose.entry(who).or_default() += 1;
    }
    let mut claims = HashMap::new();
    for c in all.iter().flat_map(|x| x.claims.iter()) {
        *claims.entry(say::claim_status(&c.status)).or_default() += 1;
    }
    let archived = i64::try_from(all.len() - live.len()).unwrap_or(0);
    Some(Stats {
        tiles,
        worth,
        months,
        months_spoken,
        by_category: top8(cat),
        by_shop: top8(shop),
        by_whose: top8(whose),
        claims: top8(claims),
        archived: count("wr_stat_archived", archived),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::record::{Claim, Ctx};

    #[test]
    fn counts_and_worth() {
        let today = Date::new(2026, 12, 5).unwrap();
        let c = Ctx::new(today, 0, 1);
        let mk = |id: &str, ends: &str, price: Option<i64>, cur: &str, cat: &str| {
            let mut x = Warranty::new(id, &c);
            x.name = id.into();
            x.expires_on = ends.into();
            x.price = price;
            x.currency = cur.into();
            x.category = cat.into();
            x
        };
        let mut life = mk("pan", "", Some(20_000), "", "Kitchen");
        life.lifetime = true;
        let mut drill = mk("drill", "2025-01-01", Some(30_000), "", "Tools");
        drill.claims.push(Claim::new("k", &c));
        let mut old = mk("old", "2027-01-01", Some(1), "", "");
        old.archived = true;
        let all = vec![
            mk("wm", "2026-12-20", Some(114_900), "", "Laundry"),
            mk("tv", "2027-06-30", Some(100_000), "USD", "TV and audio"),
            life,
            drill,
            old,
        ];
        let s = page(&all, today, 30, "AUD", true).unwrap();
        assert_eq!(
            s.tiles.iter().map(|t| t.n).collect::<Vec<_>>(),
            [2, 1, 1, 1]
        );
        assert_eq!(s.worth, ["$1,349.00", "USD 1,000.00"]);
        assert_eq!(s.months[0], ("Dec".into(), 1));
        assert_eq!(s.months[6], ("Jun".into(), 1));
        assert_eq!(s.months[1], ("Jan".into(), 0));
        assert!(s.months_spoken.starts_with("Dec: 1, Jan: 0"));
        assert_eq!(s.by_whose, [("Yours".to_string(), 4)]);
        assert_eq!(s.claims, [("Submitted".to_string(), 1)]);
        assert_eq!(s.archived, "1 archived, not counted");
        assert!(page(&[], today, 30, "AUD", true).is_none());
    }
}
