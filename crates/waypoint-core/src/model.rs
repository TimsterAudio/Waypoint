//! A trip and everything in it. This is what a `.trip.json` file holds.
//!
//! Every field has a default, so a file from an older version loads, and
//! fields this version doesn't know are kept (`extra`) and written back, so
//! two people on different versions don't lose each other's data.

use std::collections::BTreeMap;

use jiff::civil::{Date, DateTime, Time};
use jiff::tz::TimeZone;
use serde::{Deserialize, Serialize};

/// The file format version this build writes.
pub const FORMAT: u32 = 1;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct Trip {
    pub format: u32,
    pub name: String,
    /// The currency the costs are finally paid in, such as "AUD".
    pub home_currency: String,
    /// The time zone at home, such as "Australia/Sydney", for showing what
    /// time it is at home. Empty means this computer's zone.
    pub home_tz: String,
    pub start: Option<Date>,
    pub end: Option<Date>,
    /// Still planning: while nothing is booked, changing the first day
    /// moves the whole trip with it. Trips saved before this was added
    /// read as not planning.
    pub planning: bool,
    /// In the home currency.
    pub budget: Option<f64>,
    pub travellers: Vec<String>,
    /// Each traveller's passport.
    pub passports: Vec<Passport>,
    /// Visas and travel authorisations (e-visas, ETAs, ESTAs).
    pub visas: Vec<Visa>,
    /// Exchange rates into the home currency, by currency code.
    pub rates: BTreeMap<String, Rate>,
    pub items: Vec<Item>,
    pub notes: String,
    /// Things to look at that have been marked OK (their keys), so they
    /// stop showing.
    pub dismissed: Vec<String>,
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl Default for Trip {
    fn default() -> Self {
        Trip {
            format: FORMAT,
            name: String::new(),
            home_currency: "AUD".into(),
            home_tz: String::new(),
            start: None,
            end: None,
            planning: false,
            budget: None,
            travellers: Vec::new(),
            passports: Vec::new(),
            visas: Vec::new(),
            rates: BTreeMap::new(),
            items: Vec::new(),
            notes: String::new(),
            dismissed: Vec::new(),
            extra: Default::default(),
        }
    }
}

/// How much one unit of a currency is worth in the home currency.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct Rate {
    pub home_per_unit: f64,
    /// The day the rate is for.
    pub as_of: Option<Date>,
    /// Where it came from: a service's name, or "Entered by hand".
    pub source: String,
}

#[derive(
    Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash, PartialOrd, Ord, Default,
)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Stay,
    Travel,
    #[default]
    Activity,
    Meal,
    /// Travel insurance: the cover dates are its start and end.
    Insurance,
    /// The pets boarded or minded while away: drop-off to pick-up.
    #[serde(rename = "petcare")]
    PetCare,
    /// Anything else, and kinds from a later Waypoint, so they don't stop
    /// a trip opening.
    #[serde(other)]
    Other,
}

impl Kind {
    pub const ALL: [Kind; 7] = [
        Kind::Stay,
        Kind::Travel,
        Kind::Activity,
        Kind::Meal,
        Kind::Insurance,
        Kind::PetCare,
        Kind::Other,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Kind::Stay => "Stay",
            Kind::Travel => "Travel",
            Kind::Activity => "Activity",
            Kind::Meal => "Meal",
            Kind::Insurance => "Insurance",
            Kind::PetCare => "Pet care",
            Kind::Other => "Other",
        }
    }

    /// Kinds that cover a stretch of days rather than happening on one:
    /// what matters is that every day of the trip is covered.
    pub fn covers_days(self) -> bool {
        matches!(self, Kind::Insurance | Kind::PetCare)
    }
}

/// How far along a booking is. Cancelled items stay in the file, so a
/// cancellation fee or lost deposit still counts.
#[derive(
    Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash, PartialOrd, Ord, Default,
)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    #[default]
    Idea,
    Booked,
    Confirmed,
    Paid,
    Cancelled,
}

