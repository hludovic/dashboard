// Données enregistrées : %APPDATA%\TableauDeBord\donnees.json sous Windows
use crate::theme::{Mode, Palette};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Todo {
    pub id: u64,
    pub text: String,
    pub done: bool,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(default)]
pub struct Favorite {
    pub id: u64,
    pub url: String,
    pub name: String,
    pub cat: String,
    pub desc: String,
    /// "#RRGGBB", ou rien pour la couleur automatique
    pub color: Option<String>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct PwEntry {
    pub pw: String,
    pub at: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(default)]
pub struct Data {
    pub palette: Palette,
    pub mode: Mode,
    pub todos: Vec<Todo>,
    pub favorites: Vec<Favorite>,
    pub cat_order: Vec<String>,
    pub pw_history: Vec<PwEntry>,
    pub next_id: u64,
    /// proxy saisi à la main ("hôte:port"), vide = automatique
    pub proxy: String,
    /// case Météo masquée dans les Paramètres
    pub hide_weather: bool,
}

impl Data {
    pub fn path() -> Option<PathBuf> {
        dirs::data_dir().map(|d| d.join("TableauDeBord").join("donnees.json"))
    }

    pub fn load() -> Self {
        Self::path()
            .and_then(|p| std::fs::read_to_string(p).ok())
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default()
    }

    pub fn save(&self) {
        let Some(path) = Self::path() else { return };
        if let Some(dir) = path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        if let Ok(text) = serde_json::to_string_pretty(self) {
            // écriture dans un fichier temporaire puis remplacement : pas de fichier à moitié écrit
            let tmp = path.with_extension("tmp");
            if std::fs::write(&tmp, text).is_ok() {
                let _ = std::fs::rename(&tmp, &path);
            }
        }
    }

    pub fn new_id(&mut self) -> u64 {
        self.next_id += 1;
        self.next_id
    }
}
