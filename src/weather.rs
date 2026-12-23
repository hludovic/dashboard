// Météo du jour au 7 boulevard du Palais (Paris 4e), via Open-Meteo, rafraîchie toutes les 30 minutes
use crate::app::Dashboard;
use crate::ui_util::eyebrow;
use chrono::{DateTime, Local};
use eframe::egui::{self, Align, Layout, RichText, Ui};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const URL: &str = "https://api.open-meteo.com/v1/forecast?latitude=48.8545&longitude=2.3465\
&current=temperature_2m,apparent_temperature,weather_code,wind_speed_10m,relative_humidity_2m,is_day\
&daily=weather_code,temperature_2m_max,temperature_2m_min,precipitation_probability_max\
&timezone=Europe%2FParis&forecast_days=1";

#[derive(Clone, Debug)]
pub struct Weather {
    pub temp: f64,
    pub feel: f64,
    pub wind: f64,
    pub hum: f64,
    pub code: i64,
    pub is_day: bool,
    pub tmin: f64,
    pub tmax: f64,
    pub rain: Option<f64>,
    pub updated: DateTime<Local>,
}

#[derive(Clone, Debug)]
pub enum WState {
    Loading,
    Ready(Weather),
    /// message court, détail technique
    Failed(String, String),
}

pub struct WeatherService {
    state: Arc<Mutex<WState>>,
    busy: Arc<AtomicBool>,
    last: Option<Instant>,
}

impl Default for WeatherService {
    fn default() -> Self {
        Self {
            state: Arc::new(Mutex::new(WState::Loading)),
            busy: Arc::new(AtomicBool::new(false)),
            last: None,
        }
    }
}

impl WeatherService {
    /// Lance un relevé en arrière-plan au démarrage, puis toutes les 30 minutes
    pub fn tick(&mut self, ctx: &egui::Context, proxy: &str) {
        let due = self.last.map_or(true, |t| t.elapsed() >= Duration::from_secs(30 * 60));
        if !due || self.busy.load(Ordering::SeqCst) {
            return;
        }
        self.last = Some(Instant::now());
        self.busy.store(true, Ordering::SeqCst);
        let state = self.state.clone();
        let busy = self.busy.clone();
        let ctx = ctx.clone();
        let proxy = proxy.to_string();
        std::thread::spawn(move || {
            let (agent, used) = crate::proxy::agent(&proxy);
            let result = fetch(&agent).map_err(|e| {
                let detail = match &used {
                    Some(p) => format!("Proxy : {p}\n{e}"),
                    None => format!("Sans proxy\n{e}"),
                };
                (crate::proxy::explain(&e, &used), detail)
            });
            if let Ok(mut s) = state.lock() {
                match result {
                    Ok(w) => *s = WState::Ready(w),
                    // en cas d'échec, on garde la dernière météo connue
                    Err((short, detail)) => {
                        if !matches!(*s, WState::Ready(_)) {
                            *s = WState::Failed(short, detail)
                        }
                    }
                }
            }
            busy.store(false, Ordering::SeqCst);
            ctx.request_repaint();
        });
    }

    /// Nouvel essai immédiat (bouton Réessayer, proxy modifié)
    pub fn retry(&mut self) {
        self.last = None;
        if let Ok(mut s) = self.state.lock() {
            if matches!(*s, WState::Failed(..)) {
                *s = WState::Loading;
            }
        }
    }

    pub fn snapshot(&self) -> WState {
        self.state.lock().map(|s| s.clone()).unwrap_or(WState::Loading)
    }
}

