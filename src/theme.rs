// Thèmes : Normal, Dracula, Nord — en clair, sombre ou automatique (suit Windows)
use eframe::egui::{Color32, Stroke, Visuals};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default, Debug)]
pub enum Palette {
    #[default]
    Normal,
    Dracula,
    Nord,
}

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default, Debug)]
pub enum Mode {
    Light,
    Dark,
    #[default]
    Auto,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Colors {
    pub dark: bool,
    pub bg: Color32,
    pub surface: Color32,
    pub fg: Color32,
    pub muted: Color32,
    pub line: Color32,
    pub ink: Color32,
    pub ink_soft: Color32,
    pub up: Color32,
    pub down: Color32,
    pub warn: Color32,
    pub icon_conv: Color32,
    pub icon_pw: Color32,
    pub sun: Color32,
    pub rain: Color32,
}

pub fn hex(h: u32) -> Color32 {
    Color32::from_rgb(((h >> 16) & 0xFF) as u8, ((h >> 8) & 0xFF) as u8, (h & 0xFF) as u8)
}

impl Colors {
    pub fn new(p: Palette, dark: bool) -> Self {
        // fond, carte, texte, texte secondaire, bordure, accent, vert, rouge, orange, icône convertisseur, icône mot de passe, soleil, pluie
        let t: [u32; 13] = match (p, dark) {
            (Palette::Dracula, _) => [
                0x282a36, 0x2f3241, 0xf8f8f2, 0x8b93c0, 0x44475a, 0xbd93f9, 0x50fa7b, 0xff5555, 0xffb86c, 0xf1fa8c,
                0xff79c6, 0xf1fa8c, 0x8be9fd,
            ],
            (Palette::Nord, false) => [
                0xe5e9f0, 0xeceff4, 0x2e3440, 0x4c566a, 0xd8dee9, 0x5e81ac, 0x6f8f57, 0xbf616a, 0xb5654a, 0xebcb8b,
                0xb48ead, 0xebcb8b, 0x81a1c1,
            ],
            (Palette::Nord, true) => [
                0x2e3440, 0x3b4252, 0xeceff4, 0xa0aabd, 0x434c5e, 0x88c0d0, 0xa3be8c, 0xbf616a, 0xd08770, 0xebcb8b,
                0xb48ead, 0xebcb8b, 0x81a1c1,
            ],
            (Palette::Normal, false) => [
                0xeef1f4, 0xffffff, 0x141b22, 0x5b6875, 0xd7dde3, 0x2450d8, 0x0f7a4a, 0xc0352b, 0xa86a00, 0xf2c21b,
                0x2450d8, 0xf2b01e, 0x2450d8,
            ],
            (Palette::Normal, true) => [
                0x0f1418, 0x171e25, 0xe6ebf0, 0x8d9aa7, 0x27313b, 0x7ea2ff, 0x3fcf8e, 0xff7a6e, 0xf0b54a, 0xf2c21b,
                0x7ea2ff, 0xf2b01e, 0x7ea2ff,
            ],
        };
        let ink = hex(t[5]);
        Colors {
            dark: dark || p == Palette::Dracula,
            bg: hex(t[0]),
            surface: hex(t[1]),
            fg: hex(t[2]),
            muted: hex(t[3]),
            line: hex(t[4]),
            ink,
            ink_soft: Color32::from_rgba_unmultiplied(ink.r(), ink.g(), ink.b(), 38),
            up: hex(t[6]),
            down: hex(t[7]),
            warn: hex(t[8]),
            icon_conv: hex(t[9]),
            icon_pw: hex(t[10]),
            sun: hex(t[11]),
            rain: hex(t[12]),
        }
    }

    /// Texte lisible posé sur une couleur pleine (icônes des outils, jour courant…)
    pub fn on(&self, fill: Color32) -> Color32 {
        let l = 0.299 * fill.r() as f32 + 0.587 * fill.g() as f32 + 0.114 * fill.b() as f32;
        if l > 150.0 {
            hex(0x1b1a12)
        } else {
            Color32::WHITE
        }
    }

    pub fn visuals(&self) -> Visuals {
        let mut v = if self.dark { Visuals::dark() } else { Visuals::light() };
        v.override_text_color = Some(self.fg);
        v.panel_fill = self.bg;
        v.window_fill = self.surface;
        v.window_stroke = Stroke::new(1.0_f32, self.line);
        v.extreme_bg_color = self.bg;
        v.faint_bg_color = self.bg;
        v.code_bg_color = self.bg;
        v.hyperlink_color = self.ink;
        v.selection.bg_fill = self.ink_soft;
        v.selection.stroke = Stroke::new(1.0_f32, self.ink);
        let line = Stroke::new(1.0_f32, self.line);
        let ink = Stroke::new(1.0_f32, self.ink);
        let w = &mut v.widgets;
        w.noninteractive.bg_fill = self.surface;
        w.noninteractive.weak_bg_fill = self.surface;
        w.noninteractive.bg_stroke = line;
        w.noninteractive.fg_stroke = Stroke::new(1.0_f32, self.fg);
        w.inactive.bg_fill = self.bg;
        w.inactive.weak_bg_fill = self.bg;
        w.inactive.bg_stroke = line;
        w.inactive.fg_stroke = Stroke::new(1.5_f32, self.fg);
        w.hovered.bg_fill = self.ink_soft;
        w.hovered.weak_bg_fill = self.ink_soft;
        w.hovered.bg_stroke = ink;
        w.hovered.fg_stroke = Stroke::new(1.5_f32, self.ink);
        w.active.bg_fill = self.ink_soft;
        w.active.weak_bg_fill = self.ink_soft;
        w.active.bg_stroke = ink;
        // egui prend cette couleur pour le texte en gras : on garde la couleur du texte, pas l'accent
        w.active.fg_stroke = Stroke::new(1.5_f32, self.fg);
        w.open.bg_fill = self.ink_soft;
        w.open.weak_bg_fill = self.ink_soft;
        w.open.bg_stroke = ink;
        w.open.fg_stroke = Stroke::new(1.5_f32, self.ink);
        v
    }
}

/// Le thème de Windows (clair ou sombre), lu dans le registre
#[cfg(windows)]
pub fn system_is_dark() -> bool {
    use winreg::enums::HKEY_CURRENT_USER;
    use winreg::RegKey;
    RegKey::predef(HKEY_CURRENT_USER)
        .open_subkey("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize")
        .and_then(|k| k.get_value::<u32, _>("AppsUseLightTheme"))
        .map(|v| v == 0)
        .unwrap_or(false)
}

#[cfg(not(windows))]
pub fn system_is_dark() -> bool {
    false
}
