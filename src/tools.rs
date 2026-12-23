// Outils : convertisseur pieds/pouces ↔ cm et générateur de mot de passe
use crate::app::Dashboard;
use crate::data::PwEntry;
use crate::ui_util::{avatar, eyebrow, primary_button, tile};
use chrono::Local;
use eframe::egui::{self, vec2, Align, Align2, Layout, RichText, Sense, Stroke, TextEdit, Ui};
use rand::{rngs::OsRng, seq::SliceRandom, Rng};

const IN_CM: f64 = 2.54;
const UPPER: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZ";
const LOWER: &str = "abcdefghijklmnopqrstuvwxyz";
const DIGIT: &str = "0123456789";
const SYMB: &str = "!@#$%^&*()-_=+[]{};:,.?/~";
const AMBIG: &str = "0Ol1I";
const PW_MAX: usize = 50;

fn parse(s: &str) -> Option<f64> {
    s.trim()
        .replace(',', ".")
        .parse::<f64>()
        .ok()
        .filter(|v| v.is_finite() && *v >= 0.0)
}

/// 177.8 → « 177,8 »
fn fr(v: f64, decimals: usize) -> String {
    let s = format!("{:.*}", decimals, v);
    let s = if s.contains('.') {
        s.trim_end_matches('0').trim_end_matches('.').to_string()
    } else {
        s
    };
    s.replace('.', ",")
}

pub struct PwOptions {
    pub len: usize,
    pub upper: bool,
    pub lower: bool,
    pub digit: bool,
    pub symb: bool,
    pub no_ambiguous: bool,
}

impl Default for PwOptions {
    fn default() -> Self {
        Self {
            len: 20,
            upper: true,
            lower: true,
            digit: true,
            symb: true,
            no_ambiguous: false,
        }
    }
}

impl Dashboard {
    /// La case « Outils » : 2 outils par ligne
    pub fn ui_tools(&mut self, ui: &mut Ui) {
        let c = self.colors;
        eyebrow(ui, &c, "Outils");
        ui.add_space(6.0);
        ui.columns(2, |cols| {
            let conv = tile(&mut cols[0], &c, "outil-conv", |ui| {
                ui.horizontal(|ui| {
                    avatar(ui, &c, c.icon_conv, "ft", 36.0);
                    ui.vertical(|ui| {
                        ui.label(RichText::new("Pieds et pouces en cm").strong());
                        ui.label(RichText::new("Convertisseur de tailles").size(12.0).color(c.muted));
                    });
                });
            });
            if conv.clicked() {
                self.show_conv = true;
            }
            let pw = tile(&mut cols[1], &c, "outil-pw", |ui| {
                ui.horizontal(|ui| {
                    avatar(ui, &c, c.icon_pw, "***", 36.0);
                    ui.vertical(|ui| {
                        ui.label(RichText::new("Mot de passe").strong());
                        ui.label(RichText::new("Générateur avec historique").size(12.0).color(c.muted));
                    });
                });
            });
            if pw.clicked() {
                self.show_pw = true;
            }
        });
    }

    /// Les fenêtres des outils, par-dessus le tableau de bord
    pub fn ui_tool_windows(&mut self, ctx: &egui::Context) {
        let mut open = self.show_conv;
        egui::Window::new("Pieds et pouces en cm")
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .default_width(460.0)
            .anchor(Align2::CENTER_CENTER, vec2(0.0, 0.0))
            .show(ctx, |ui| self.ui_converter(ui));
        self.show_conv = open;

        let mut open = self.show_pw;
        egui::Window::new("Générateur de mot de passe")
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .default_width(460.0)
            .anchor(Align2::CENTER_CENTER, vec2(0.0, 0.0))
            .show(ctx, |ui| self.ui_password(ui));
        self.show_pw = open;
    }

    fn set_from_imperial(&mut self) {
        let ft = parse(&self.conv_ft).unwrap_or(0.0);
        let inch = parse(&self.conv_in).unwrap_or(0.0);
        let cm = (ft * 12.0 + inch) * IN_CM;
        self.conv_cm = if cm > 0.0 {
            fr((cm * 10.0).round() / 10.0, 1)
        } else {
            String::new()
        };
    }

    fn set_from_metric(&mut self) {
        match parse(&self.conv_cm) {
            Some(cm) => {
                let total_in = cm / IN_CM;
                let mut ft = (total_in / 12.0).floor();
                let mut inch = ((total_in - ft * 12.0) * 10.0).round() / 10.0;
                if inch >= 12.0 {
                    ft += 1.0;
                    inch -= 12.0;
                }
                self.conv_ft = fr(ft, 0);
                self.conv_in = fr(inch, 1);
            }
            None => {
                self.conv_ft.clear();
                self.conv_in.clear();
            }
        }
    }

