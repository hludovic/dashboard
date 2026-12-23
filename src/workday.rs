// Journée de travail : 8 h 30 – 12 h 00, pause, 13 h 00 – 17 h 36
use crate::theme::Colors;
use crate::ui_util::{dur, eyebrow, pill};
use chrono::{Datelike, Local, Timelike, Weekday};
use eframe::egui::{pos2, vec2, Align, Align2, FontId, Layout, Rect, RichText, Sense, Stroke, Ui};

pub const START: f64 = 510.0; // 8 h 30
pub const LUNCH: f64 = 720.0; // 12 h 00
pub const BACK: f64 = 780.0; // 13 h 00
pub const END: f64 = 1056.0; // 17 h 36

#[derive(PartialEq, Clone, Copy)]
pub enum Phase {
    Weekend,
    Before,
    Morning,
    Lunch,
    Afternoon,
    Done,
}

/// Position sur la barre, de 0 (8 h 30) à 1 (17 h 36), en heure réelle
pub fn at(m: f64) -> f64 {
    ((m - START) / (END - START)).clamp(0.0, 1.0)
}

pub fn current() -> (Phase, f64) {
    let now = Local::now();
    let m = now.hour() as f64 * 60.0 + now.minute() as f64 + now.second() as f64 / 60.0;
    let phase = match now.weekday() {
        Weekday::Sat | Weekday::Sun => Phase::Weekend,
        _ if m < START => Phase::Before,
        _ if m < LUNCH => Phase::Morning,
        _ if m < BACK => Phase::Lunch,
        _ if m < END => Phase::Afternoon,
        _ => Phase::Done,
    };
    (phase, m)
}

pub fn show(ui: &mut Ui, c: &Colors) {
    let (phase, m) = current();
    let pos = if phase == Phase::Weekend { 0.0 } else { at(m) };
    let title = match phase {
        Phase::Weekend => "C'est le week-end".to_string(),
        Phase::Before => format!("Début dans {}", dur(START - m)),
        Phase::Lunch => format!("Pause déjeuner · il reste {}", dur(END - m)),
        Phase::Done => "Journée terminée".to_string(),
        _ => format!("Il reste {}", dur(END - m)),
    };
    let pct = if phase != Phase::Weekend && pos > 0.0 && pos < 1.0 {
        Some((pos * 100.0).floor() as i64)
    } else {
        None
    };
    let fill = match phase {
        Phase::Lunch => c.warn,
        Phase::Done => c.up,
        _ => c.ink,
    };

    // En-tête : titre, pastille avant la pause, décompte et pourcentage
    ui.horizontal(|ui| {
        eyebrow(ui, c, "Journée de travail");
        if phase == Phase::Morning {
            pill(ui, &format!("Pause dans {}", dur(LUNCH - m)), c.warn);
        }
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if let Some(p) = pct {
                ui.spacing_mut().item_spacing.x = 2.0;
                ui.label(RichText::new("%").size(13.0).color(c.muted));
                ui.label(RichText::new(p.to_string()).size(13.0).color(c.muted));
                ui.add_space(14.0);
            }
            ui.label(RichText::new(title).size(17.0).strong().color(c.fg));
        });
    });
    ui.add_space(10.0);

    // La barre : remplissage en heure réelle, pause hachurée à sa vraie largeur
    let w = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(vec2(w, 16.0), Sense::hover());
    let x0 = rect.left() + rect.width() * at(LUNCH) as f32;
    let x1 = rect.left() + rect.width() * at(BACK) as f32;
    {
        let p = ui.painter();
        p.rect(rect, 8.0, c.bg, Stroke::new(1.0_f32, c.line));
        if pos > 0.0 {
            let fx = (rect.left() + rect.width() * pos as f32).max(rect.left() + rect.height());
            p.rect_filled(Rect::from_min_max(rect.min, pos2(fx, rect.bottom())), 8.0, fill);
        }
        let lr = Rect::from_min_max(pos2(x0, rect.top() + 1.0), pos2(x1, rect.bottom() - 1.0));
        let hp = p.with_clip_rect(lr);
        hp.rect_filled(lr, 0.0, c.surface);
        let mut x = lr.left() - lr.height();
        while x < lr.right() {
            hp.line_segment(
                [pos2(x, lr.bottom()), pos2(x + lr.height(), lr.top())],
                Stroke::new(1.5_f32, c.muted),
            );
            x += 5.0;
        }
        for xe in [x0, x1] {
            p.line_segment(
                [pos2(xe, rect.top() + 1.0), pos2(xe, rect.bottom() - 1.0)],
                Stroke::new(2.0_f32, c.surface),
            );
        }
    }

    // Les heures sous la barre
    let (lab, _) = ui.allocate_exact_size(vec2(w, 20.0), Sense::hover());
    let p = ui.painter();
    let f = FontId::proportional(12.5);
    let y = lab.top() + 5.0;
    p.text(pos2(lab.left(), y), Align2::LEFT_TOP, "8 h 30", f.clone(), c.muted);
    let cx = (x0 + x1) / 2.0;
    p.line_segment(
        [pos2(cx, lab.top()), pos2(cx, lab.top() + 4.0)],
        Stroke::new(2.0_f32, c.muted),
    );
    p.text(pos2(cx, y), Align2::CENTER_TOP, "12 h 00 – 13 h 00", f.clone(), c.muted);
    p.text(pos2(lab.right(), y), Align2::RIGHT_TOP, "17 h 36", f, c.muted);
}
