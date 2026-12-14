//! Reminders (handover §8.2): days before a warranty ends (30 and 7 unless you or the household's admins pick
//! others), on the day it ends (or up to a week late, if the phone was off), and nudges about open claims, on the
//! chase-up day or every so many days. Each one is said once: a key per warranty, mark and end date, kept in
//! 0.20.4's forms (`<warranty id>:<end date>:<days>`, `…:ended`, `<warranty id>:claim:<claim id>:<round>`) so
//! nobody hears one twice after the update. Also the notifications' words and buttons (§6.5).

use std::collections::HashSet;

use jiff::civil::Date;

use crate::dates;
use crate::record::Warranty;
use crate::say;
use crate::words::{fill, w};

/// The days on offer in settings (0.20.4's).
pub const CHOICES: [i64; 8] = [90, 60, 30, 14, 7, 3, 1, 0];

/// The "Remind me" choices on Settings › Notifications (handover §7.5), the default `[30, 7]`.
pub const REMIND_ME: [&[i64]; 9] = [
    &[90, 30, 7],
    &[60, 30, 7],
    &[30, 7],
    &[30, 7, 0],
    &[30],
    &[14, 3],
    &[7, 1],
    &[0],
    &[],
];

/// A warranty's own reminders picker (handover §5.2), after "The usual".
pub const OWN_CHOICES: [&[i64]; 6] = [&[90, 30, 7], &[30, 7], &[60, 14], &[7, 1], &[0], &[]];

/// "Nudge about open claims": never, or every 7, 14 or 30 days.
pub const CLAIM_CHOICES: [i64; 4] = [0, 7, 14, 30];

/// The channel for warranties ending (default importance).
pub const CHANNEL_ENDING: &str = "warranty_ending";
/// The channel for claim nudges (low importance).
pub const CHANNEL_CLAIMS: &str = "warranty_claims";

/// Whole days from 0 to 365, biggest first, no repeats, 6 at most.
pub fn clean(days: &[i64]) -> Vec<i64> {
    let mut out: Vec<i64> = Vec::new();
    for d in days {
        if (0..=365).contains(d) && !out.contains(d) {
            out.push(*d);
        }
    }
    out.sort_unstable_by(|a, b| b.cmp(a));
    out.truncate(6);
    out
}

/// "30,7" (the settings file's `remind_days`) read; `None` when there's nothing to read.
pub fn parse(s: Option<&str>) -> Option<Vec<i64>> {
    let s = s?;
    Some(clean(
        &s.split(',')
            .filter_map(|p| p.trim().parse::<i64>().ok())
            .collect::<Vec<_>>(),
    ))
}

/// What a reminder is about.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// Before it ends.
    Ending,
    /// On the day it ended (or the first day after).
    Ended,
    /// A claim that's been open a while.
    Claim,
}

/// Something to tell the person about.
#[derive(Debug, Clone, PartialEq)]
pub struct Due {
    /// Said once: this key is remembered.
    pub key: String,
    /// The warranty.
    pub warranty_id: String,
    /// What it's about.
    pub kind: Kind,
    /// Days left (ending), days since (ended, negative or 0), or days the claim has been open.
    pub days: i64,
    /// The claim, for a claim nudge.
    pub claim_id: String,
}

/// The settings the daily check uses.
#[derive(Debug, Clone, PartialEq)]
pub struct Rules {
    /// The usual days before.
    pub days: Vec<i64>,
    /// "On the day it ends".
    pub expired: bool,
    /// Days between claim nudges (0: never).
    pub claim_days: i64,
}

/// What's due today. Only the nearest mark is said when more than one is due (a warranty added 5 days before its end
/// gets one "ends in 5 days", not three).
pub fn due(list: &[&Warranty], today: Date, rules: &Rules, told: &HashSet<String>) -> Vec<Due> {
    let mut out = Vec::new();
    for x in list {
        if x.archived || x.lifetime {
            continue;
        }
        if let Some(end) = x.expires() {
            let left = dates::days_between(today, end);
            let marks = x.remind.as_deref().unwrap_or(&rules.days);
            let hit = marks
                .iter()
                .copied()
                .filter(|m| (0..=*m).contains(&left))
                .min();
            let iso = dates::iso(end);
            if let Some(h) = hit {
                if h > 0 && left > 0 {
                    let key = format!("{}:{iso}:{h}", x.id);
                    if !told.contains(&key) {
                        out.push(Due {
                            key,
                            warranty_id: x.id.clone(),
                            kind: Kind::Ending,
                            days: left,
                            claim_id: String::new(),
                        });
                    }
                }
            }
            if (rules.expired && (-7..=0).contains(&left)) || (hit == Some(0) && left == 0) {
                let key = format!("{}:{iso}:ended", x.id);
                if !told.contains(&key) {
                    out.push(Due {
                        key,
                        warranty_id: x.id.clone(),
                        kind: Kind::Ended,
                        days: left,
                        claim_id: String::new(),
                    });
                }
            }
        }
        if rules.claim_days > 0 {
            for c in x.claims.iter().filter(|c| c.is_open()) {
                if let Some(d) = claim_due(x, c, today, rules.claim_days, told) {
                    out.push(d);
                }
            }
        }
    }
    out
}

