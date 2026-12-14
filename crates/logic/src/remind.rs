//! The daily check (handover §8.2): once a day a little after the hour chosen, and whenever the app opens; each
//! reminder said once (the keys kept with the app's state, 0.20.4's kept by the takeover), with the notification
//! buttons of §6.5. The Archive button's job runs here without opening the app.

use std::collections::HashSet;

use warranty::remind::{self, Notice};

use crate::keep::{Kept, Problem};
use crate::phone::{ctx, hour, Phone};

/// Runs the check: shows what's due and remembers it. Returns what was shown.
pub fn check(k: &mut Kept, phone: &dyn Phone) -> Result<Vec<Notice>, Problem> {
    let h = k.state.server.household();
    if !remind::time_to_check(hour(phone), k.state.prefs.remind_hour(&h)) {
        return Ok(Vec::new());
    }
    let c = ctx(phone);
    let all = k.warranties(&c);
    let list = remind::whose(&all, &k.state.prefs.remind_whose());
    let due = remind::due(&list, c.today, &k.state.prefs.rules(&h), &k.state.told);
    if due.is_empty() {
        return Ok(Vec::new());
    }
    let mut shown = Vec::new();
    for d in &due {
        let Some(x) = all.iter().find(|x| x.id == d.warranty_id) else {
            continue;
        };
        let n = remind::notice(d, x);
        if phone.notifications_allowed() {
            phone.show(&n);
        }
        shown.push(n);
    }
    let ids: HashSet<&str> = all.iter().map(|x| x.id.as_str()).collect();
    k.state.told = remind::keep_told(&k.state.told, &due, &ids);
    k.save_state()?;
    phone.log(&format!("reminders: {} said", shown.len()));
    Ok(shown)
}

/// A notification button that works without opening the app (`archive:<id>`); returns the words to show briefly
/// ("Archived"), or None for a button that opens the app.
pub fn button(k: &mut Kept, phone: &dyn Phone, action: &str) -> Result<Option<String>, Problem> {
    if let Some(id) = action.strip_prefix("archive:") {
        crate::act::archive(k, phone, id, true)?;
        return Ok(Some(warranty::words::w("wr_archived_done")));
    }
    Ok(None)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fake::Fake;
    use warranty::record::Warranty;

    #[test]
    fn said_once_after_the_hour_and_archive_from_the_button() {
        let dir = tempfile::tempdir().unwrap();
        let mut k = Kept::open(dir.path()).unwrap();
        // 15 December 2026, 8 am in Brisbane (22:00 UTC the day before)
        let f = Fake::new(1_797_285_600_000, None);
        let c = ctx(&f);
        let mut x = Warranty::new("w1", &c);
        x.name = "Washing machine".into();
        x.expires_on = "2026-12-22".into();
        crate::act::save(&k, &f, &x).unwrap();
        // before 9 am: nothing yet
        assert!(check(&mut k, &f).unwrap().is_empty());
        f.now.set(f.now.get() + 2 * 3_600_000);
        let shown = check(&mut k, &f).unwrap();
        assert_eq!(shown.len(), 1);
        assert_eq!(shown[0].title, "Washing machine: warranty ends in 7 days");
        assert_eq!(f.shown.borrow().len(), 1);
        // said once, even after the app opens again
        assert!(check(&mut k, &f).unwrap().is_empty());
        let k2 = Kept::open(dir.path()).unwrap();
        assert!(k2.state.told.contains("w1:2026-12-22:7"));
        assert_eq!(
            button(&mut k, &f, "archive:w1").unwrap().as_deref(),
            Some("Archived")
        );
        assert!(k.warranty("w1", &c).unwrap().archived);
        assert_eq!(button(&mut k, &f, "claim-new:w1").unwrap(), None);
    }
}