impl Status {
    pub const ALL: [Status; 5] = [
        Status::Idea,
        Status::Booked,
        Status::Confirmed,
        Status::Paid,
        Status::Cancelled,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Status::Idea => "Idea",
            Status::Booked => "Booked",
            Status::Confirmed => "Confirmed",
            Status::Paid => "Paid",
            Status::Cancelled => "Cancelled",
        }
    }

    /// Booked, confirmed or paid: money that will be spent.
    pub fn committed(self) -> bool {
        matches!(self, Status::Booked | Status::Confirmed | Status::Paid)
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    #[default]
    Flight,
    Train,
    Bus,
    Ferry,
    /// Your own car (or a lift): no booking needed.
    OwnCar,
    /// A hire car.
    Car,
    Transfer,
    /// Also what a later version's new mode reads as here.
    #[serde(other)]
    Other,
}

impl Mode {
    pub const ALL: [Mode; 8] = [
        Mode::Flight,
        Mode::Train,
        Mode::Bus,
        Mode::Ferry,
        Mode::OwnCar,
        Mode::Car,
        Mode::Transfer,
        Mode::Other,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Mode::Flight => "Flight",
            Mode::Train => "Train",
            Mode::Bus => "Bus",
            Mode::Ferry => "Ferry",
            Mode::OwnCar => "Car",
            Mode::Car => "Car hire",
            Mode::Transfer => "Transfer",
            Mode::Other => "Other",
        }
    }
}

/// A day, an optional time on it, and the time zone it's in. An empty zone
/// means "local time wherever this is", which is fine for anything that
/// doesn't cross a border.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct When {
    pub date: Date,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub time: Option<Time>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub tz: String,
}

impl When {
    pub fn day(date: Date) -> When {
        When {
            date,
            time: None,
            tz: String::new(),
        }
    }

    pub fn at(date: Date, time: Time) -> When {
        When {
            date,
            time: Some(time),
            tz: String::new(),
        }
    }

    pub fn in_tz(mut self, tz: &str) -> When {
        self.tz = tz.into();
        self
    }

    /// The local date and time, midnight when there's no time.
    pub fn civil(&self) -> DateTime {
        self.date.to_datetime(self.time.unwrap_or(Time::midnight()))
    }

    /// The zone, if one is set and known.
    pub fn zone(&self) -> Option<TimeZone> {
        if self.tz.is_empty() {
            None
        } else {
            TimeZone::get(&self.tz).ok()
        }
    }

    /// Seconds since 1970 in UTC, when the zone is known.
    pub fn instant(&self) -> Option<i64> {
        let tz = self.zone()?;
        self.civil()
            .to_zoned(tz)
            .ok()
            .map(|z| z.timestamp().as_second())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct Cost {
    /// A currency code, such as "JPY". Empty means the trip's home currency.
    pub currency: String,
    pub amount: f64,
    /// How much of `amount` has been paid so far.
    pub paid: f64,
    /// When the rest is due.
    pub due: Option<Date>,
    /// The last day it can be cancelled free.
    pub cancel_by: Option<Date>,
    /// The rate it was paid at, home currency per unit. Set when it's
    /// marked paid, so the total stops moving with the exchange rate.
    pub locked_rate: Option<f64>,
}

impl Cost {
    pub fn is_empty(&self) -> bool {
        self.amount == 0.0 && self.paid == 0.0
    }

    pub fn owing(&self) -> f64 {
        (self.amount - self.paid).max(0.0)
    }
}

/// Extra details for travel: a flight, train, ferry, car hire and so on.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct Travel {
    pub mode: Mode,
    /// The airline, rail company or hire firm.
    pub carrier: String,
    /// Flight or train number.
    pub number: String,
    pub from: String,
    pub to: String,
    pub terminal: String,
    pub seat: String,
}

/// A traveller's passport, with a reminder to renew it in time.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct Passport {
    pub id: String,
    /// Whose it is.
    pub who: String,
    /// The country that issued it.
    pub country: String,
    pub number: String,
    pub expires: Option<Date>,
    /// A reminder: apply for a new one by this day.
    pub renew_by: Option<Date>,
    pub notes: String,
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl Default for Passport {
    fn default() -> Self {
        Passport {
            id: new_id(),
            who: String::new(),
            country: String::new(),
            number: String::new(),
            expires: None,
            renew_by: None,
            notes: String::new(),
            extra: Default::default(),
        }
    }
}

/// How far along a visa is.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "lowercase")]
pub enum VisaStatus {
    #[default]
    #[serde(rename = "toapply", alias = "to apply")]
    ToApply,
    Applied,
    Granted,
    /// Checked, and none is needed.
    #[serde(rename = "notneeded")]
    NotNeeded,
}

impl VisaStatus {
    pub const ALL: [VisaStatus; 4] = [
        VisaStatus::ToApply,
        VisaStatus::Applied,
        VisaStatus::Granted,
        VisaStatus::NotNeeded,
    ];

