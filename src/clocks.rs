// Horloges Paris / Guadeloupe
use crate::theme::Colors;
use crate::ui_util::{eyebrow, JOURS_COURTS, MOIS_COURTS};
use chrono::{Datelike, NaiveDateTime, Timelike, Utc};
use chrono_tz::{America::Guadeloupe, Europe::Paris};
use eframe::egui::{self, Align, Layout, RichText, Ui};

pub fn show(ui: &mut Ui, c: &Colors) {
    let now = Utc::now();
    let pa = now.with_timezone(&Paris).naive_local();
    let gp = now.with_timezone(&Guadeloupe).naive_local();
    // −5 h en heure d'hiver, −6 h en heure d'été (la Guadeloupe ne change pas d'heure)
    let diff = (gp - pa).num_minutes() as f64 / 60.0;
    ui.columns(2, |cols| {
        clock(&mut cols[0], c, "Paris", pa, None);
        clock(&mut cols[1], c, "Guadeloupe", gp, Some(diff));
    });
}

fn clock(ui: &mut Ui, c: &Colors, city: &str, t: NaiveDateTime, diff: Option<f64>) {
    eyebrow(ui, c, city);
    // hauteur bornée : sinon la mise en page prend toute la colonne et pousse la suite hors de la fenêtre
    ui.allocate_ui_with_layout(
        egui::vec2(ui.available_width(), 36.0),
        Layout::left_to_right(Align::Max),
        |ui| {
            ui.spacing_mut().item_spacing.x = 2.0;
            ui.label(
                RichText::new(format!("{:02}:{:02}", t.hour(), t.minute()))
                    .monospace()
                    .size(28.0)
                    .strong(),
            );
            ui.label(
                RichText::new(format!(":{:02}", t.second()))
                    .monospace()
                    .size(14.0)
                    .color(c.muted),
            );
        },
    );
    ui.horizontal(|ui| {
        let jour = JOURS_COURTS[t.weekday().num_days_from_monday() as usize];
        ui.label(
            RichText::new(format!("{} {} {}", jour, t.day(), MOIS_COURTS[t.month0() as usize]))
                .size(12.5)
                .color(c.muted),
        );
        if let Some(d) = diff {
            let sign = if d > 0.0 { "+" } else { "−" };
            ui.label(
                RichText::new(format!("{sign}{} h", d.abs()))
                    .size(11.5)
                    .color(c.ink)
                    .background_color(c.ink_soft),
            );
        }
    });
}