fn claim_due(
    x: &Warranty,
    c: &crate::record::Claim,
    today: Date,
    every: i64,
    told: &HashSet<String>,
) -> Option<Due> {
    let since = dates::parse(&c.date, false)?;
    let waited = dates::days_between(since, today);
    let key = if let Some(follow) = dates::parse(&c.follow_up, false) {
        // on the chase-up day (or the first day after), then every `every` days while it's open
        let after = dates::days_between(follow, today);
        if after < 0 {
            return None;
        }
        let round = after / every;
        let base = format!("{}:claim:{}:follow:{}", x.id, c.id, dates::iso(follow));
        if round == 0 {
            base
        } else {
            format!("{base}:{round}")
        }
    } else {
        if waited < every {
            return None;
        }
        format!("{}:claim:{}:{}", x.id, c.id, waited / every)
    };
    (!told.contains(&key)).then(|| Due {
        key,
        warranty_id: x.id.clone(),
        kind: Kind::Claim,
        days: waited,
        claim_id: c.id.clone(),
    })
}

/// Which warranties remind you: yours, or (`whose` = "all") everything you can change.
pub fn whose<'a>(list: &'a [Warranty], whose: &str) -> Vec<&'a Warranty> {
    list.iter()
        .filter(|x| x.is_mine() || (whose == "all" && !x.place.view_only))
        .collect()
}

/// The keys to keep after a check: what was said before plus what's said now, for warranties still here (old ones
/// go, so the list stays small).
pub fn keep_told(told: &HashSet<String>, said: &[Due], ids: &HashSet<&str>) -> HashSet<String> {
    told.iter()
        .cloned()
        .chain(said.iter().map(|d| d.key.clone()))
        .filter(|k| ids.contains(k.split(':').next().unwrap_or("")))
        .collect()
}

/// Whether the daily check may say things now: a little after the hour chosen.
pub fn time_to_check(hour_now: i64, remind_hour: i64) -> bool {
    hour_now >= remind_hour
}

/// Minutes from `now` (hour and minute) until the next daily check, five past the hour chosen.
pub fn minutes_to_next(hour: i64, minute: i64, remind_hour: i64) -> i64 {
    let now = hour * 60 + minute;
    let next = remind_hour * 60 + 5;
    let m = if next > now {
        next - now
    } else {
        next + 24 * 60 - now
    };
    m.max(1)
}

/// A button on a notification (§6.5).
#[derive(Debug, Clone, PartialEq)]
pub struct Button {
    /// Its words.
    pub label: String,
    /// What it does: a place the app opens at ("claim-new:<id>"), or a job done without opening the app
    /// ("archive:<id>", "calendar:<id>").
    pub action: String,
    /// Whether the app opens for it.
    pub opens: bool,
}

/// A notification ready for the shell.
#[derive(Debug, Clone, PartialEq)]
pub struct Notice {
    /// Its id (0.20.4's: the key's Java hash, so it replaces the same one).
    pub id: i32,
    /// The channel.
    pub channel: &'static str,
    /// The title.
    pub title: String,
    /// The words under it.
    pub text: String,
    /// Where a tap opens ("warranty:<id>", "claim:<warranty id>:<claim id>").
    pub opens: String,
    /// Its buttons.
    pub buttons: Vec<Button>,
}

/// Java's `String.hashCode`.
pub fn java_hash(s: &str) -> i32 {
    s.encode_utf16()
        .fold(0i32, |h, c| h.wrapping_mul(31).wrapping_add(i32::from(c)))
}