    pub fn label(self) -> &'static str {
        match self {
            VisaStatus::ToApply => "To apply",
            VisaStatus::Applied => "Applied",
            VisaStatus::Granted => "Granted",
            VisaStatus::NotNeeded => "Not needed",
        }
    }
}

/// A visa or travel authorisation for one country, with the day to apply
/// by so it's granted in time.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct Visa {
    pub id: String,
    /// Who it's for: a traveller's name, or empty for everyone.
    pub who: String,
    /// The country it lets you into.
    pub country: String,
    /// What sort: "e-visa", "ETA", "ESTA", "visa on arrival".
    pub kind: String,
    pub status: VisaStatus,
    /// A reminder: apply by this day.
    pub apply_by: Option<Date>,
    pub number: String,
    pub valid_from: Option<Date>,
    pub valid_to: Option<Date>,
    /// "Single", "Multiple".
    pub entries: String,
    pub website: String,
    pub cost: Cost,
    pub notes: String,
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl Default for Visa {
    fn default() -> Self {
        Visa {
            id: new_id(),
            who: String::new(),
            country: String::new(),
            kind: String::new(),
            status: VisaStatus::ToApply,
            apply_by: None,
            number: String::new(),
            valid_from: None,
            valid_to: None,
            entries: String::new(),
            website: String::new(),
            cost: Cost::default(),
            notes: String::new(),
            extra: Default::default(),
        }
    }
}

