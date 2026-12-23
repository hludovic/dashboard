// Tableau de bord — version Rust native (egui)
// En mode release, pas de fenêtre de console sous Windows.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod calendar;
mod clocks;
mod data;
mod favorites;
mod proxy;
mod theme;
mod todo;
mod tools;
mod ui_util;
mod weather;
mod workday;

use eframe::egui;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Tableau de bord")
            .with_inner_size([1180.0, 860.0])
            .with_min_inner_size([820.0, 560.0]),
        ..Default::default()
    };
    eframe::run_native(
        "Tableau de bord",
        options,
        Box::new(|cc| Ok(Box::new(app::Dashboard::new(cc)))),
    )
}