    fn ui_converter(&mut self, ui: &mut Ui) {
        let c = self.colors;
        ui.horizontal(|ui| {
            let a = ui.add(TextEdit::singleline(&mut self.conv_ft).desired_width(50.0));
            ui.label("ft");
            let b = ui.add(TextEdit::singleline(&mut self.conv_in).desired_width(60.0));
            ui.label("in");
            ui.label(RichText::new("=").size(18.0).color(c.muted));
            let m = ui.add(TextEdit::singleline(&mut self.conv_cm).desired_width(80.0));
            ui.label("cm");
            if a.changed() || b.changed() {
                self.set_from_imperial();
            }
            if m.changed() {
                self.set_from_metric();
            }
        });
        if let Some(cm) = parse(&self.conv_cm).filter(|v| *v > 0.0) {
            ui.label(
                RichText::new(format!(
                    "{} m · {} pouces au total · {} pieds décimaux",
                    fr(cm / 100.0, 2),
                    fr(cm / IN_CM, 1),
                    fr(cm / 30.48, 2)
                ))
                .size(12.5)
                .color(c.muted),
            );
        }
        ui.add_space(10.0);
        eyebrow(ui, &c, "Tailles courantes");
        egui::Grid::new("tailles")
            .num_columns(2)
            .spacing([24.0, 4.0])
            .show(ui, |ui| {
                let heights: Vec<i32> = (58..=80).collect();
                let half = (heights.len() + 1) / 2;
                for row in 0..half {
                    for col in 0..2 {
                        if let Some(&t) = heights.get(row + col * half) {
                            let cm = t as f64 * IN_CM;
                            let label = format!("{}′{}″   {} cm", t / 12, t % 12, fr(cm, 1));
                            if ui
                                .add(egui::Button::new(RichText::new(label).monospace().size(13.0)).frame(false))
                                .clicked()
                            {
                                self.conv_ft = (t / 12).to_string();
                                self.conv_in = (t % 12).to_string();
                                self.set_from_imperial();
                            }
                        } else {
                            ui.label("");
                        }
                    }
                    ui.end_row();
                }
            });
        ui.add_space(6.0);
        ui.label(
            RichText::new("1 pied = 12 pouces = 30,48 cm · 1 pouce = 2,54 cm")
                .size(11.5)
                .color(c.muted),
        );
    }

    fn generate_password(&mut self) {
        let o = &self.pw_opts;
        let strip = |s: &str| -> Vec<char> {
            s.chars()
                .filter(|ch| !(o.no_ambiguous && AMBIG.contains(*ch)))
                .collect()
        };
        let mut sets: Vec<Vec<char>> = Vec::new();
        if o.upper {
            sets.push(strip(UPPER));
        }
        if o.lower {
            sets.push(strip(LOWER));
        }
        if o.digit {
            sets.push(strip(DIGIT));
        }
        if o.symb {
            sets.push(strip(SYMB));
        }
        if sets.is_empty() {
            self.pw_current = "Coche au moins un type de caractères.".to_string();
            self.pw_bits = 0.0;
            return;
        }
        let all: Vec<char> = sets.concat();
        // au moins un caractère de chaque type coché, tiré par le générateur aléatoire du système
        let mut chars: Vec<char> = sets.iter().map(|s| s[OsRng.gen_range(0..s.len())]).collect();
        while chars.len() < o.len {
            chars.push(all[OsRng.gen_range(0..all.len())]);
        }
        chars.shuffle(&mut OsRng);
        let pw: String = chars.into_iter().collect();
        self.pw_bits = o.len as f64 * (all.len() as f64).log2();
        self.pw_current = pw.clone();
        self.data.pw_history.insert(
            0,
            PwEntry {
                pw,
                at: Local::now().format("%d/%m/%Y %H:%M").to_string(),
            },
        );
        self.data.pw_history.truncate(PW_MAX);
        self.dirty = true;
    }