impl Visa {
    /// "Vietnam e-visa (Tim)", or "Vietnam e-visa" when it's for everyone.
    pub fn title(&self) -> String {
        let what = [self.country.trim(), self.kind.trim()]
            .into_iter()
            .filter(|s| !s.is_empty())
            .collect::<Vec<_>>()
            .join(" ");
        let what = if what.is_empty() {
            "Visa".to_string()
        } else {
            what
        };
        if self.who.trim().is_empty() {
            what
        } else {
            format!("{what} ({})", self.who.trim())
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct Item {
    pub id: String,
    pub kind: Kind,
    pub status: Status,
    pub title: String,
    /// When it starts. For a stay, check-in; for travel, departure.
    pub start: Option<When>,
    /// When it ends. For a stay, check-out; for travel, arrival.
    pub end: Option<When>,
    /// A place name, such as "Hotel Gracery Shinjuku".
    pub place: String,
    pub address: String,
    /// Who it's booked with: a hotel, an agent, a tour company.
    pub provider: String,
    /// Booking reference or confirmation number.
    pub reference: String,
    pub contact: String,
    pub phone: String,
    pub email: String,
    pub website: String,
    pub cost: Cost,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub travel: Option<Travel>,
    /// The room, for a stay.
    pub room: String,
    /// Pet care: which pets ("Max and Bella").
    #[serde(skip_serializing_if = "String::is_empty")]
    pub pets: String,
    /// Insurance: who's covered.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub covered: String,
    /// Insurance: the excess on a claim, in the cost's currency.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub excess: Option<f64>,
    pub notes: String,
    /// When it was last changed, and on which computer.
    pub updated: Option<jiff::Timestamp>,
    pub updated_by: String,
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl Default for Item {
    fn default() -> Self {
        Item {
            id: new_id(),
            kind: Kind::Activity,
            status: Status::Idea,
            title: String::new(),
            start: None,
            end: None,
            place: String::new(),
            address: String::new(),
            provider: String::new(),
            reference: String::new(),
            contact: String::new(),
            phone: String::new(),
            email: String::new(),
            website: String::new(),
            cost: Cost::default(),
            travel: None,
            room: String::new(),
            pets: String::new(),
            covered: String::new(),
            excess: None,
            notes: String::new(),
            updated: None,
            updated_by: String::new(),
            extra: Default::default(),
        }
    }
}

impl Item {
    pub fn new(kind: Kind) -> Item {
        Item {
            kind,
            travel: (kind == Kind::Travel).then(Travel::default),
            ..Default::default()
        }
    }

    /// The day it starts on, if it has one.
    pub fn date(&self) -> Option<Date> {
        self.start.as_ref().map(|w| w.date)
    }

    /// The town an item is in, for grouping ideas: the first part of its
    /// place (or address, or where a journey goes) that's a known town, so
    /// "Wua Lai Road, Chiang Mai" and "Chiang Mai, Thailand" go together;
    /// otherwise the place as typed. Empty when it has none.
    pub fn town(&self) -> String {
        let to = self.travel.as_ref().map(|t| t.to.as_str()).unwrap_or("");
        let text = [self.place.as_str(), self.address.as_str(), to]
            .into_iter()
            .map(str::trim)
            .find(|t| !t.is_empty())
            .unwrap_or("");
        if text.is_empty() {
            return String::new();
        }
        crate::places::town_in(text)
            .map(str::to_string)
            .unwrap_or_else(|| text.to_string())
    }

    /// A title to show even when none was typed: "QF 25 Sydney to Tokyo".
    pub fn display_title(&self) -> String {
        if !self.title.trim().is_empty() {
            return self.title.trim().to_string();
        }
        if let Some(t) = &self.travel {
            let mut s = format!("{} {}", t.carrier, t.number).trim().to_string();
            if !t.from.is_empty() || !t.to.is_empty() {
                if !s.is_empty() {
                    s.push(' ');
                }
                s.push_str(&format!("{} to {}", t.from, t.to));
            }
            if !s.is_empty() {
                return s;
            }
        }
        if !self.place.trim().is_empty() {
            return self.place.trim().to_string();
        }
        format!("Untitled {}", self.kind.label().to_lowercase())
    }

    /// The nights a stay covers: check-in up to the night before check-out.
    /// A stay with no check-out covers its first night.
    pub fn nights(&self) -> Vec<Date> {
        if self.kind != Kind::Stay {
            return Vec::new();
        }
        let Some(first) = self.date() else {
            return Vec::new();
        };
        let last = match &self.end {
            Some(e) if e.date > first => e.date.yesterday().unwrap_or(first),
            _ => first,
        };
        let mut out = Vec::new();
        let mut d = first;
        while d <= last && out.len() < 366 {
            out.push(d);
            match d.tomorrow() {
                Ok(n) => d = n,
                Err(_) => break,
            }
        }
        out
    }
}

impl Trip {
    pub fn new(name: &str) -> Trip {
        Trip {
            name: name.into(),
            planning: true,
            home_tz: TimeZone::system()
                .iana_name()
                .unwrap_or_default()
                .to_string(),
            ..Default::default()
        }
    }

    /// Whether changing the first day may move everything with it: only
    /// while planning, with nothing booked, confirmed or paid.
    pub fn can_move(&self) -> bool {
        self.planning && !self.items.iter().any(|i| i.status.committed())
    }

    /// Move the trip's dates and every item's by `days` (back when
    /// negative), keeping times and time zones. Payment and cancellation
    /// dates stay as they are: they're real deadlines.
    pub fn move_by(&mut self, days: i32) {
        let by = |d: Date| d.checked_add(jiff::Span::new().days(days)).unwrap_or(d);
        self.start = self.start.map(by);
        self.end = self.end.map(by);
        for i in &mut self.items {
            for w in [i.start.as_mut(), i.end.as_mut()].into_iter().flatten() {
                w.date = by(w.date);
            }
        }
    }

    pub fn item(&self, id: &str) -> Option<&Item> {
        self.items.iter().find(|i| i.id == id)
    }

    pub fn item_mut(&mut self, id: &str) -> Option<&mut Item> {
        self.items.iter_mut().find(|i| i.id == id)
    }

    /// Every day from the trip's start to its end, or from the earliest to
    /// the latest dated item when the trip has no dates.
    pub fn days(&self) -> Vec<Date> {
        let dated = self
            .items
            .iter()
            .flat_map(|i| [i.start.as_ref(), i.end.as_ref()])
            .flatten()
            .map(|w| w.date);
        let first = self.start.or_else(|| dated.clone().min());
        let last = self.end.or_else(|| dated.max());
        let (Some(first), Some(last)) = (first, last) else {
            return Vec::new();
        };
        let mut out = Vec::new();
        let mut d = first;
        while d <= last && out.len() < 1000 {
            out.push(d);
            match d.tomorrow() {
                Ok(n) => d = n,
                Err(_) => break,
            }
        }
        out
    }

    /// The stays covering the night of `day`, cancelled ones left out.
    pub fn stays_for_night(&self, day: Date) -> Vec<&Item> {
        self.items
            .iter()
            .filter(|i| i.status != Status::Cancelled && i.nights().contains(&day))
            .collect()
    }

    /// Items with no date yet, most often ideas, grouped by town (see
    /// `Item::town`) and by title within it; those with no place come last.
    pub fn undated(&self) -> Vec<&Item> {
        let mut v: Vec<(String, &Item)> = self
            .items
            .iter()
            .filter(|i| i.start.is_none())
            .map(|i| (i.town().to_lowercase(), i))
            .collect();
        v.sort_by(|(a, x), (b, y)| {
            (a.is_empty(), a, x.title.to_lowercase()).cmp(&(
                b.is_empty(),
                b,
                y.title.to_lowercase(),
            ))
        });
        v.into_iter().map(|(_, i)| i).collect()
    }

    /// Every currency used by an item other than the home currency.
    pub fn foreign_currencies(&self) -> Vec<String> {
        let mut v: Vec<String> = self
            .items
            .iter()
            .map(|i| i.cost.currency.trim().to_uppercase())
            .filter(|c| !c.is_empty() && *c != self.home_currency)
            .collect();
        v.sort();
        v.dedup();
        v
    }
}

/// A new item id: unique enough across two people's computers.
pub fn new_id() -> String {
    use std::sync::atomic::{AtomicU64, Ordering};
    static COUNT: AtomicU64 = AtomicU64::new(0);
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0);
    let n = COUNT.fetch_add(1, Ordering::Relaxed);
    let mix =
        nanos ^ (std::process::id() as u64).rotate_left(40) ^ n.wrapping_mul(0x9e37_79b9_7f4a_7c15);
    format!("{:x}{:04x}", mix, n & 0xffff)
}

#[cfg(test)]
mod tests {
    use super::*;
    use jiff::civil::date;

    #[test]
    fn stay_nights_stop_before_check_out() {
        let mut s = Item::new(Kind::Stay);
        s.start = Some(When::day(date(2027, 5, 14)));
        s.end = Some(When::day(date(2027, 5, 17)));
        assert_eq!(
            s.nights(),
            vec![date(2027, 5, 14), date(2027, 5, 15), date(2027, 5, 16)]
        );
        s.end = None;
        assert_eq!(s.nights(), vec![date(2027, 5, 14)]);
    }

    #[test]
    fn undated_ideas_group_by_town() {
        let mut t = Trip::new("T");
        for (title, place) in [
            ("Sunday market", "Ratchadamnoen Road, Chiang Mai"),
            ("Pack", ""),
            ("Cooking class", "Hoi An"),
            ("Chatuchak", "Chatuchak, Bangkok"),
            ("Doi Suthep", "Chiang Mai, Thailand"),
            ("Boat", "Somewhere unknown"),
        ] {
            let mut i = Item::new(Kind::Activity);
            i.title = title.into();
            i.place = place.into();
            t.items.push(i);
        }
        let order: Vec<(String, &str)> = t
            .undated()
            .iter()
            .map(|i| (i.town(), i.title.as_str()))
            .collect();
        assert_eq!(
            order,
            vec![
                ("Bangkok".into(), "Chatuchak"),
                ("Chiang Mai".into(), "Doi Suthep"),
                ("Chiang Mai".into(), "Sunday market"),
                ("Hoi An".into(), "Cooking class"),
                ("Somewhere unknown".into(), "Boat"),
                (String::new(), "Pack"),
            ]
        );
    }

    #[test]
    fn unknown_fields_survive_a_round_trip() {
        let json = r#"{"format":1,"name":"T","futureThing":{"a":1},
            "items":[{"id":"x","kind":"meal","later":true}]}"#;
        let t: Trip = serde_json::from_str(json).unwrap();
        assert_eq!(t.items[0].kind, Kind::Meal);
        let back = serde_json::to_value(&t).unwrap();
        assert_eq!(back["futureThing"]["a"], 1);
        assert_eq!(back["items"][0]["later"], true);
    }

    #[test]
    fn kinds_read_and_unknown_ones_are_other() {
        let i: Item = serde_json::from_str(r#"{"kind":"petcare"}"#).unwrap();
        assert_eq!(i.kind, Kind::PetCare);
        let i: Item = serde_json::from_str(r#"{"kind":"insurance"}"#).unwrap();
        assert_eq!(i.kind, Kind::Insurance);
        let i: Item = serde_json::from_str(r#"{"kind":"hovercraft"}"#).unwrap();
        assert_eq!(i.kind, Kind::Other);
        let v = serde_json::to_value(Item::new(Kind::PetCare)).unwrap();
        assert_eq!(v["kind"], "petcare");
        // Unused pet and insurance fields stay out of the file.
        assert!(v.get("pets").is_none() && v.get("excess").is_none());
        let t: Trip = serde_json::from_str(
            r#"{"format":1,"visas":[{"country":"Vietnam","status":"applied"}]}"#,
        )
        .unwrap();
        assert_eq!(t.visas[0].status, VisaStatus::Applied);
    }

    #[test]
    fn modes_read_and_unknown_ones_are_other() {
        let t: Travel = serde_json::from_str(r#"{"mode":"owncar"}"#).unwrap();
        assert_eq!(t.mode, Mode::OwnCar);
        let t: Travel = serde_json::from_str(r#"{"mode":"car"}"#).unwrap();
        assert_eq!(t.mode, Mode::Car);
        let t: Travel = serde_json::from_str(r#"{"mode":"hovercraft"}"#).unwrap();
        assert_eq!(t.mode, Mode::Other);
    }

    #[test]
    fn travel_title_from_details() {
        let mut f = Item::new(Kind::Travel);
        let t = f.travel.as_mut().unwrap();
        t.carrier = "QF".into();
        t.number = "25".into();
        t.from = "Sydney".into();
        t.to = "Tokyo".into();
        assert_eq!(f.display_title(), "QF 25 Sydney to Tokyo");
    }

    #[test]
    fn moving_a_trip_while_planning() {
        let mut t = Trip::new("T");
        assert!(t.planning);
        t.start = Some(date(2026, 12, 4));
        t.end = Some(date(2026, 12, 8));
        let mut idea = Item::new(Kind::Activity);
        idea.start = Some(When::day(date(2026, 12, 5)));
        let mut stay = Item::new(Kind::Stay);
        stay.start = Some(When::day(date(2026, 12, 4)));
        stay.end = Some(When::day(date(2026, 12, 8)));
        stay.cost.due = Some(date(2026, 11, 20));
        t.items.extend([idea, stay]);
        assert!(t.can_move());
        t.move_by(7);
        assert_eq!(t.start, Some(date(2026, 12, 11)));
        assert_eq!(t.end, Some(date(2026, 12, 15)));
        assert_eq!(t.items[0].date(), Some(date(2026, 12, 12)));
        assert_eq!(t.items[1].end.as_ref().unwrap().date, date(2026, 12, 15));
        // A payment date is a real deadline and stays put.
        assert_eq!(t.items[1].cost.due, Some(date(2026, 11, 20)));
        // Once something is booked, the dates no longer move things.
        t.items[1].status = Status::Booked;
        assert!(!t.can_move());
        // Trips saved before planning existed aren't planning.
        let old: Trip = serde_json::from_str(r#"{"name":"Old"}"#).unwrap();
        assert!(!old.planning);
    }

    #[test]
    fn ids_differ() {
        assert_ne!(new_id(), new_id());
    }
}
