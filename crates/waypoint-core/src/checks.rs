//! Things worth a look before you go: nights with nowhere to stay, clashes,
//! money falling due, free cancellation running out.

use jiff::civil::Date;

use crate::model::{Item, Kind, Status, Trip};

/// How soon a balance due counts as "soon".
pub const DUE_SOON_DAYS: i32 = 14;
/// How soon the end of free cancellation counts as "soon".
pub const CANCEL_SOON_DAYS: i32 = 7;
/// How soon a passport's renew-by reminder starts showing.
pub const RENEW_REMIND_DAYS: i32 = 60;
/// How soon a passport or visa reminder becomes pressing.
pub const PRESSING_DAYS: i32 = 14;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Severity {
    /// Needs doing.
    Act,
    /// Worth a look.
    Check,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Warning {
    /// Stays the same while the thing it's about does, so it can be
    /// marked OK: "noref:<item>", "nostay:<day>".
    pub key: String,
    pub severity: Severity,
    pub text: String,
    /// The day it's about, for jumping to the itinerary.
    pub day: Option<Date>,
    /// The items it's about, for opening them.
    pub items: Vec<String>,
}

fn w(
    key: String,
    severity: Severity,
    text: String,
    day: Option<Date>,
    items: Vec<String>,
) -> Warning {
    Warning {
        key,
        severity,
        text,
        day,
        items,
    }
}

/// A day as "Fri 14 May".
pub fn day_label(d: Date) -> String {
    d.strftime("%a %-d %b").to_string()
}

fn days_until(today: Date, d: Date) -> i32 {
    today.until(d).map(|s| s.get_days()).unwrap_or(0)
}

/// The warnings not marked OK, the most pressing first.
pub fn open(trip: &Trip, today: Date) -> Vec<Warning> {
    let mut v = check(trip, today);
    v.retain(|w| !trip.dismissed.contains(&w.key));
    v
}

/// Every warning for the trip, marked OK or not, the most pressing first.
pub fn check(trip: &Trip, today: Date) -> Vec<Warning> {
    let mut out = Vec::new();
    nights(trip, &mut out);
    clashes(trip, &mut out);
    money(trip, today, &mut out);
    details(trip, &mut out);
    weekdays(trip, &mut out);
    documents(trip, today, &mut out);
    cover(trip, &mut out);
    out.sort_by_key(|w| (w.severity, w.day));
    out
}

/// Nights between the trip's start and end with no stay, or only ideas, or
/// two stays.
fn nights(trip: &Trip, out: &mut Vec<Warning>) {
    let (Some(start), Some(end)) = (trip.start, trip.end) else {
        return;
    };
    let mut missing: Vec<Date> = Vec::new();
    let flush = |missing: &mut Vec<Date>, out: &mut Vec<Warning>| {
        if missing.is_empty() {
            return;
        }
        let text = if missing.len() == 1 {
            format!("Nowhere to stay on the night of {}", day_label(missing[0]))
        } else {
            format!(
                "Nowhere to stay for {} nights, {} to {}",
                missing.len(),
                day_label(missing[0]),
                day_label(*missing.last().unwrap())
            )
        };
        out.push(w(
            format!("nostay:{}", missing[0]),
            Severity::Act,
            text,
            Some(missing[0]),
            Vec::new(),
        ));
        missing.clear();
    };
    let mut d = start;
    // The last night is the one before the trip ends.
    while d < end {
        // Overnight travel (a red-eye flight, a sleeper train) counts as a
        // bed for the night.
        let on_the_move = !trip.travelling_overnight(d).is_empty();
        let stays = trip.stays_for_night(d);
        let booked: Vec<&&Item> = stays.iter().filter(|s| s.status.committed()).collect();
        if stays.is_empty() && !on_the_move {
            missing.push(d);
        } else {
            flush(&mut missing, out);
            if booked.is_empty() && !on_the_move {
                out.push(w(
                    format!("ideasonly:{d}"),
                    Severity::Check,
                    format!(
                        "Only ideas for the night of {}: {}",
                        day_label(d),
                        stays
                            .iter()
                            .map(|s| s.display_title())
                            .collect::<Vec<_>>()
                            .join(", ")
                    ),
                    Some(d),
                    stays.iter().map(|s| s.id.clone()).collect(),
                ));
            } else if booked.len() > 1 {
                out.push(w(
                    format!("twostays:{d}"),
                    Severity::Check,
                    format!(
                        "Two places booked for the night of {}: {}",
                        day_label(d),
                        booked
                            .iter()
                            .map(|s| s.display_title())
                            .collect::<Vec<_>>()
                            .join(" and ")
                    ),
                    Some(d),
                    booked.iter().map(|s| s.id.clone()).collect(),
                ));
            }
        }
        match d.tomorrow() {
            Ok(n) => d = n,
            Err(_) => break,
        }
    }
    flush(&mut missing, out);
}

/// Timed, booked items (not stays) whose times overlap.
fn clashes(trip: &Trip, out: &mut Vec<Warning>) {
    // Start and end as moments, each in the zone it happens in.
    let tl = trip.timeline();
    let span = |i: &Item| -> Option<(i64, i64)> {
        let s = i.start.as_ref()?;
        s.time?;
        let start = tl.instant_in(i, false)?.as_second();
        let end = i
            .end
            .as_ref()
            .filter(|e| e.time.is_some())
            .and_then(|_| tl.instant_in(i, true))
            .map(|t| t.as_second())
            .filter(|e| *e > start)
            .unwrap_or(start + 60 * 60);
        Some((start, end))
    };
    let timed: Vec<(&Item, (i64, i64))> = trip
        .items
        .iter()
        .filter(|i| i.kind != Kind::Stay && !i.kind.covers_days() && i.status.committed())
        .filter_map(|i| span(i).map(|s| (i, s)))
        .collect();
    for (n, (a, sa)) in timed.iter().enumerate() {
        for (b, sb) in timed.iter().skip(n + 1) {
            if sa.0 < sb.1 && sb.0 < sa.1 {
                out.push(w(
                    format!("clash:{}:{}", a.id, b.id),
                    Severity::Check,
                    format!(
                        "{} and {} overlap on {}",
                        a.display_title(),
                        b.display_title(),
                        day_label(a.date().unwrap())
                    ),
                    a.date(),
                    vec![a.id.clone(), b.id.clone()],
                ));
            }
        }
    }
}

fn money(trip: &Trip, today: Date, out: &mut Vec<Warning>) {
    for i in &trip.items {
        if i.status == Status::Cancelled {
            continue;
        }
        let code = trip.currency_of(i);
        if i.status.committed() && i.cost.owing() > 0.0 {
            if let Some(due) = i.cost.due {
                let n = days_until(today, due);
                if n <= DUE_SOON_DAYS {
                    let when = match n {
                        n if n < 0 => format!("was due {}", day_label(due)),
                        0 => "due today".into(),
                        1 => "due tomorrow".into(),
                        n => format!("due in {n} days, {}", day_label(due)),
                    };
                    out.push(w(
                        format!("due:{}", i.id),
                        Severity::Act,
                        format!(
                            "{} to pay for {}, {when}",
                            crate::money::format(i.cost.owing(), &code),
                            i.display_title()
                        ),
                        i.date(),
                        vec![i.id.clone()],
                    ));
                }
            }
        }
        if let Some(by) = i.cost.cancel_by {
            let n = days_until(today, by);
            if (0..=CANCEL_SOON_DAYS).contains(&n) {
                let when = match n {
                    0 => "today".to_string(),
                    1 => "tomorrow".to_string(),
                    n => format!("in {n} days, {}", day_label(by)),
                };
                out.push(w(
                    format!("cancelby:{}", i.id),
                    Severity::Act,
                    format!("Free cancellation for {} ends {when}", i.display_title()),
                    i.date(),
                    vec![i.id.clone()],
                ));
            }
        }
    }
    for code in trip.foreign_currencies() {
        let needs = trip.items.iter().any(|i| {
            trip.currency_of(i) == code && i.cost.locked_rate.is_none() && !i.cost.is_empty()
        });
        if needs && !trip.rates.get(&code).is_some_and(|r| r.home_per_unit > 0.0) {
            out.push(w(
                format!("norate:{code}"),
                Severity::Act,
                format!("No exchange rate for {code} yet, so those costs aren't in the totals"),
                None,
                Vec::new(),
            ));
        }
    }
}

/// Whether a booking would normally come with a reference: stays and
/// journeys, except a drive in your own car, and a stay with no cost and
/// nobody it's booked with (with family or friends).
/// The same words with a capital first letter.
fn cap(s: String) -> String {
    let mut c = s.chars();
    match c.next() {
        Some(f) => f.to_uppercase().chain(c).collect(),
        None => s,
    }
}

/// "Mon 1 Mar", or "Mon 1 Mar to Wed 3 Mar".
fn days_label(a: Date, b: Date) -> String {
    if a == b {
        day_label(a)
    } else {
        format!("{} to {}", day_label(a), day_label(b))
    }
}

/// A day with its year, for dates months away: "Mon 1 Mar 2027".
fn long_day(d: Date) -> String {
    d.strftime("%a %-d %b %Y").to_string()
}

/// Passports that run out too soon, and the reminders to renew passports
/// and apply for visas in time.
fn documents(trip: &Trip, today: Date, out: &mut Vec<Warning>) {
    let whose = |who: &str| {
        if who.trim().is_empty() {
            "a passport".to_string()
        } else {
            format!("{}'s passport", who.trim())
        }
    };
    for p in &trip.passports {
        if let (Some(exp), Some(home)) = (p.expires, trip.end) {
            let limit = home
                .checked_add(jiff::Span::new().months(6))
                .unwrap_or(home);
            if exp < limit {
                let text = if trip.start.is_some_and(|s| exp < s) {
                    format!(
                        "{} expires {}, before the trip",
                        cap(whose(&p.who)),
                        long_day(exp)
                    )
                } else {
                    format!(
                        "{} expires {}, within six months of getting home; many countries won't let it in",
                        cap(whose(&p.who)),
                        long_day(exp)
                    )
                };
                out.push(w(
                    format!("passport:{}", p.id),
                    Severity::Act,
                    text,
                    None,
                    Vec::new(),
                ));
            }
        }
        if let Some(by) = p.renew_by {
            let d = days_until(today, by);
            if d <= RENEW_REMIND_DAYS {
                let text = if d < 0 {
                    format!(
                        "Renew {} now: it was due by {}",
                        whose(&p.who),
                        long_day(by)
                    )
                } else {
                    format!("Renew {} by {}", whose(&p.who), long_day(by))
                };
                let severity = if d <= PRESSING_DAYS {
                    Severity::Act
                } else {
                    Severity::Check
                };
                out.push(w(
                    format!("renew:{}", p.id),
                    severity,
                    text,
                    None,
                    Vec::new(),
                ));
            }
        }
    }
    for v in &trip.visas {
        match v.status {
            crate::model::VisaStatus::ToApply => {
                let (severity, text) = match v.apply_by {
                    Some(by) => {
                        let d = days_until(today, by);
                        let sev = if d <= PRESSING_DAYS {
                            Severity::Act
                        } else {
                            Severity::Check
                        };
                        let text = if d < 0 {
                            format!(
                                "Apply for the {} now: it was due by {}",
                                v.title(),
                                long_day(by)
                            )
                        } else {
                            format!("Apply for the {} by {}", v.title(), long_day(by))
                        };
                        (sev, text)
                    }
                    None => (
                        Severity::Check,
                        format!("Apply for the {}: set a day to apply by", v.title()),
                    ),
                };
                out.push(w(
                    format!("visa:{}", v.id),
                    severity,
                    text,
                    None,
                    Vec::new(),
                ));
            }
            crate::model::VisaStatus::Applied
                if trip
                    .start
                    .is_some_and(|s| days_until(today, s) <= PRESSING_DAYS) =>
            {
                out.push(w(
                    format!("visawait:{}", v.id),
                    Severity::Act,
                    format!("The {} isn't granted yet, and the trip is close", v.title()),
                    None,
                    Vec::new(),
                ));
            }
            _ => {}
        }
    }
}

/// Days of the trip with no insurance cover, or no one minding the pets.
/// Pet care is only checked once there is some; insurance once anything
/// is booked.
fn cover(trip: &Trip, out: &mut Vec<Warning>) {
    let (Some(start), Some(end)) = (trip.start, trip.end) else {
        return;
    };
    for kind in [Kind::Insurance, Kind::PetCare] {
        let all: Vec<&Item> = trip
            .items
            .iter()
            .filter(|i| i.kind == kind && i.status != Status::Cancelled && i.date().is_some())
            .collect();
        if all.is_empty() {
            let booked = trip
                .items
                .iter()
                .any(|i| i.status.committed() && !i.kind.covers_days());
            if kind == Kind::Insurance && booked {
                out.push(w(
                    "noinsurance".into(),
                    Severity::Check,
                    "No travel insurance yet".into(),
                    None,
                    Vec::new(),
                ));
            }
            continue;
        }
        let covering = |d: Date, committed: bool| {
            all.iter().any(|i| {
                let from = i.date().unwrap_or(d);
                let to = i.end.as_ref().map(|e| e.date).unwrap_or(from);
                from <= d && d <= to && (!committed || i.status.committed())
            })
        };
        // Runs of days with nothing (Act), then with only ideas (Check).
        let mut runs: Vec<(Date, Date, bool)> = Vec::new();
        let mut d = start;
        while d <= end {
            let state = if covering(d, true) {
                None
            } else {
                Some(covering(d, false))
            };
            if let Some(idea) = state {
                match runs.last_mut() {
                    Some(r) if r.2 == idea && r.1.tomorrow().ok() == Some(d) => r.1 = d,
                    _ => runs.push((d, d, idea)),
                }
            }
            match d.tomorrow() {
                Ok(n) => d = n,
                Err(_) => break,
            }
        }
        let ids: Vec<String> = all.iter().map(|i| i.id.clone()).collect();
        for (a, b, idea) in runs {
            let days = days_label(a, b);
            let (key, severity, text) = match (kind, idea) {
                (Kind::Insurance, false) => (
                    "nocover",
                    Severity::Act,
                    format!("Travel insurance doesn't cover {days}"),
                ),
                (Kind::Insurance, true) => (
                    "ideacover",
                    Severity::Check,
                    format!("Travel insurance for {days} is only an idea"),
                ),
                (_, false) => (
                    "nocare",
                    Severity::Act,
                    format!(
                        "No one is minding the pets {}",
                        if a == b {
                            format!("on {days}")
                        } else {
                            format!("from {days}")
                        }
                    ),
                ),
                (_, true) => (
                    "ideacare",
                    Severity::Check,
                    format!("Pet care for {days} is only an idea"),
                ),
            };
            out.push(w(
                format!("{key}:{a}"),
                severity,
                text,
                Some(a),
                ids.clone(),
            ));
        }
    }
}

/// Things named for a day of the week ("Saturday Walking Street",
/// "Chatuchak Weekend Market") that are planned for another day, as can
/// happen after the trip is moved, reversed or reshuffled.
fn weekdays(trip: &Trip, out: &mut Vec<Warning>) {
    use jiff::civil::Weekday::*;
    const NAMES: [(&str, &[jiff::civil::Weekday]); 8] = [
        ("monday", &[Monday]),
        ("tuesday", &[Tuesday]),
        ("wednesday", &[Wednesday]),
        ("thursday", &[Thursday]),
        ("friday", &[Friday]),
        ("saturday", &[Saturday]),
        ("sunday", &[Sunday]),
        ("weekend", &[Saturday, Sunday]),
    ];
    for i in &trip.items {
        let Some(d) = i.date() else { continue };
        if i.kind == Kind::Stay || i.status == Status::Cancelled {
            continue;
        }
        let title = i.title.to_lowercase();
        let words: Vec<&str> = title
            .split(|c: char| !c.is_alphanumeric())
            .filter(|w| !w.is_empty())
            .collect();
        let named: Vec<&(&str, &[jiff::civil::Weekday])> = NAMES
            .iter()
            .filter(|(n, _)| words.iter().any(|w| w == n || *w == format!("{n}s")))
            .collect();
        if named.is_empty() || named.iter().any(|(_, days)| days.contains(&d.weekday())) {
            continue;
        }
        out.push(w(
            format!("weekday:{}", i.id),
            Severity::Check,
            format!("{} is planned for {}", i.display_title(), day_label(d)),
            Some(d),
            vec![i.id.clone()],
        ));
    }
}

fn needs_reference(i: &Item) -> bool {
    match i.kind {
        Kind::Travel => !i
            .travel
            .as_ref()
            .is_some_and(|t| t.mode == crate::model::Mode::OwnCar),
        Kind::Stay | Kind::PetCare => !(i.cost.is_empty() && i.provider.trim().is_empty()),
        Kind::Insurance => true,
        _ => false,
    }
}

/// Booked items missing what you'd need on the day.
fn details(trip: &Trip, out: &mut Vec<Warning>) {
    let tl = trip.timeline();
    for i in &trip.items {
        for (w, what, is_end) in [(&i.start, "start", false), (&i.end, "end", true)] {
            let Some(w) = w else { continue };
            if i.status != Status::Cancelled
                && tl
                    .place_in(i, is_end)
                    .is_some_and(|p| p.how == crate::zones::How::Ambiguous)
            {
                out.push(self::w(
                    format!("zone:{}:{what}", i.id),
                    Severity::Check,
                    format!(
                        "Set a time zone for the {what} of {}: on {} that time comes both before and after crossing time zones",
                        i.display_title(),
                        day_label(w.date)
                    ),
                    Some(w.date),
                    vec![i.id.clone()],
                ));
            }
        }
        if !i.status.committed() {
            continue;
        }
        if i.reference.trim().is_empty() && needs_reference(i) {
            out.push(w(
                format!("noref:{}", i.id),
                Severity::Check,
                format!("{} has no booking reference", i.display_title()),
                i.date(),
                vec![i.id.clone()],
            ));
        }
        if i.start.is_none() {
            out.push(w(
                format!("nodate:{}", i.id),
                Severity::Check,
                format!(
                    "{} is {} but has no date",
                    i.display_title(),
                    i.status.label().to_lowercase()
                ),
                None,
                vec![i.id.clone()],
            ));
        }
        if let (Some(d), Some(s), Some(e)) = (i.date(), trip.start, trip.end) {
            if d < s || d > e {
                out.push(w(
                    format!("outside:{}", i.id),
                    Severity::Check,
                    format!(
                        "{} is on {}, outside the trip's dates",
                        i.display_title(),
                        day_label(d)
                    ),
                    Some(d),
                    vec![i.id.clone()],
                ));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Item, When};
    use jiff::civil::{date, time};

    fn stay(from: Date, to: Date, status: Status) -> Item {
        let mut s = Item::new(Kind::Stay);
        s.title = format!("Hotel {from}");
        s.status = status;
        s.reference = "R".into();
        s.start = Some(When::day(from));
        s.end = Some(When::day(to));
        s
    }

    /// 1 to 6 May 2027, insured throughout.
    fn trip() -> Trip {
        let mut t = Trip::new("T");
        t.start = Some(date(2027, 5, 1));
        t.end = Some(date(2027, 5, 6));
        let mut ins = stay(date(2027, 5, 1), date(2027, 5, 6), Status::Paid);
        ins.kind = Kind::Insurance;
        t.items.push(ins);
        t
    }

    fn texts(t: &Trip, today: Date, prefix: &str) -> Vec<(Severity, String)> {
        check(t, today)
            .into_iter()
            .filter(|w| w.key.starts_with(prefix))
            .map(|w| (w.severity, w.text))
            .collect()
    }

    #[test]
    fn passports_and_visa_reminders() {
        use crate::model::{Passport, Visa, VisaStatus};
        let mut t = trip(); // 1 to 6 May 2027
        t.passports.push(Passport {
            who: "Tim".into(),
            expires: Some(date(2027, 9, 1)),
            renew_by: Some(date(2027, 2, 1)),
            ..Default::default()
        });
        t.visas.push(Visa {
            who: "Tim".into(),
            country: "Vietnam".into(),
            kind: "e-visa".into(),
            apply_by: Some(date(2027, 3, 1)),
            ..Default::default()
        });
        // Expires within six months of getting home on 6 May.
        assert_eq!(
            texts(&t, date(2026, 12, 5), "passport:"),
            [(Severity::Act, "Tim's passport expires Wed 1 Sep 2027, within six months of getting home; many countries won't let it in".to_string())]
        );
        // The renewal reminder shows from 60 days before, pressing from 14.
        assert!(texts(&t, date(2026, 11, 1), "renew:").is_empty());
        assert_eq!(texts(&t, date(2026, 12, 5), "renew:")[0].0, Severity::Check);
        assert_eq!(texts(&t, date(2027, 1, 25), "renew:")[0].0, Severity::Act);
        assert_eq!(
            texts(&t, date(2027, 2, 2), "renew:")[0].1,
            "Renew Tim's passport now: it was due by Mon 1 Feb 2027"
        );
        // A visa to apply for always shows; pressing from 14 days before.
        assert_eq!(
            texts(&t, date(2026, 12, 5), "visa:"),
            [(
                Severity::Check,
                "Apply for the Vietnam e-visa (Tim) by Mon 1 Mar 2027".to_string()
            )]
        );
        assert_eq!(texts(&t, date(2027, 2, 20), "visa:")[0].0, Severity::Act);
        t.visas[0].status = VisaStatus::Granted;
        assert!(texts(&t, date(2027, 2, 20), "visa").is_empty());
        t.visas[0].status = VisaStatus::Applied;
        assert!(texts(&t, date(2027, 2, 20), "visawait:").is_empty());
        assert_eq!(
            texts(&t, date(2027, 4, 25), "visawait:")[0].0,
            Severity::Act
        );
    }

    #[test]
    fn insurance_and_pet_care_cover_every_day() {
        let mut t = trip(); // 1 to 6 May
        t.items.clear();
        t.items
            .push(stay(date(2027, 5, 1), date(2027, 5, 6), Status::Booked));
        assert_eq!(
            texts(&t, date(2027, 1, 1), "noinsurance"),
            [(Severity::Check, "No travel insurance yet".to_string())]
        );
        let mut ins = stay(date(2027, 5, 1), date(2027, 5, 4), Status::Paid);
        ins.kind = Kind::Insurance;
        ins.title = "Travel insurance".into();
        t.items.push(ins);
        assert!(texts(&t, date(2027, 1, 1), "noinsurance").is_empty());
        assert_eq!(
            texts(&t, date(2027, 1, 1), "nocover:"),
            [(
                Severity::Act,
                "Travel insurance doesn't cover Wed 5 May to Thu 6 May".to_string()
            )]
        );
        // Insurance and pet care never count as clashing bookings.
        assert!(texts(&t, date(2027, 1, 1), "clash:").is_empty());

        let mut pets = stay(date(2027, 5, 1), date(2027, 5, 3), Status::Booked);
        pets.kind = Kind::PetCare;
        t.items.push(pets);
        let mut more = stay(date(2027, 5, 4), date(2027, 5, 5), Status::Idea);
        more.kind = Kind::PetCare;
        t.items.push(more);
        assert_eq!(
            texts(&t, date(2027, 1, 1), "ideacare:"),
            [(
                Severity::Check,
                "Pet care for Tue 4 May to Wed 5 May is only an idea".to_string()
            )]
        );
        assert_eq!(
            texts(&t, date(2027, 1, 1), "nocare:"),
            [(
                Severity::Act,
                "No one is minding the pets on Thu 6 May".to_string()
            )]
        );
    }

    #[test]
    fn flags_a_saturday_market_on_a_tuesday() {
        let mut t = trip();
        for (title, d) in [
            ("Saturday Walking Street", date(2027, 5, 4)),
            ("Sunday Walking Street", date(2027, 5, 2)),
            ("Chatuchak Weekend Market", date(2027, 5, 1)),
            ("Weekend market", date(2027, 5, 3)),
            ("Lunch on Sundays", date(2027, 5, 5)),
        ] {
            let mut i = Item::new(Kind::Activity);
            i.title = title.into();
            i.start = Some(When::day(d));
            t.items.push(i);
        }
        let found: Vec<String> = check(&t, date(2027, 1, 1))
            .into_iter()
            .filter(|w| w.key.starts_with("weekday:"))
            .map(|w| w.text)
            .collect();
        assert_eq!(
            found,
            [
                "Weekend market is planned for Mon 3 May",
                "Saturday Walking Street is planned for Tue 4 May",
                "Lunch on Sundays is planned for Wed 5 May",
            ]
        );
    }

    #[test]
    fn finds_a_gap_in_the_nights() {
        let mut t = trip();
        t.items
            .push(stay(date(2027, 5, 1), date(2027, 5, 3), Status::Booked));
        t.items
            .push(stay(date(2027, 5, 4), date(2027, 5, 6), Status::Booked));
        let w = check(&t, date(2027, 1, 1));
        assert_eq!(w.len(), 1, "{w:?}");
        assert!(w[0].text.contains("night of Mon 3 May"), "{}", w[0].text);
    }

    #[test]
    fn overnight_travel_counts_as_a_bed() {
        let mut t = trip();
        t.items
            .push(stay(date(2027, 5, 1), date(2027, 5, 3), Status::Booked));
        t.items
            .push(stay(date(2027, 5, 4), date(2027, 5, 6), Status::Booked));
        let mut f = Item::new(Kind::Travel);
        f.status = Status::Booked;
        f.reference = "F".into();
        f.start = Some(When::at(date(2027, 5, 3), time(22, 0, 0, 0)));
        f.end = Some(When::at(date(2027, 5, 4), time(6, 0, 0, 0)));
        t.items.push(f);
        assert!(check(&t, date(2027, 1, 1)).is_empty());
    }

    #[test]
    fn a_flight_over_the_date_line_covers_both_nights() {
        let mut t = trip();
        t.items
            .push(stay(date(2027, 5, 1), date(2027, 5, 3), Status::Booked));
        t.items
            .push(stay(date(2027, 5, 5), date(2027, 5, 6), Status::Booked));
        // Leaves the evening of the 3rd, lands the morning of the 5th.
        let mut f = Item::new(Kind::Travel);
        f.status = Status::Booked;
        f.reference = "F".into();
        f.start = Some(When::at(date(2027, 5, 3), time(22, 0, 0, 0)).in_tz("America/Los_Angeles"));
        f.end = Some(When::at(date(2027, 5, 5), time(6, 0, 0, 0)).in_tz("Pacific/Auckland"));
        t.items.push(f);
        assert!(
            check(&t, date(2027, 1, 1)).is_empty(),
            "{:?}",
            check(&t, date(2027, 1, 1))
        );
    }

    #[test]
    fn no_reference_needed_for_own_car_or_a_free_stay() {
        let mut t = trip();
        t.items.clear();
        t.start = None;
        let mut drive = Item::new(Kind::Travel);
        drive.title = "Drive to the airport".into();
        drive.status = Status::Confirmed;
        drive.start = Some(When::day(date(2027, 5, 1)));
        drive.travel.as_mut().unwrap().mode = crate::model::Mode::OwnCar;
        t.items.push(drive);
        let mut family = stay(date(2027, 5, 1), date(2027, 5, 2), Status::Confirmed);
        family.reference.clear();
        t.items.push(family);
        assert!(check(&t, date(2027, 1, 1)).is_empty());
        // A paid hotel still needs one.
        t.items[1].cost.amount = 200.0;
        let w = check(&t, date(2027, 1, 1));
        assert_eq!(w.len(), 1);
        assert_eq!(w[0].key, format!("noref:{}", t.items[1].id));
    }

    #[test]
    fn marked_ok_stops_showing() {
        let mut t = trip();
        t.items
            .push(stay(date(2027, 5, 1), date(2027, 5, 3), Status::Booked));
        t.items
            .push(stay(date(2027, 5, 4), date(2027, 5, 6), Status::Booked));
        assert_eq!(open(&t, date(2027, 1, 1)).len(), 1);
        t.dismissed.push("nostay:2027-05-03".into());
        assert!(open(&t, date(2027, 1, 1)).is_empty());
        assert_eq!(check(&t, date(2027, 1, 1)).len(), 1);
    }

    #[test]
    fn ideas_only_and_double_bookings() {
        let mut t = trip();
        t.end = Some(date(2027, 5, 3));
        t.items
            .push(stay(date(2027, 5, 1), date(2027, 5, 2), Status::Idea));
        t.items
            .push(stay(date(2027, 5, 2), date(2027, 5, 3), Status::Booked));
        t.items
            .push(stay(date(2027, 5, 2), date(2027, 5, 3), Status::Paid));
        let w = check(&t, date(2027, 1, 1));
        assert!(w.iter().any(|w| w.text.starts_with("Only ideas")));
        assert!(w.iter().any(|w| w.text.starts_with("Two places")));
    }

    #[test]
    fn money_due_and_cancellation() {
        let mut t = trip();
        t.start = None;
        let mut i = stay(date(2027, 5, 1), date(2027, 5, 2), Status::Confirmed);
        i.cost.amount = 500.0;
        i.cost.paid = 100.0;
        i.cost.due = Some(date(2027, 4, 10));
        i.cost.cancel_by = Some(date(2027, 4, 2));
        t.items.push(i);
        let w = check(&t, date(2027, 4, 1));
        assert!(
            w.iter().any(|w| w.text
                == "$400.00 to pay for Hotel 2027-05-01, due in 9 days, Sat 10 Apr"),
            "{w:?}"
        );
        assert!(w.iter().any(|w| w.text.ends_with("ends tomorrow")), "{w:?}");
    }

    #[test]
    fn clashing_times() {
        let mut t = trip();
        t.start = None;
        for (h, title) in [(10, "Tea ceremony"), (11, "Sumo")] {
            let mut i = Item::new(Kind::Activity);
            i.title = title.into();
            i.status = Status::Booked;
            i.start = Some(When::at(date(2027, 5, 2), time(h, 0, 0, 0)));
            i.end = Some(When::at(date(2027, 5, 2), time(h + 2, 0, 0, 0)));
            t.items.push(i);
        }
        let w = check(&t, date(2027, 1, 1));
        assert_eq!(w.len(), 1);
        assert_eq!(w[0].text, "Tea ceremony and Sumo overlap on Sun 2 May");
    }
}
