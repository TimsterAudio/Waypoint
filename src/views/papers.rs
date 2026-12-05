//! Passports and visas: each traveller's passport, and each visa or travel
//! authorisation, with the days to renew and apply by so they're in time.

use eframe::egui::{self, Ui};
use waypoint_core::{money, Passport, Trip, Visa, VisaStatus};

use crate::app::today;
use crate::theme;
use crate::ui::{self, Btn};
use crate::views::editor::{form_label, line, opt_date};
use crate::views::trip::currency_select;

/// The width of the cards' two columns.
const COLUMN: f32 = 560.0;

pub fn ui(ui: &mut Ui, trip: &mut Trip) {
    let p = ui::pal(ui);
    ui::h1(ui, "Passports and visas");
    ui::para(
        ui,
        "Set a day to renew a passport or apply for a visa, and the Overview reminds you as it \
         comes up. Passports that expire within six months of getting home are flagged too. \
         All of this goes on the phone itinerary, not on the one to share.",
        theme::body(15.0),
        p.ink2,
        680.0,
    );
    let default_day = trip.start.unwrap_or_else(today);
    let home_day = trip.end;
    // Reminders start well ahead of the trip: a visa can take weeks, a
    // passport longer. Never earlier than today.
    let before = |days: i64| {
        default_day
            .checked_sub(jiff::Span::new().days(days))
            .unwrap_or(default_day)
            .max(today())
    };
    let (renew_day, apply_day) = (before(90), before(42));

    ui::panel(ui, |ui| {
        ui::h2(ui, "Passports");
        let mut remove = None;
        for (n, pp) in trip.passports.iter_mut().enumerate() {
            if n > 0 {
                ui.separator();
            }
            if passport(ui, pp, default_day, renew_day, home_day) {
                remove = Some(n);
            }
        }
        if let Some(n) = remove {
            trip.passports.remove(n);
        }
        if trip.passports.is_empty() {
            ui::muted(ui, "No passports yet.");
        }
        if ui::button(ui, "Add a passport", Btn::Secondary).clicked() {
            // The next traveller without one, to save typing.
            let who = trip
                .travellers
                .iter()
                .find(|t| !trip.passports.iter().any(|p| p.who == **t))
                .cloned()
                .unwrap_or_default();
            trip.passports.push(Passport {
                who,
                ..Default::default()
            });
        }
    });

    let home = trip.home_currency.clone();
    ui::panel(ui, |ui| {
        ui::h2(ui, "Visas and travel authorisations");
        let mut remove = None;
        for (n, v) in trip.visas.iter_mut().enumerate() {
            if n > 0 {
                ui.separator();
            }
            if visa(ui, v, default_day, apply_day, &home) {
                remove = Some(n);
            }
        }
        if let Some(n) = remove {
            trip.visas.remove(n);
        }
        if trip.visas.is_empty() {
            ui::muted(
                ui,
                "None yet. Add one for each country that needs a visa, e-visa or ETA, even if \
                 it turns out none is needed: then it's checked.",
            );
        }
        if ui::button(ui, "Add a visa", Btn::Secondary).clicked() {
            trip.visas.push(Visa::default());
        }
    });
}

/// One passport's fields. Returns true when Remove is clicked.
fn passport(
    ui: &mut Ui,
    pp: &mut Passport,
    default_day: jiff::civil::Date,
    renew_day: jiff::civil::Date,
    home: Option<jiff::civil::Date>,
) -> bool {
    let p = ui::pal(ui);
    let id = pp.id.clone();
    let mut remove = false;
    ui.scope(|ui| {
        ui.set_max_width(COLUMN);
        line(ui, "Whose", &mut pp.who, "Name");
        line(ui, "Country", &mut pp.country, "Australia");
        line(ui, "Number", &mut pp.number, "");
        opt_date(
            ui,
            &format!("{id}-expires"),
            "Expires",
            &mut pp.expires,
            default_day,
        );
        if let (Some(exp), Some(home)) = (pp.expires, home) {
            let limit = home
                .checked_add(jiff::Span::new().months(6))
                .unwrap_or(home);
            if exp < limit {
                ui.horizontal(|ui| {
                    form_label(ui, "");
                    ui::small(ui, "Within six months of getting home", p.heat);
                });
            }
        }
        opt_date(
            ui,
            &format!("{id}-renew"),
            "Renew by",
            &mut pp.renew_by,
            renew_day,
        );
        line(ui, "Notes", &mut pp.notes, "");
        ui.horizontal(|ui| {
            form_label(ui, "");
            remove = ui::link(ui, "Remove this passport").clicked();
        });
    });
    remove
}

/// One visa's fields. Returns true when Remove is clicked.
fn visa(
    ui: &mut Ui,
    v: &mut Visa,
    default_day: jiff::civil::Date,
    apply_day: jiff::civil::Date,
    home: &str,
) -> bool {
    let id = v.id.clone();
    let mut remove = false;
    ui.scope(|ui| {
        ui.set_max_width(COLUMN);
        line(ui, "Country", &mut v.country, "Vietnam");
        line(ui, "What", &mut v.kind, "e-visa, ETA, ESTA");
        line(ui, "For", &mut v.who, "Everyone");
        ui.horizontal(|ui| {
            form_label(ui, "Status");
            let labels: Vec<&str> = VisaStatus::ALL.iter().map(|s| s.label()).collect();
            let at = VisaStatus::ALL.iter().position(|s| *s == v.status);
            if let Some(n) = ui::chips(ui, &labels, at) {
                v.status = VisaStatus::ALL[n];
            }
        });
        if v.status == VisaStatus::ToApply {
            opt_date(
                ui,
                &format!("{id}-apply"),
                "Apply by",
                &mut v.apply_by,
                apply_day,
            );
        }
        if matches!(v.status, VisaStatus::Applied | VisaStatus::Granted) {
            line(ui, "Number", &mut v.number, "");
            opt_date(
                ui,
                &format!("{id}-from"),
                "Valid from",
                &mut v.valid_from,
                default_day,
            );
            opt_date(
                ui,
                &format!("{id}-to"),
                "Valid to",
                &mut v.valid_to,
                default_day,
            );
            line(ui, "Entries", &mut v.entries, "Single, multiple");
        }
        if v.status != VisaStatus::NotNeeded {
            line(ui, "Website", &mut v.website, "Where to apply");
            ui.horizontal(|ui| {
                form_label(ui, "Fee");
                let code = if v.cost.currency.is_empty() {
                    home.to_string()
                } else {
                    v.cost.currency.to_uppercase()
                };
                let decimals = money::currency(&code).map(|c| c.decimals).unwrap_or(2);
                let mut amount = (v.cost.amount != 0.0).then_some(v.cost.amount);
                ui::amount_input(
                    ui,
                    egui::Id::new((&id, "fee")),
                    &mut amount,
                    decimals,
                    110.0,
                );
                v.cost.amount = amount.unwrap_or(0.0);
                let mut c = v.cost.currency.clone();
                currency_select(ui, &format!("{id}-currency"), &mut c, home);
                if c != v.cost.currency {
                    v.cost.currency = if c == home { String::new() } else { c };
                }
                if v.cost.amount > 0.0 {
                    let mut paid = v.cost.paid >= v.cost.amount;
                    if ui.checkbox(&mut paid, "Paid").changed() {
                        v.cost.paid = if paid { v.cost.amount } else { 0.0 };
                    }
                }
            });
        }
        line(ui, "Notes", &mut v.notes, "");
        ui.horizontal(|ui| {
            form_label(ui, "");
            remove = ui::link(ui, "Remove this visa").clicked();
        });
    });
    remove
}