fn fetch(agent: &ureq::Agent) -> Result<Weather, String> {
    let v: serde_json::Value = agent
        .get(URL)
        .call()
        .map_err(|e| e.to_string())?
        .into_json()
        .map_err(|e| e.to_string())?;
    let num = |x: &serde_json::Value| {
        x.as_f64()
            .ok_or_else(|| "réponse inattendue du service météo".to_string())
    };
    let cur = &v["current"];
    let day = &v["daily"];
    Ok(Weather {
        temp: num(&cur["temperature_2m"])?,
        feel: num(&cur["apparent_temperature"])?,
        wind: num(&cur["wind_speed_10m"])?,
        hum: num(&cur["relative_humidity_2m"])?,
        code: cur["weather_code"].as_i64().unwrap_or(0),
        is_day: cur["is_day"].as_i64() == Some(1),
        tmin: num(&day["temperature_2m_min"][0])?,
        tmax: num(&day["temperature_2m_max"][0])?,
        rain: day["precipitation_probability_max"][0].as_f64(),
        updated: Local::now(),
    })
}

/// Code météo WMO → description et symbole
fn describe(code: i64, day: bool) -> (&'static str, &'static str) {
    match code {
        0 => ("Ciel dégagé", if day { "☀" } else { "☾" }),
        1 | 2 => ("Éclaircies", "⛅"),
        3 => ("Couvert", "☁"),
        4..=48 => ("Brouillard", "🌫"),
        49..=57 => ("Bruine", "🌧"),
        58..=67 => ("Pluie", "🌧"),
        68..=77 => ("Neige", "❄"),
        78..=82 => ("Averses", "🌧"),
        83..=86 => ("Averses de neige", "❄"),
        _ => ("Orage", "⚡"),
    }
}

impl Dashboard {
    pub fn ui_weather(&mut self, ui: &mut Ui) {
        let c = self.colors;
        ui.horizontal(|ui| {
            eyebrow(ui, &c, "Météo");
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.label(RichText::new("7 bd du Palais · Paris 4e").size(12.0).color(c.muted));
            });
        });
        ui.add_space(6.0);
        match self.weather.snapshot() {
            WState::Loading => {
                ui.label(RichText::new("Chargement…").color(c.muted));
            }
            WState::Failed(short, detail) => {
                ui.label(RichText::new("Météo indisponible").color(c.muted));
                ui.label(RichText::new(short).size(12.0).color(c.muted))
                    .on_hover_text(detail);
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    if ui.button("Réessayer").clicked() {
                        self.weather.retry();
                    }
                    if ui.link(RichText::new("Régler le proxy").size(12.0)).clicked() {
                        self.show_settings = true;
                    }
                });
            }
            WState::Ready(w) => {
                let (desc, icon) = describe(w.code, w.is_day);
                ui.horizontal(|ui| {
                    ui.label(RichText::new(icon).size(34.0).color(c.sun));
                    ui.vertical(|ui| {
                        ui.label(RichText::new(format!("{}°", w.temp.round())).size(30.0).strong());
                        ui.label(RichText::new(desc).size(13.0).color(c.muted));
                    });
                    ui.with_layout(Layout::top_down(Align::Max), |ui| {
                        ui.label(
                            RichText::new(format!("{}° / {}°", w.tmin.round(), w.tmax.round()))
                                .monospace()
                                .size(13.0),
                        );
                        if let Some(r) = w.rain {
                            ui.label(
                                RichText::new(format!("{} % de pluie", r.round()))
                                    .size(12.0)
                                    .color(c.rain),
                            );
                        }
                    });
                });
                ui.add_space(6.0);
                ui.columns(3, |cols| {
                    for (i, (k, val)) in [
                        ("Ressenti", format!("{}°", w.feel.round())),
                        ("Vent", format!("{} km/h", w.wind.round())),
                        ("Humidité", format!("{} %", w.hum.round())),
                    ]
                    .into_iter()
                    .enumerate()
                    {
                        cols[i].label(RichText::new(k).size(11.0).color(c.muted));
                        cols[i].label(RichText::new(val).monospace().size(13.0));
                    }
                });
                ui.add_space(4.0);
                ui.label(
                    RichText::new(format!("Mis à jour à {} · Open-Meteo", w.updated.format("%H:%M")))
                        .size(11.0)
                        .color(c.muted),
                );
            }
        }
    }
}
