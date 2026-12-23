// Calendrier mensuel : semaines du lundi, jours fériés français, jour de paie le 29
use crate::app::Dashboard;
use crate::ui_util::{capitalize, MOIS};
use chrono::{Datelike, Days, Local, NaiveDate};
use eframe::egui::{vec2, Align, Align2, FontId, Layout, RichText, Sense, Stroke, Ui};

/// Dimanche de Pâques (algorithme de Meeus)
fn easter(y: i32) -> NaiveDate {
    let a = y % 19;
    let b = y / 100;
    let c = y % 100;
    let d = b / 4;
    let e = b % 4;
    let f = (b + 8) / 25;
    let g = (b - f + 1) / 3;
    let h = (19 * a + b - d - g + 15) % 30;
    let i = c / 4;
    let k = c % 4;
    let l = (32 + 2 * e + 2 * i - h - k) % 7;
    let m = (a + 11 * h + 22 * l) / 451;
    let month = (h + l - 7 * m + 114) / 31;
    let day = (h + l - 7 * m + 114) % 31 + 1;
    NaiveDate::from_ymd_opt(y, month as u32, day as u32).expect("date de Pâques")
}

pub fn holidays(y: i32) -> Vec<(NaiveDate, &'static str)> {
    let e = easter(y);
    let plus = |n: u64| e.checked_add_days(Days::new(n)).expect("date");
    let d = |m: u32, j: u32| NaiveDate::from_ymd_opt(y, m, j).expect("date");
    vec![
        (d(1, 1), "Jour de l'an"),
        (plus(1), "Lundi de Pâques"),
        (d(5, 1), "Fête du Travail"),
        (d(5, 8), "Victoire 1945"),
        (plus(39), "Ascension"),
        (plus(50), "Lundi de Pentecôte"),
        (d(7, 14), "Fête nationale"),
        (d(8, 15), "Assomption"),
        (d(11, 1), "Toussaint"),
        (d(11, 11), "Armistice"),
        (d(12, 25), "Noël"),
    ]
}

pub fn days_in_month(y: i32, m: u32) -> u32 {
    let (ny, nm) = if m == 12 { (y + 1, 1) } else { (y, m + 1) };
    let first_next = NaiveDate::from_ymd_opt(ny, nm, 1).expect("date");
    first_next.pred_opt().expect("date").day()
}

impl Dashboard {
    pub fn ui_calendar(&mut self, ui: &mut Ui) {
        let c = self.colors;
        let today = Local::now().date_naive();

        ui.horizontal(|ui| {
            ui.label(
                RichText::new(format!(
                    "{} {}",
                    capitalize(MOIS[self.cal_month as usize - 1]),
                    self.cal_year
                ))
                .size(17.0)
                .strong(),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui.small_button("›").on_hover_text("Mois suivant").clicked() {
                    if self.cal_month == 12 {
                        self.cal_month = 1;
                        self.cal_year += 1;
                    } else {
                        self.cal_month += 1;
                    }
                }
                if ui.small_button("Aujourd'hui").clicked() {
                    self.cal_year = today.year();
                    self.cal_month = today.month();
                }
                if ui.small_button("‹").on_hover_text("Mois précédent").clicked() {
                    if self.cal_month == 1 {
                        self.cal_month = 12;
                        self.cal_year -= 1;
                    } else {
                        self.cal_month -= 1;
                    }
                }
            });
        });
        ui.add_space(8.0);

        let (y, mo) = (self.cal_year, self.cal_month);
        let first = NaiveDate::from_ymd_opt(y, mo, 1).expect("date");
        let days = days_in_month(y, mo);
        let offset = first.weekday().num_days_from_monday() as usize;
        let pay_day = days.min(29); // le 29, ou le dernier jour en février
        let hol = holidays(y);
        let gap = 3.0;

        ui.scope(|ui| {
            ui.spacing_mut().item_spacing = vec2(gap, 2.0);
            let cw = ((ui.available_width() - gap * 6.0) / 7.0).floor();
            ui.horizontal(|ui| {
                for name in ["lun", "mar", "mer", "jeu", "ven", "sam", "dim"] {
                    let (r, _) = ui.allocate_exact_size(vec2(cw, 18.0), Sense::hover());
                    ui.painter().text(
                        r.center(),
                        Align2::CENTER_CENTER,
                        name.to_uppercase(),
                        FontId::proportional(10.5),
                        c.muted,
                    );
                }
            });
            let rows = (offset + days as usize + 6) / 7;
            for row in 0..rows {
                ui.horizontal(|ui| {
                    for col in 0..7 {
                        let idx = row * 7 + col;
                        let (rect, resp) = ui.allocate_exact_size(vec2(cw, 26.0), Sense::hover());
                        if idx < offset || idx >= offset + days as usize {
                            continue;
                        }
                        let d = (idx - offset + 1) as u32;
                        let date = NaiveDate::from_ymd_opt(y, mo, d).expect("date");
                        let holiday = hol.iter().find(|(h, _)| *h == date).map(|(_, n)| *n);
                        let is_today = date == today;
                        let is_pay = d == pay_day;
                        let p = ui.painter();
                        let mut text = if holiday.is_some() {
                            c.down
                        } else if col >= 5 {
                            c.muted
                        } else {
                            c.fg
                        };
                        if is_today {
                            p.rect_filled(rect, 6.0, c.ink);
                            text = c.on(c.ink);
                            if is_pay {
                                p.rect_stroke(rect.shrink(1.0), 6.0, Stroke::new(2.0_f32, c.up));
                            }
                        } else if is_pay {
                            p.rect_filled(rect, 6.0, c.up.gamma_multiply(0.16));
                            p.rect_stroke(rect.shrink(0.5), 6.0, Stroke::new(1.5_f32, c.up));
                            text = c.up;
                        }
                        p.text(
                            rect.center(),
                            Align2::CENTER_CENTER,
                            d.to_string(),
                            FontId::monospace(13.0),
                            text,
                        );
                        let tip: Vec<&str> = holiday.into_iter().chain(is_pay.then_some("Jour de paie")).collect();
                        if !tip.is_empty() {
                            resp.on_hover_text(tip.join(" · "));
                        }
                    }
                });
            }
        });

        let in_month: Vec<String> = hol
            .iter()
            .filter(|(h, _)| h.month() == mo)
            .map(|(h, n)| format!("{} : {}", h.day(), n))
            .collect();
        if !in_month.is_empty() {
            ui.add_space(6.0);
            ui.label(
                RichText::new(format!("Férié · {}", in_month.join(" · ")))
                    .size(12.0)
                    .color(c.muted),
            );
        }
    }
}
