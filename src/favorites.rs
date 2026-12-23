// Favoris : par catégorie, 2 par ligne, mode « Gérer » pour ajouter, modifier, supprimer, réordonner, exporter et importer
use crate::app::Dashboard;
use crate::data::Favorite;
use crate::theme::Colors;
use crate::ui_util::{avatar, capitalize, eyebrow, primary_button};
use eframe::egui::{self, vec2, Align, Align2, Color32, Layout, Margin, RichText, Sense, Stroke, TextEdit, Ui};
use serde::{Deserialize, Serialize};
use std::time::Instant;

pub const ICON_COLORS: [&str; 11] = [
    "#2450d8", "#0e7490", "#0f7a4a", "#65a30d", "#a86a00", "#ea580c", "#c0352b", "#db2777", "#7c3aed", "#475569",
    "#141b22",
];
const NOCAT: &str = "Sans catégorie";

pub struct FavEdit {
    pub id: Option<u64>,
    pub url: String,
    pub name: String,
    pub cat: String,
    pub desc: String,
    pub color: Option<String>,
    pub err: String,
}

impl FavEdit {
    fn empty() -> Self {
        Self {
            id: None,
            url: String::new(),
            name: String::new(),
            cat: String::new(),
            desc: String::new(),
            color: None,
            err: String::new(),
        }
    }
    fn from(f: &Favorite) -> Self {
        Self {
            id: Some(f.id),
            url: f.url.clone(),
            name: f.name.clone(),
            cat: f.cat.clone(),
            desc: f.desc.clone(),
            color: f.color.clone(),
            err: String::new(),
        }
    }
}

enum Act {
    Open(String),
    Edit(u64),
    Ask(u64),
    Cancel,
    Delete(u64),
    MoveFav(u64, i32),
    MoveCat(String, i32),
}

/// Format d'échange, compatible avec l'export de la version HTML
#[derive(Serialize, Deserialize)]
struct Exchange {
    url: String,
    #[serde(default)]
    name: String,
    #[serde(default)]
    cat: String,
    #[serde(default)]
    desc: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    color: Option<String>,
}

pub fn norm_url(u: &str) -> Option<String> {
    let u = u.trim();
    if u.is_empty() || u.contains(' ') {
        return None;
    }
    let full = if u.contains("://") {
        u.to_string()
    } else {
        format!("https://{u}")
    };
    let lower = full.to_lowercase();
    if !(lower.starts_with("http://") || lower.starts_with("https://")) {
        return None;
    }
    let h = host(&full);
    if h.is_empty() || !(h.contains('.') || h.starts_with("localhost")) {
        return None;
    }
    Some(full)
}

pub fn host(u: &str) -> String {
    let rest = u.split("://").nth(1).unwrap_or(u);
    let h = rest
        .split(|ch: char| ch == '/' || ch == '?' || ch == '#')
        .next()
        .unwrap_or("");
    let h = h.rsplit('@').next().unwrap_or(h);
    h.trim_start_matches("www.").to_lowercase()
}

fn name_from(url: &str) -> String {
    let h = host(url);
    let parts: Vec<&str> = h.split(':').next().unwrap_or("").split('.').collect();
    let n = if parts.len() >= 2 {
        parts[parts.len() - 2]
    } else {
        parts[0]
    };
    capitalize(n)
}

fn parse_hex(s: &str) -> Option<Color32> {
    let s = s.trim_start_matches('#');
    if s.len() != 6 {
        return None;
    }
    u32::from_str_radix(s, 16).ok().map(crate::theme::hex)
}