/// The notification for something due (0.20.4's words, plus the buttons; none on a view-only warranty).
pub fn notice(d: &Due, x: &Warranty) -> Notice {
    let name = say::name_of(x);
    let end = x.expires().map(dates::day_month).unwrap_or_default();
    let can = !x.place.view_only;
    let button = |label: &str, action: String, opens: bool| Button {
        label: w(label),
        action,
        opens,
    };
    let (channel, title, text, opens, buttons) = match d.kind {
        Kind::Ending => {
            let key = if d.days == 1 {
                "wr_ends_in#one"
            } else {
                "wr_ends_in#other"
            };
            let mut b = Vec::new();
            if can {
                b.push(button(
                    "wr_btn_start_claim",
                    format!("claim-new:{}", x.id),
                    true,
                ));
                b.push(button(
                    "wr_btn_add_calendar",
                    format!("calendar:{}", x.id),
                    false,
                ));
            }
            (
                CHANNEL_ENDING,
                fill(key, &[&name, &d.days.to_string()]),
                fill("wr_ends_on_check", &[&end]),
                format!("warranty:{}", x.id),
                b,
            )
        }
        Kind::Ended => {
            let mut b = Vec::new();
            if can {
                b.push(button("wr_btn_archive", format!("archive:{}", x.id), false));
                b.push(button(
                    "wr_btn_start_claim",
                    format!("claim-new:{}", x.id),
                    true,
                ));
            }
            (
                CHANNEL_ENDING,
                fill("wr_ended_title", &[&name]),
                fill("wr_ended_text", &[&end]),
                format!("warranty:{}", x.id),
                b,
            )
        }
        Kind::Claim => {
            let key = if d.days == 1 {
                "wr_claim_waiting_text#one"
            } else {
                "wr_claim_waiting_text#other"
            };
            let place = format!("claim:{}:{}", x.id, d.claim_id);
            let b = if can {
                vec![button("wr_btn_update_claim", place.clone(), true)]
            } else {
                Vec::new()
            };
            (
                CHANNEL_CLAIMS,
                fill("wr_claim_waiting_title", &[&name]),
                fill(key, &[&d.days.to_string()]),
                place,
                b,
            )
        }
    };
    Notice {
        id: java_hash(&d.key),
        channel,
        title,
        text,
        opens,
        buttons,
    }
}

