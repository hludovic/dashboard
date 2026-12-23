// Petits éléments d'interface partagés
use crate::theme::Colors;
use eframe::egui::{self, Align2, Color32, FontId, Margin, Response, RichText, Sense, Stroke, Ui};
use std::hash::Hash;

pub const JOURS_COURTS: [&str; 7] = ["lun.", "mar.", "mer.", "jeu.", "ven.", "sam.", "dim."];
pub const MOIS: [&str; 12] = [
    "janvier",
    "février",
    "mars",
    "avril",
    "mai",
    "juin",
    "juillet",
    "août",
    "septembre",
    "octobre",
    "novembre",
    "décembre",
];
pub const MOIS_COURTS: [&str; 12] = [
    "janv.", "févr.", "mars", "avr.", "mai", "juin", "juil.", "août", "sept.", "oct.", "nov.", "déc.",
];

/// 368 → « 6 h 08 », 32 → « 32 min »
pub fn dur(minutes: f64) -> String {
    let t = minutes.round().max(0.0) as i64;
    if t >= 60 {
        format!("{} h {:02}", t / 60, t % 60)
    } else {
        format!("{t} min")
    }
}

pub fn capitalize(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
        None => String::new(),
    }
}

/// Une case du tableau de bord
pub fn card<R>(ui: &mut Ui, c: &Colors, add: impl FnOnce(&mut Ui) -> R) -> R {
    egui::Frame::none()
        .fill(c.surface)
        .stroke(Stroke::new(1.0_f32, c.line))
        .rounding(14.0)
        .inner_margin(16.0)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            add(ui)
        })
        .inner
}

/// Petit titre en capitales
pub fn eyebrow(ui: &mut Ui, c: &Colors, text: &str) {
    ui.label(RichText::new(text.to_uppercase()).size(11.5).strong().color(c.muted));
}

/// Pastille colorée (« Pause dans 1 h 45 »)
pub fn pill(ui: &mut Ui, text: &str, color: Color32) {
    egui::Frame::none()
        .fill(color.gamma_multiply(0.12))
        .stroke(Stroke::new(1.0_f32, color.gamma_multiply(0.5)))
        .rounding(99.0)
        .inner_margin(Margin::symmetric(8.0, 2.0))
        .show(ui, |ui| {
            ui.label(RichText::new(text).size(12.0).color(color));
        });
}

/// Bouton plein dans la couleur d'accent
pub fn primary_button(ui: &mut Ui, c: &Colors, text: &str) -> Response {
    ui.add(
        // pas de .strong() : egui remplacerait la couleur du texte par celle du gras
        egui::Button::new(RichText::new(text).color(c.on(c.ink)))
            .fill(c.ink)
            .stroke(Stroke::new(1.0_f32, c.ink)),
    )
}

/// Carré coloré avec une ou deux lettres (icônes des outils et des favoris)
pub fn avatar(ui: &mut Ui, c: &Colors, color: Color32, text: &str, size: f32) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(size, size), Sense::hover());
    let p = ui.painter();
    p.rect_filled(rect, size * 0.25, color);
    p.text(
        rect.center(),
        Align2::CENTER_CENTER,
        text,
        FontId::monospace(size * 0.4),
        c.on(color),
    );
}

/// Une tuile cliquable (bordure, survol en couleur d'accent)
pub fn tile(ui: &mut Ui, c: &Colors, id: impl Hash, draw: impl FnOnce(&mut Ui)) -> Response {
    let inner = egui::Frame::none()
        .fill(c.surface)
        .stroke(Stroke::new(1.0_f32, c.line))
        .rounding(10.0)
        .inner_margin(Margin::symmetric(12.0, 10.0))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            draw(ui);
        });
    let rect = inner.response.rect;
    let r = ui.interact(rect, ui.id().with(id), Sense::click());
    if r.hovered() {
        ui.painter().rect_stroke(rect, 10.0, Stroke::new(1.0_f32, c.ink));
    }
    r.on_hover_cursor(egui::CursorIcon::PointingHand)
}