    fn ui_password(&mut self, ui: &mut Ui) {
        let c = self.colors;
        ui.horizontal(|ui| {
            let shown = if self.pw_current.is_empty() {
                "—".to_string()
            } else {
                self.pw_current.clone()
            };
            ui.add(egui::Label::new(RichText::new(shown).monospace().size(16.0)).wrap());
        });
        ui.horizontal(|ui| {
            if ui.button("Copier").clicked() && self.pw_bits > 0.0 {
                let pw = self.pw_current.clone();
                ui.output_mut(|o| o.copied_text = pw);
            }
            let (label, share, color) = match self.pw_bits {
                b if b <= 0.0 => ("—", 0.0, c.muted),
                b if b < 50.0 => ("Faible", 0.25, c.down),
                b if b < 80.0 => ("Correct", 0.55, c.warn),
                b if b < 110.0 => ("Fort", 0.8, c.up),
                _ => ("Très fort", 1.0, c.up),
            };
            let (rect, _) = ui.allocate_exact_size(vec2(160.0, 6.0), Sense::hover());
            ui.painter().rect_filled(rect, 3.0, c.bg);
            let mut fill = rect;
            fill.set_width(rect.width() * share);
            ui.painter().rect_filled(fill, 3.0, color);
            ui.label(
                RichText::new(if self.pw_bits > 0.0 {
                    format!("{label} · {} bits", self.pw_bits.round())
                } else {
                    label.to_string()
                })
                .size(12.0)
                .color(c.muted),
            );
        });
        ui.add_space(8.0);
        ui.add(egui::Slider::new(&mut self.pw_opts.len, 8..=64).text("caractères"));
        ui.horizontal(|ui| {
            ui.checkbox(&mut self.pw_opts.upper, "A–Z");
            ui.checkbox(&mut self.pw_opts.lower, "a–z");
            ui.checkbox(&mut self.pw_opts.digit, "0–9");
            ui.checkbox(&mut self.pw_opts.symb, "!@#");
        });
        ui.checkbox(
            &mut self.pw_opts.no_ambiguous,
            "Exclure les caractères ambigus (0 O l 1 I)",
        );
        ui.add_space(6.0);
        if primary_button(ui, &c, "Générer").clicked() {
            self.generate_password();
        }

        // Historique
        ui.add_space(10.0);
        ui.separator();
        ui.horizontal(|ui| {
            eyebrow(ui, &c, "Historique");
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let has = !self.data.pw_history.is_empty();
                if ui
                    .add_enabled(
                        has,
                        egui::Button::new(RichText::new("Tout effacer").color(c.down)).frame(false),
                    )
                    .clicked()
                {
                    self.pw_confirm_clear = true;
                }
                let toggle = if self.pw_show { "Masquer" } else { "Afficher" };
                if ui.add_enabled(has, egui::Button::new(toggle).frame(false)).clicked() {
                    self.pw_show = !self.pw_show;
                }
            });
        });
        if self.pw_confirm_clear {
            egui::Frame::none()
                .fill(c.down.gamma_multiply(0.1))
                .rounding(8.0)
                .inner_margin(8.0)
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label("Effacer tout l'historique ?");
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if ui.button("Annuler").clicked() {
                                self.pw_confirm_clear = false;
                            }
                            if ui
                                .add(
                                    egui::Button::new(RichText::new("Effacer").color(c.down))
                                        .stroke(Stroke::new(1.0_f32, c.down)),
                                )
                                .clicked()
                            {
                                self.data.pw_history.clear();
                                self.pw_current.clear();
                                self.pw_bits = 0.0;
                                self.pw_confirm_clear = false;
                                self.dirty = true;
                            }
                        });
                    });
                });
        }
        if self.data.pw_history.is_empty() {
            ui.label(
                RichText::new("Aucun mot de passe généré pour l'instant.")
                    .size(12.5)
                    .color(c.muted),
            );
            return;
        }
        let mut remove: Option<usize> = None;
        egui::ScrollArea::vertical().max_height(240.0).show(ui, |ui| {
            for (i, h) in self.data.pw_history.iter().enumerate() {
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        let shown = if self.pw_show {
                            h.pw.clone()
                        } else {
                            "•".repeat(h.pw.chars().count().min(16))
                        };
                        ui.add(egui::Label::new(RichText::new(shown).monospace().size(13.0)).truncate());
                        ui.label(RichText::new(&h.at).size(11.0).color(c.muted));
                    });
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui.small_button("×").on_hover_text("Supprimer").clicked() {
                            remove = Some(i);
                        }
                        if ui.small_button("Copier").clicked() {
                            let pw = h.pw.clone();
                            ui.output_mut(|o| o.copied_text = pw);
                        }
                    });
                });
            }
        });
        if let Some(i) = remove {
            self.data.pw_history.remove(i);
            self.dirty = true;
        }
    }
}