/// The reminder line on a warranty: "The usual · 30 and 7 days before", its own days, or "Covered for life: no
/// reminders".
pub fn row(x: &Warranty, usual: &[i64]) -> String {
    if x.lifetime {
        return w("wr_remind_lifetime");
    }
    match &x.remind {
        None => fill("wr_remind_usual_line", &[&say::reminders(usual)]),
        Some(own) => say::reminders(own),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::record::{Claim, Ctx, CANCELLED, RESOLVED};

    fn today() -> Date {
        Date::new(2026, 12, 5).unwrap()
    }
    fn ctx() -> Ctx {
        Ctx::new(today(), 0, 3)
    }
    fn wr(id: &str, ends: &str, remind: Option<Vec<i64>>) -> Warranty {
        let mut x = Warranty::new(id, &ctx());
        x.name = id.into();
        x.expires_on = ends.into();
        x.remind = remind;
        x
    }
    fn rules(days: &[i64], expired: bool, claim_days: i64) -> Rules {
        Rules {
            days: days.to_vec(),
            expired,
            claim_days,
        }
    }
    fn run(list: &[Warranty], t: Date, r: &Rules, told: &HashSet<String>) -> Vec<Due> {
        let refs: Vec<&Warranty> = list.iter().collect();
        due(&refs, t, r, told)
    }
    fn none() -> HashSet<String> {
        HashSet::new()
    }

    // 0.20.4's RemindersTest, as vectors
    #[test]
    fn the_nearest_mark_only() {
        let d = run(
            &[wr("a", "2026-12-10", None)],
            today(),
            &rules(&[30, 7], true, 14),
            &none(),
        );
        assert_eq!(d.len(), 1);
        assert_eq!(d[0].kind, Kind::Ending);
        assert_eq!(d[0].days, 5);
        assert_eq!(d[0].key, "a:2026-12-10:7");
    }

    #[test]
    fn said_once() {
        let list = [wr("a", "2026-12-25", None)];
        let first = run(&list, today(), &rules(&[30, 7], true, 0), &none());
        assert_eq!(first.len(), 1);
        let told: HashSet<String> = first.iter().map(|d| d.key.clone()).collect();
        assert!(run(&list, today(), &rules(&[30, 7], true, 0), &told).is_empty());
    }

    #[test]
    fn not_yet() {
        assert!(run(
            &[wr("a", "2027-06-01", None)],
            today(),
            &rules(&[30, 7], true, 0),
            &none()
        )
        .is_empty());
    }

    #[test]
    fn ended_on_the_day_and_up_to_a_week_after() {
        let d0 = run(
            &[wr("a", "2026-12-05", None)],
            today(),
            &rules(&[30, 7], true, 0),
            &none(),
        );
        assert_eq!(d0.iter().map(|d| d.kind).collect::<Vec<_>>(), [Kind::Ended]);
        assert_eq!(
            run(
                &[wr("a", "2026-11-30", None)],
                today(),
                &rules(&[30], true, 0),
                &none()
            )
            .len(),
            1
        );
        assert!(run(
            &[wr("a", "2026-11-01", None)],
            today(),
            &rules(&[30], true, 0),
            &none()
        )
        .is_empty());
        assert!(run(
            &[wr("a", "2026-12-05", None)],
            today(),
            &rules(&[30], false, 0),
            &none()
        )
        .is_empty());
        // "on the day" as a mark of its own says it even with the switch off
        assert_eq!(
            run(
                &[wr("a", "2026-12-05", Some(vec![0]))],
                today(),
                &rules(&[30], false, 0),
                &none()
            )
            .len(),
            1
        );
    }

    #[test]
    fn its_own_marks_and_none() {
        assert_eq!(
            run(
                &[wr("a", "2027-02-01", Some(vec![90]))],
                today(),
                &rules(&[7], true, 0),
                &none()
            )
            .len(),
            1
        );
        assert!(run(
            &[wr("a", "2026-12-06", Some(vec![]))],
            today(),
            &rules(&[7], false, 0),
            &none()
        )
        .is_empty());
    }

    #[test]
    fn archived_and_lifetime_are_quiet() {
        let mut a = wr("a", "2026-12-06", None);
        a.archived = true;
        let mut b = Warranty::new("b", &ctx());
        b.lifetime = true;
        assert!(run(&[a, b], today(), &rules(&[7], true, 14), &none()).is_empty());
    }

    fn claim(id: &str, date: &str, status: &str, follow: &str) -> Claim {
        let mut c = Claim::new(id, &ctx());
        c.date = date.into();
        c.status = status.into();
        c.follow_up = follow.into();
        c
    }

    #[test]
    fn claims_waiting() {
        let mut x = Warranty::new("c", &ctx());
        x.claims = vec![
            claim("k", "2026-11-01", "Submitted", ""),
            claim("z", "2026-01-01", RESOLVED, ""),
        ];
        let list = [x];
        let d = run(&list, today(), &rules(&[7], true, 14), &none());
        assert_eq!(d.len(), 1);
        assert_eq!(d[0].kind, Kind::Claim);
        assert_eq!(d[0].days, 34);
        assert_eq!(d[0].key, "c:claim:k:2");
        let told: HashSet<String> = d.iter().map(|d| d.key.clone()).collect();
        let next = |n: i64| today().checked_add(jiff::Span::new().days(n)).unwrap();
        assert!(run(&list, next(1), &rules(&[7], true, 14), &told).is_empty());
        assert_eq!(run(&list, next(8), &rules(&[7], true, 14), &told).len(), 1);
        // never when the nudge is off
        assert!(run(&list, today(), &rules(&[7], true, 0), &none()).is_empty());
    }

    #[test]
    fn a_chase_up_day() {
        let mut x = Warranty::new("c", &ctx());
        x.claims = vec![
            claim("k", "2026-12-01", "In Progress", "2026-12-03"),
            claim("q", "2026-10-01", CANCELLED, "2026-12-03"),
        ];
        let list = [x];
        // before the day: nothing, even though it's been open a while
        let d = run(
            &list,
            Date::new(2026, 12, 2).unwrap(),
            &rules(&[7], true, 14),
            &none(),
        );
        assert!(d.is_empty());
        // on the day, or the first day after
        let d = run(&list, today(), &rules(&[7], true, 14), &none());
        assert_eq!(d.len(), 1);
        assert_eq!(d[0].key, "c:claim:k:follow:2026-12-03");
        let told: HashSet<String> = d.iter().map(|d| d.key.clone()).collect();
        // then every 14 days while it's open
        let later = Date::new(2026, 12, 17).unwrap();
        let d2 = run(&list, later, &rules(&[7], true, 14), &told);
        assert_eq!(d2[0].key, "c:claim:k:follow:2026-12-03:1");
    }

    #[test]
    fn clean_marks() {
        assert_eq!(clean(&[7, 30, 7, -1, 0, 999]), [30, 7, 0]);
        assert_eq!(clean(&[1, 2, 3, 4, 5, 6, 7, 8]), [8, 7, 6, 5, 4, 3]);
        assert_eq!(parse(Some("30, 7")), Some(vec![30, 7]));
        assert_eq!(parse(None), None);
    }

    #[test]
    fn whose_reminds() {
        let c = ctx();
        let mine = Warranty::new("m", &c);
        let mut theirs = Warranty::new("t", &c);
        theirs.place.owner = "Sarah".into();
        let mut view = Warranty::new("v", &c);
        view.place.owner = "Dad".into();
        view.place.view_only = true;
        let list = [mine, theirs, view];
        let ids = |v: Vec<&Warranty>| v.iter().map(|x| x.id.clone()).collect::<Vec<_>>();
        assert_eq!(ids(whose(&list, "mine")), ["m"]);
        assert_eq!(ids(whose(&list, "all")), ["m", "t"]);
    }

    #[test]
    fn notices_and_buttons() {
        let mut x = wr("Washing machine", "2026-12-24", None);
        x.id = "w1".into();
        let d = Due {
            key: "w1:2026-12-24:7".into(),
            warranty_id: "w1".into(),
            kind: Kind::Ending,
            days: 7,
            claim_id: String::new(),
        };
        let n = notice(&d, &x);
        assert_eq!(n.title, "Washing machine: warranty ends in 7 days");
        assert_eq!(
            n.text,
            "It ends on 24 December. If anything's wrong with it, now's the time to claim."
        );
        assert_eq!(n.channel, CHANNEL_ENDING);
        assert_eq!(
            n.buttons
                .iter()
                .map(|b| b.label.as_str())
                .collect::<Vec<_>>(),
            ["Start a claim", "Add to calendar"]
        );
        assert_eq!(n.id, java_hash("w1:2026-12-24:7"));
        let ended = notice(
            &Due {
                kind: Kind::Ended,
                days: 0,
                ..d.clone()
            },
            &x,
        );
        assert_eq!(ended.title, "Washing machine: warranty ended");
        assert_eq!(ended.buttons[0].action, "archive:w1");
        assert!(!ended.buttons[0].opens);
        x.place.view_only = true;
        assert!(notice(&d, &x).buttons.is_empty());
        let one = notice(
            &Due {
                days: 1,
                ..d.clone()
            },
            &x,
        );
        assert_eq!(one.title, "Washing machine: warranty ends tomorrow");
        let c = notice(
            &Due {
                kind: Kind::Claim,
                days: 14,
                claim_id: "k".into(),
                ..d
            },
            &wr("Cordless drill kit", "", None),
        );
        assert_eq!(c.title, "Any news on the Cordless drill kit claim?");
        assert_eq!(c.text, "It's been open 14 days. Worth a call?");
        assert_eq!(c.channel, CHANNEL_CLAIMS);
    }

    #[test]
    fn told_keys_kept_small_and_times() {
        let told: HashSet<String> = ["a:x:7".to_string(), "gone:x:7".into()]
            .into_iter()
            .collect();
        let ids: HashSet<&str> = ["a"].into_iter().collect();
        let kept = keep_told(&told, &[], &ids);
        assert_eq!(kept.len(), 1);
        assert_eq!(minutes_to_next(8, 0, 9), 65);
        assert_eq!(minutes_to_next(10, 0, 9), 23 * 60 + 5);
        assert!(time_to_check(9, 9) && !time_to_check(8, 9));
        assert_eq!(java_hash("ab"), 3105);
    }

    #[test]
    fn rows() {
        let mut x = wr("a", "", None);
        assert_eq!(row(&x, &[30, 7]), "The usual · 30 and 7 days before");
        x.remind = Some(vec![7, 1]);
        assert_eq!(row(&x, &[30, 7]), "7 and 1 days before");
        x.lifetime = true;
        assert_eq!(row(&x, &[30, 7]), "Covered for life: no reminders");
    }
}
