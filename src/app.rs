// L'application : mise en page, thème, enregistrement
use crate::data::Data;
use crate::favorites::FavEdit;
use crate::theme::{system_is_dark, Colors, Mode, Palette};
use crate::tools::PwOptions;
use crate::ui_util::{card, eyebrow};
use crate::weather::WeatherService;
use crate::{clocks, workday};
use chrono::{Datelike, Local};
use eframe::egui::{self, vec2, Align, Align2, Color32, Layout, Margin, RichText, Ui};
use std::time::{Duration, Instant};

pub struct Dashboard {
    pub data: Data,
    pub dirty: bool,
    pub colors: Colors,
    sys_dark: bool,
    last_sys_check: Instant,
    pub show_settings: bool,
    // outils
    pub show_conv: bool,
    pub show_pw: bool,
    pub conv_ft: String,
    pub conv_in: String,
    pub conv_cm: String,
    pub pw_opts: PwOptions,
    pub pw_current: String,
    pub pw_bits: f64,
    pub pw_show: bool,
    pub pw_confirm_clear: bool,
    // favoris
    pub fav_manage: bool,
    pub fav_edit: Option<FavEdit>,
    pub fav_confirm: Option<u64>,
    pub fav_msg: Option<(String, Instant)>,
    // to-do
    pub todo_input: String,
    // calendrier
    pub cal_year: i32,
    pub cal_month: u32,
    // météo
    pub weather: WeatherService,
}

impl Dashboard {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        install_fallback_fonts(&cc.egui_ctx);
        let data = Data::load();
        let sys_dark = system_is_dark();
        let today = Local::now().date_naive();
        let mut app = Self {
            colors: Colors::new(data.palette, sys_dark),
            data,
            dirty: false,
            sys_dark,
            last_sys_check: Instant::now(),
            show_settings: false,
            show_conv: false,
            show_pw: false,
            conv_ft: "5".to_string(),
            conv_in: "10".to_string(),
            conv_cm: String::new(),
            pw_opts: PwOptions::default(),
            pw_current: String::new(),
            pw_bits: 0.0,
            pw_show: false,
            pw_confirm_clear: false,
            fav_manage: false,
            fav_edit: None,
            fav_confirm: None,
            fav_msg: None,
            todo_input: String::new(),
            cal_year: today.year(),
            cal_month: today.month(),
            weather: WeatherService::default(),
        };
        app.conv_cm = "177,8".to_string();
        app
    }

    fn apply_style(&self, ctx: &egui::Context) {
        let mut style = (*ctx.style()).clone();
        style.visuals = self.colors.visuals();
        style.interaction.selectable_labels = false;
        style.spacing.item_spacing = vec2(8.0, 6.0);
        style.spacing.button_padding = vec2(10.0, 4.0);
        ctx.set_style(style);
    }

    fn ui_settings(&mut self, ctx: &egui::Context) {
        if !self.show_settings {
            return;
        }
        let c = self.colors;
        let mut open = true;
        egui::Window::new("Paramètres")
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .fixed_size(vec2(300.0, 0.0))
            .anchor(Align2::RIGHT_TOP, vec2(-20.0, 64.0))
            .show(ctx, |ui| {
                eyebrow(ui, &c, "Thème");
                let before = (self.data.palette, self.data.mode);
                ui.horizontal(|ui| {
                    for (p, name, swatch) in [
                        (Palette::Normal, "Normal", [0x2450d8, 0xf2c21b, 0x0f7a4a, 0xeef1f4]),
                        (Palette::Dracula, "Dracula", [0xbd93f9, 0xff79c6, 0x50fa7b, 0x282a36]),
                        (Palette::Nord, "Nord", [0x88c0d0, 0xb48ead, 0xa3be8c, 0x2e3440]),
                    ] {
                        ui.vertical(|ui| {
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 2.0;
                                for s in swatch {
                                    let (r, _) = ui.allocate_exact_size(vec2(12.0, 12.0), egui::Sense::hover());
                                    ui.painter().rect_filled(r, 3.0, crate::theme::hex(s));
                                    ui.painter().rect_stroke(
                                        r,
                                        3.0,
                                        egui::Stroke::new(1.0_f32, Color32::from_gray(128).gamma_multiply(0.5)),
                                    );
                                }
                            });
                            ui.selectable_value(&mut self.data.palette, p, name);
                        });
                    }
                });
                ui.add_space(10.0);
                eyebrow(ui, &c, "Apparence");
                let dracula = self.data.palette == Palette::Dracula;
                ui.add_enabled_ui(!dracula, |ui| {
                    ui.horizontal(|ui| {
                        ui.selectable_value(&mut self.data.mode, Mode::Light, "☀ Clair");
                        ui.selectable_value(&mut self.data.mode, Mode::Dark, "🌙 Sombre");
                        ui.selectable_value(&mut self.data.mode, Mode::Auto, "Auto");
                    });
                });
                if dracula {
                    ui.label(
                        RichText::new(
                            "Dracula est un thème sombre : l'apparence ne s'applique qu'aux thèmes Normal et Nord.",
                        )
                        .size(11.5)
                        .color(c.muted),
                    );
                } else {
                    ui.label(
                        RichText::new("Auto suit le thème clair ou sombre de Windows.")
                            .size(11.5)
                            .color(c.muted),
                    );
                }
                if before != (self.data.palette, self.data.mode) {
                    self.dirty = true;
                }
                ui.add_space(10.0);
                eyebrow(ui, &c, "Météo");
                let mut show_weather = !self.data.hide_weather;
                if ui.checkbox(&mut show_weather, "Afficher la case Météo").changed() {
                    self.data.hide_weather = !show_weather;
                    self.dirty = true;
                    if show_weather {
                        self.weather.retry();
                    }
                }
                ui.add_space(10.0);
                ui.add_enabled_ui(!self.data.hide_weather, |ui| {
                eyebrow(ui, &c, "Proxy Internet");
                let r = ui.add(
                    egui::TextEdit::singleline(&mut self.data.proxy)
                        .hint_text("Automatique (réglages de Windows)")
                        .desired_width(f32::INFINITY),
                );
                if r.changed() {
                    self.dirty = true;
                }
                if r.lost_focus() {
                    self.weather.retry();
                }
                ui.label(
                    RichText::new("Laisse vide pour utiliser le proxy de Windows. Sinon : adresse:port, par exemple proxy.exemple.fr:8080.")
                        .size(11.5)
                        .color(c.muted),
                );
                });
            });
        self.show_settings = open;
    }

    fn column_frame(c: &Colors, left: f32, right: f32) -> egui::Frame {
        egui::Frame::none().fill(c.bg).inner_margin(Margin {
            left,
            right,
            top: 4.0,
            bottom: 20.0,
        })
    }

    fn left_column(&mut self, ui: &mut Ui) {
        let c = self.colors;
        card(ui, &c, |ui| workday::show(ui, &c));
        ui.add_space(16.0);
        card(ui, &c, |ui| self.ui_tools(ui));
        ui.add_space(16.0);
        card(ui, &c, |ui| self.ui_favorites(ui));
        ui.add_space(16.0);
        card(ui, &c, |ui| self.ui_todo(ui));
    }

    fn right_column(&mut self, ui: &mut Ui) {
        let c = self.colors;
        card(ui, &c, |ui| clocks::show(ui, &c));
        ui.add_space(16.0);
        card(ui, &c, |ui| self.ui_calendar(ui));
        if !self.data.hide_weather {
            ui.add_space(16.0);
            card(ui, &c, |ui| self.ui_weather(ui));
        }
    }
}