fn hsl(h: f32, s: f32, l: f32) -> Color32 {
    let c = (1.0 - (2.0 * l - 1.0).abs()) * s;
    let x = c * (1.0 - ((h / 60.0) % 2.0 - 1.0).abs());
    let m = l - c / 2.0;
    let (r, g, b) = match h as u32 {
        0..=59 => (c, x, 0.0),
        60..=119 => (x, c, 0.0),
        120..=179 => (0.0, c, x),
        180..=239 => (0.0, x, c),
        240..=299 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    Color32::from_rgb(
        ((r + m) * 255.0) as u8,
        ((g + m) * 255.0) as u8,
        ((b + m) * 255.0) as u8,
    )
}

fn auto_color(url: &str) -> Color32 {
    let h = host(url).bytes().fold(0u32, |acc, b| (acc * 31 + b as u32) % 360);
    hsl(h as f32, 0.55, 0.45)
}

fn icon_color(url: &str, color: &Option<String>) -> Color32 {
    color.as_deref().and_then(parse_hex).unwrap_or_else(|| auto_color(url))
}

fn initial(name: &str) -> String {
    name.chars()
        .next()
        .map(|ch| ch.to_uppercase().collect())
        .unwrap_or_else(|| "?".to_string())
}

fn cat_of(f: &Favorite) -> String {
    if f.cat.trim().is_empty() {
        NOCAT.to_string()
    } else {
        f.cat.trim().to_string()
    }
}

impl Dashboard {
    /// Les catégories dans l'ordre choisi ; une nouvelle catégorie arrive en bas
    fn ordered_cats(&mut self) -> Vec<String> {
        let mut present: Vec<String> = Vec::new();
        for f in &self.data.favorites {
            let c = cat_of(f);
            if !present.contains(&c) {
                present.push(c);
            }
        }
        let mut order: Vec<String> = self
            .data
            .cat_order
            .iter()
            .filter(|c| present.contains(c))
            .cloned()
            .collect();
        for c in present {
            if !order.contains(&c) {
                order.push(c);
            }
        }
        if order != self.data.cat_order {
            self.data.cat_order = order.clone();
            self.dirty = true;
        }
        order
    }

    pub fn ui_favorites(&mut self, ui: &mut Ui) {
        let c = self.colors;
        let mut act: Option<Act> = None;

        ui.horizontal(|ui| {
            eyebrow(ui, &c, "Favoris");
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if self.fav_manage {
                    if ui.button("Terminé").clicked() {
                        self.fav_manage = false;
                        self.fav_confirm = None;
                    }
                    if primary_button(ui, &c, "+ Ajouter").clicked() {
                        self.fav_edit = Some(FavEdit::empty());
                    }
                } else if ui.button("Gérer").clicked() {
                    self.fav_manage = true;
                }
            });
        });
        if self.fav_manage {
            ui.label(RichText::new("« Modifier » change l'adresse, le nom, la catégorie, la description ou la couleur de l'icône. Les flèches déplacent un favori ou une catégorie.").size(12.0).color(c.muted));
        }

        if self.data.favorites.is_empty() {
            ui.add_space(8.0);
            ui.label(RichText::new("Aucun favori pour l'instant. Clique sur « Gérer » puis « + Ajouter », et colle l'adresse d'un site que tu utilises au travail.").size(13.0).color(c.muted));
        }

        let cats = self.ordered_cats();
        let ncat = cats.len();
        for (ci, cat) in cats.iter().enumerate() {
            let items: Vec<Favorite> = self
                .data
                .favorites
                .iter()
                .filter(|f| cat_of(f) == *cat)
                .cloned()
                .collect();
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                eyebrow(ui, &c, cat);
                ui.label(RichText::new(items.len().to_string()).size(11.0).color(c.muted));
                if self.fav_manage && ncat > 1 {
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui
                            .add_enabled(ci + 1 < ncat, egui::Button::new("↓"))
                            .on_hover_text("Descendre la catégorie")
                            .clicked()
                        {
                            act = Some(Act::MoveCat(cat.clone(), 1));
                        }
                        if ui
                            .add_enabled(ci > 0, egui::Button::new("↑"))
                            .on_hover_text("Monter la catégorie")
                            .clicked()
                        {
                            act = Some(Act::MoveCat(cat.clone(), -1));
                        }
                    });
                }
            });
            for chunk in items.chunks(2) {
                ui.columns(2, |cols| {
                    for (i, f) in chunk.iter().enumerate() {
                        self.fav_tile(&mut cols[i], &c, f, &mut act);
                    }
                });
            }
        }

        if self.fav_manage {
            ui.add_space(10.0);
            ui.allocate_ui_with_layout(
                vec2(ui.available_width(), 28.0),
                Layout::right_to_left(Align::Center),
                |ui| {
                    if ui.button("Importer").clicked() {
                        self.import_favorites();
                    }
                    if ui.button("Exporter").clicked() {
                        self.export_favorites();
                    }
                },
            );
        }
        if let Some((msg, t)) = &self.fav_msg {
            if t.elapsed().as_secs() < 4 {
                ui.label(RichText::new(msg).size(12.5).color(c.muted));
            }
        }

        match act {
            Some(Act::Open(url)) => ui.ctx().open_url(egui::OpenUrl::new_tab(url)),
            Some(Act::Edit(id)) => {
                if let Some(f) = self.data.favorites.iter().find(|f| f.id == id) {
                    self.fav_edit = Some(FavEdit::from(f));
                }
            }
            Some(Act::Ask(id)) => self.fav_confirm = Some(id),
            Some(Act::Cancel) => self.fav_confirm = None,
            Some(Act::Delete(id)) => {
                self.data.favorites.retain(|f| f.id != id);
                self.fav_confirm = None;
                self.toast("Favori supprimé");
                self.dirty = true;
            }
            Some(Act::MoveFav(id, dir)) => {
                if let Some(i) = self.data.favorites.iter().position(|f| f.id == id) {
                    let cat = cat_of(&self.data.favorites[i]);
                    let same: Vec<usize> = (0..self.data.favorites.len())
                        .filter(|&j| cat_of(&self.data.favorites[j]) == cat)
                        .collect();
                    if let Some(k) = same.iter().position(|&j| j == i) {
                        let nk = k as i32 + dir;
                        if nk >= 0 && (nk as usize) < same.len() {
                            self.data.favorites.swap(i, same[nk as usize]);
                            self.dirty = true;
                        }
                    }
                }
            }
            Some(Act::MoveCat(cat, dir)) => {
                if let Some(k) = self.data.cat_order.iter().position(|c| *c == cat) {
                    let nk = k as i32 + dir;
                    if nk >= 0 && (nk as usize) < self.data.cat_order.len() {
                        self.data.cat_order.swap(k, nk as usize);
                        self.dirty = true;
                    }
                }
            }
            None => {}
        }
    }

    fn fav_tile(&self, ui: &mut Ui, c: &Colors, f: &Favorite, act: &mut Option<Act>) {
        let manage = self.fav_manage;
        let asking = self.fav_confirm == Some(f.id);
        let frame = egui::Frame::none()
            .fill(if asking { c.down.gamma_multiply(0.08) } else { c.surface })
            .stroke(Stroke::new(1.0_f32, if asking { c.down } else { c.line }))
            .rounding(10.0)
            .inner_margin(Margin::symmetric(10.0, 8.0));
        let second = if f.desc.trim().is_empty() {
            host(&f.url)
        } else {
            f.desc.clone()
        };
        let rect = frame
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    avatar(ui, c, icon_color(&f.url, &f.color), &initial(&f.name), 32.0);
                    let texts = |ui: &mut Ui| {
                        ui.add(egui::Label::new(RichText::new(&f.name).strong()).truncate());
                        ui.add(egui::Label::new(RichText::new(&second).size(12.0).color(c.muted)).truncate());
                    };
                    if manage {
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if asking {
                                if ui.small_button("Non").clicked() {
                                    *act = Some(Act::Cancel);
                                }
                                if ui
                                    .add(egui::Button::new(RichText::new("Oui").color(c.down)).small())
                                    .clicked()
                                {
                                    *act = Some(Act::Delete(f.id));
                                }
                                ui.label(RichText::new("Supprimer ?").size(12.5));
                            } else {
                                if ui.small_button("×").on_hover_text("Supprimer").clicked() {
                                    *act = Some(Act::Ask(f.id));
                                }
                                if ui.small_button("Modifier").clicked() {
                                    *act = Some(Act::Edit(f.id));
                                }
                                if ui.small_button("→").on_hover_text("Reculer").clicked() {
                                    *act = Some(Act::MoveFav(f.id, 1));
                                }
                                if ui.small_button("←").on_hover_text("Avancer").clicked() {
                                    *act = Some(Act::MoveFav(f.id, -1));
                                }
                            }
                            ui.with_layout(Layout::top_down(Align::Min), texts);
                        });
                    } else {
                        ui.vertical(texts);
                    }
                });
            })
            .response
            .rect;
        if !manage {
            let r = ui.interact(rect, ui.id().with(("favori", f.id)), Sense::click());
            if r.hovered() {
                ui.painter().rect_stroke(rect, 10.0, Stroke::new(1.0_f32, c.ink));
            }
            let tip = if f.desc.trim().is_empty() {
                f.url.clone()
            } else {
                format!("{}\n{}", f.desc, f.url)
            };
            if r.on_hover_text(tip)
                .on_hover_cursor(egui::CursorIcon::PointingHand)
                .clicked()
            {
                *act = Some(Act::Open(f.url.clone()));
            }
        }
    }

    fn toast(&mut self, msg: impl Into<String>) {
        self.fav_msg = Some((msg.into(), Instant::now()));
    }

    /// La fenêtre « Modifier le favori » / « Nouveau favori »
    pub fn ui_fav_edit(&mut self, ctx: &egui::Context) {
        let Some(mut ed) = self.fav_edit.take() else { return };
        let c = self.colors;
        let cats: Vec<String> = self
            .data
            .cat_order
            .iter()
            .filter(|x| x.as_str() != NOCAT)
            .cloned()
            .collect();
        let (mut save, mut cancel) = (false, false);
        let title = if ed.id.is_some() {
            "Modifier le favori"
        } else {
            "Nouveau favori"
        };
        egui::Window::new(title)
            .collapsible(false)
            .resizable(false)
            .default_width(440.0)
            .anchor(Align2::CENTER_CENTER, vec2(0.0, 0.0))
            .show(ctx, |ui| {
                let preview_name = if ed.name.trim().is_empty() {
                    norm_url(&ed.url)
                        .map(|u| name_from(&u))
                        .unwrap_or_else(|| "?".to_string())
                } else {
                    ed.name.trim().to_string()
                };
                ui.horizontal(|ui| {
                    avatar(ui, &c, icon_color(&ed.url, &ed.color), &initial(&preview_name), 40.0);
                    ui.vertical(|ui| {
                        ui.label(RichText::new(&preview_name).strong().size(15.0));
                        ui.label(RichText::new(host(&ed.url)).monospace().size(11.5).color(c.muted));
                    });
                });
                ui.add_space(8.0);
                ui.label(RichText::new("Adresse du site").size(12.0).color(c.muted));
                ui.add(
                    TextEdit::singleline(&mut ed.url)
                        .hint_text("https://…")
                        .desired_width(f32::INFINITY),
                );
                ui.label(RichText::new("Nom").size(12.0).color(c.muted));
                ui.add(
                    TextEdit::singleline(&mut ed.name)
                        .hint_text("Rempli à partir de l'adresse")
                        .desired_width(f32::INFINITY),
                );
                ui.label(RichText::new("Catégorie").size(12.0).color(c.muted));
                ui.add(
                    TextEdit::singleline(&mut ed.cat)
                        .hint_text("ex. Outils, Docs, Admin")
                        .desired_width(f32::INFINITY),
                );
                if !cats.is_empty() {
                    ui.horizontal_wrapped(|ui| {
                        for cat in &cats {
                            if ui.small_button(cat).clicked() {
                                ed.cat = cat.clone();
                            }
                        }
                    });
                }
                ui.label(RichText::new("Description").size(12.0).color(c.muted));
                ui.add(
                    TextEdit::singleline(&mut ed.desc)
                        .hint_text("ex. Suivi des tickets de l'équipe")
                        .char_limit(120)
                        .desired_width(f32::INFINITY),
                );
                ui.add_space(6.0);
                ui.label(RichText::new("Couleur de l'icône").size(12.0).color(c.muted));
                ui.horizontal_wrapped(|ui| {
                    for col in ICON_COLORS {
                        let selected = ed.color.as_deref() == Some(col);
                        let fill = parse_hex(col).unwrap_or(Color32::GRAY);
                        let b = egui::Button::new("")
                            .fill(fill)
                            .min_size(vec2(24.0, 24.0))
                            .stroke(if selected {
                                Stroke::new(2.5_f32, c.fg)
                            } else {
                                Stroke::NONE
                            });
                        if ui.add(b).on_hover_text(col).clicked() {
                            ed.color = Some(col.to_string());
                        }
                    }
                    if ui.selectable_label(ed.color.is_none(), "Auto").clicked() {
                        ed.color = None;
                    }
                });
                if !ed.err.is_empty() {
                    ui.add_space(4.0);
                    ui.label(RichText::new(&ed.err).size(12.5).color(c.down));
                }
                ui.add_space(8.0);
                ui.allocate_ui_with_layout(
                    vec2(ui.available_width(), 28.0),
                    Layout::right_to_left(Align::Center),
                    |ui| {
                        if primary_button(ui, &c, "Enregistrer").clicked() {
                            save = true;
                        }
                        if ui.button("Annuler").clicked() {
                            cancel = true;
                        }
                    },
                );
            });
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            cancel = true;
        }
        if save {
            match norm_url(&ed.url) {
                None => ed.err = "Adresse invalide : colle une adresse du type https://exemple.fr".to_string(),
                Some(url) => {
                    if let Some(dup) = self.data.favorites.iter().find(|f| f.url == url && Some(f.id) != ed.id) {
                        ed.err = format!("Ce site est déjà enregistré sous « {} ».", dup.name);
                    } else {
                        let name = if ed.name.trim().is_empty() {
                            name_from(&url)
                        } else {
                            ed.name.trim().to_string()
                        };
                        let (cat, desc, color) =
                            (ed.cat.trim().to_string(), ed.desc.trim().to_string(), ed.color.clone());
                        if let Some(id) = ed.id {
                            if let Some(f) = self.data.favorites.iter_mut().find(|f| f.id == id) {
                                *f = Favorite {
                                    id,
                                    url,
                                    name,
                                    cat,
                                    desc,
                                    color,
                                };
                            }
                            self.toast("Favori mis à jour");
                        } else {
                            let id = self.data.new_id();
                            self.data.favorites.push(Favorite {
                                id,
                                url,
                                name,
                                cat,
                                desc,
                                color,
                            });
                            self.toast("Favori ajouté");
                        }
                        self.dirty = true;
                        return;
                    }
                }
            }
        }
        if !cancel {
            self.fav_edit = Some(ed);
        }
    }

    fn export_favorites(&mut self) {
        let Some(path) = rfd::FileDialog::new()
            .set_file_name("favoris-travail.json")
            .add_filter("JSON", &["json"])
            .save_file()
        else {
            return;
        };
        let list: Vec<Exchange> = self
            .data
            .favorites
            .iter()
            .map(|f| Exchange {
                url: f.url.clone(),
                name: f.name.clone(),
                cat: f.cat.clone(),
                desc: f.desc.clone(),
                color: f.color.clone(),
            })
            .collect();
        let result = serde_json::to_string_pretty(&list)
            .map_err(|e| e.to_string())
            .and_then(|s| std::fs::write(&path, s).map_err(|e| e.to_string()));
        match result {
            Ok(()) => self.toast(format!("{} favoris exportés", list.len())),
            Err(e) => self.toast(format!("Export impossible : {e}")),
        }
    }

    fn import_favorites(&mut self) {
        let Some(path) = rfd::FileDialog::new().add_filter("JSON", &["json"]).pick_file() else {
            return;
        };
        let parsed = std::fs::read_to_string(&path)
            .ok()
            .and_then(|s| serde_json::from_str::<Vec<Exchange>>(&s).ok());
        let Some(list) = parsed else {
            self.toast("Fichier non reconnu : choisis un export de favoris (.json)");
            return;
        };
        let mut n = 0;
        for x in list {
            let Some(url) = norm_url(&x.url) else { continue };
            if self.data.favorites.iter().any(|f| f.url == url) {
                continue;
            }
            let id = self.data.new_id();
            let name = if x.name.trim().is_empty() {
                name_from(&url)
            } else {
                x.name
            };
            let color = x.color.filter(|c| parse_hex(c).is_some());
            self.data.favorites.push(Favorite {
                id,
                url,
                name,
                cat: x.cat,
                desc: x.desc,
                color,
            });
            n += 1;
        }
        self.dirty = true;
        self.toast(format!(
            "{n} favori{} importé{}",
            if n > 1 { "s" } else { "" },
            if n > 1 { "s" } else { "" }
        ));
    }
}