impl eframe::App for Dashboard {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Thème : relu dans Windows toutes les 5 secondes pour le mode Auto
        if self.last_sys_check.elapsed() > Duration::from_secs(5) {
            self.sys_dark = system_is_dark();
            self.last_sys_check = Instant::now();
        }
        let dark = match self.data.mode {
            Mode::Light => false,
            Mode::Dark => true,
            Mode::Auto => self.sys_dark,
        };
        self.colors = Colors::new(self.data.palette, dark);
        self.apply_style(ctx);
        if !self.data.hide_weather {
            self.weather.tick(ctx, &self.data.proxy);
        }
        let c = self.colors;

        egui::TopBottomPanel::top("haut")
            .show_separator_line(false)
            .frame(egui::Frame::none().fill(c.bg).inner_margin(Margin {
                left: 20.0,
                right: 20.0,
                top: 16.0,
                bottom: 10.0,
            }))
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Tableau de bord").size(26.0).strong());
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let gear = ui
                            .add(egui::Button::new(RichText::new("⚙").size(18.0)).min_size(vec2(36.0, 36.0)))
                            .on_hover_text("Paramètres");
                        if gear.clicked() {
                            self.show_settings = !self.show_settings;
                        }
                    });
                });
            });

        egui::SidePanel::right("droite")
            .resizable(false)
            .exact_width(370.0)
            .show_separator_line(false)
            .frame(Self::column_frame(&c, 8.0, 20.0))
            .show(ctx, |ui| {
                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| self.right_column(ui));
            });

        egui::CentralPanel::default()
            .frame(Self::column_frame(&c, 20.0, 8.0))
            .show(ctx, |ui| {
                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| self.left_column(ui));
            });

        self.ui_tool_windows(ctx);
        self.ui_fav_edit(ctx);
        self.ui_settings(ctx);

        if self.dirty {
            self.data.save();
            self.dirty = false;
        }
        // l'horloge avance à la seconde
        ctx.request_repaint_after(Duration::from_secs(1));
    }
}

/// Polices de Windows ajoutées en secours : la police intégrée d'egui n'a pas
/// certains symboles (flèches ← → ↑ ↓, etc.), qui s'affichaient en carrés vides.
fn install_fallback_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    let dir = std::env::var("WINDIR").unwrap_or_else(|_| "C:\\Windows".to_string());
    for (name, file) in [("segoe-ui", "segoeui.ttf"), ("segoe-symbol", "seguisym.ttf")] {
        let path = std::path::Path::new(&dir).join("Fonts").join(file);
        if let Ok(bytes) = std::fs::read(path) {
            fonts
                .font_data
                .insert(name.to_owned(), egui::FontData::from_owned(bytes));
            for family in [egui::FontFamily::Proportional, egui::FontFamily::Monospace] {
                fonts.families.entry(family).or_default().push(name.to_owned());
            }
        }
    }
    ctx.set_fonts(fonts);
}
