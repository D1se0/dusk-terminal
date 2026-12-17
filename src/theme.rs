//! Paletas de color: integradas y personalizadas (guardadas como TOML).

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// Color RGB serializado como `#rrggbb`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Hex(pub [u8; 3]);

impl Hex {
    pub fn parse(s: &str) -> Option<Hex> {
        let s = s.trim().trim_start_matches('#');
        let s = if s.len() == 3 {
            s.chars().flat_map(|c| [c, c]).collect::<String>()
        } else {
            s.to_string()
        };
        if s.len() != 6 || !s.is_ascii() {
            return None;
        }
        let v = u32::from_str_radix(&s, 16).ok()?;
        Some(Hex([(v >> 16) as u8, (v >> 8) as u8, v as u8]))
    }
    pub fn color32(self) -> eframe::egui::Color32 {
        eframe::egui::Color32::from_rgb(self.0[0], self.0[1], self.0[2])
    }
    pub fn mix(self, other: Hex, t: f32) -> Hex {
        let m = |a: u8, b: u8| (a as f32 + (b as f32 - a as f32) * t).round() as u8;
        Hex([m(self.0[0], other.0[0]), m(self.0[1], other.0[1]), m(self.0[2], other.0[2])])
    }
    /// Luminancia relativa aproximada (0..1).
    #[cfg(test)]
    pub fn luma(self) -> f32 {
        (0.2126 * self.0[0] as f32 + 0.7152 * self.0[1] as f32 + 0.0722 * self.0[2] as f32) / 255.0
    }
}

impl std::fmt::Display for Hex {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "#{:02x}{:02x}{:02x}", self.0[0], self.0[1], self.0[2])
    }
}

impl Serialize for Hex {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&self.to_string())
    }
}
impl<'de> Deserialize<'de> for Hex {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let s = String::deserialize(d)?;
        Hex::parse(&s).ok_or_else(|| serde::de::Error::custom(format!("color inválido: {s}")))
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Theme {
    pub name: String,
    /// Tema claro (afecta a los widgets de la interfaz).
    #[serde(default)]
    pub light: bool,
    pub background: Hex,
    pub foreground: Hex,
    pub cursor: Hex,
    pub selection: Hex,
    /// Color principal de la interfaz (morado en el tema por defecto).
    pub accent: Hex,
    /// Color secundario (naranja en el tema por defecto).
    pub accent2: Hex,
    /// Superficie de la interfaz (barra de pestañas, estado).
    pub surface: Hex,
    /// ANSI 0..15: negro, rojo, verde, amarillo, azul, magenta, cian, blanco y sus brillantes.
    pub ansi: [Hex; 16],
}

const fn x(v: u32) -> Hex {
    Hex([(v >> 16) as u8, (v >> 8) as u8, v as u8])
}

#[allow(clippy::too_many_arguments)]
fn mk(name: &str, light: bool, bg: u32, surface: u32, fg: u32, cursor: u32, selection: u32, accent: u32, accent2: u32, ansi: [u32; 16]) -> Theme {
    Theme {
        name: name.into(),
        light,
        background: x(bg),
        foreground: x(fg),
        cursor: x(cursor),
        selection: x(selection),
        accent: x(accent),
        accent2: x(accent2),
        surface: x(surface),
        ansi: ansi.map(x),
    }
}

/// Tonos base apagados para fondos oscuros: [rojo, verde, amarillo, azul, magenta, cian] normal y brillante.
const DARK_HUES: [u32; 12] = [
    0xd9716b, 0x8fb573, 0xd4b062, 0x7ba3d4, 0xb48ac7, 0x6bb5b0, //
    0xe88f88, 0xa8cc8c, 0xe3c682, 0x97b9e3, 0xc8a3d8, 0x88cbc6,
];
/// Tonos base para fondos claros (más oscuros para mantener el contraste).
const LIGHT_HUES: [u32; 12] = [
    0xb3433d, 0x4a7d2f, 0x8a6014, 0x2f64a8, 0x8344a0, 0x1d7673, //
    0xc4524b, 0x5a8f3c, 0x9c7020, 0x3f74b8, 0x9455b2, 0x2a8886,
];

fn ansi_from(hues: [u32; 12], black: u32, bright_black: u32, white: u32, bright_white: u32) -> [u32; 16] {
    [
        black, hues[0], hues[1], hues[2], hues[3], hues[4], hues[5], white, //
        bright_black, hues[6], hues[7], hues[8], hues[9], hues[10], hues[11], bright_white,
    ]
}

fn with_hues(mut a: [u32; 16], over: &[(usize, u32)]) -> [u32; 16] {
    for (i, c) in over {
        a[*i] = *c;
    }
    a
}

/// Paletas integradas: sobrias, de contraste medido y sin saturación agresiva (pensadas para horas de uso).
pub fn builtin() -> Vec<Theme> {
    vec![
        mk("Claude Ash", false, 0x252422, 0x2e2c29, 0xe9e5dc, 0xd97757, 0x4a3f38, 0xd97757, 0xa99bd3,
            ansi_from(DARK_HUES, 0x3a3733, 0x7d776c, 0xcfc9bd, 0xf3efe6)),
        mk("Dusk", false, 0x1e1c28, 0x272536, 0xdedbea, 0xe0a066, 0x3f3a63, 0x9684d6, 0xd9965f,
            ansi_from(DARK_HUES, 0x34314a, 0x7a7596, 0xcdc9de, 0xf1effa)),
        mk("Graphite", false, 0x1f2125, 0x282b30, 0xd9dce1, 0x7eb0e0, 0x384454, 0x6ea4d8, 0xd4a05a,
            ansi_from(DARK_HUES, 0x34383f, 0x7b828d, 0xc9cdd4, 0xf2f4f7)),
        mk("Obsidian", false, 0x111214, 0x1a1b1e, 0xd0d3d8, 0xe08a5b, 0x33353c, 0xe08a5b, 0x7f93c9,
            ansi_from(DARK_HUES, 0x2a2c31, 0x73777f, 0xc4c7cd, 0xeef0f3)),
        mk("Arctic", false, 0x242933, 0x2c3240, 0xd6dce8, 0x8fbcd4, 0x3b4659, 0x86b4d0, 0xd49670,
            ansi_from(DARK_HUES, 0x3a4252, 0x7a8499, 0xcdd3df, 0xeff2f7)),
        mk("Operator", false, 0x0f1512, 0x161e1a, 0xc8d6cc, 0x6fc79a, 0x24392f, 0x5fb98a, 0xd2a24c,
            with_hues(ansi_from(DARK_HUES, 0x25322b, 0x6d8074, 0xc0cfc5, 0xeaf3ec), &[(2, 0x7fc28a), (10, 0x9bd6a4), (6, 0x5fb8ac)])),
        mk("Rosewood", false, 0x221d20, 0x2b2428, 0xe6dde0, 0xd4808f, 0x47323a, 0xc9788a, 0xc9a66b,
            ansi_from(DARK_HUES, 0x382f34, 0x82727a, 0xd4c9cd, 0xf6eff1)),
        mk("Parchment", true, 0xf5f1e8, 0xebe6da, 0x34302a, 0xc4592f, 0xdfd3bd, 0xc4592f, 0x6c60b0,
            ansi_from(LIGHT_HUES, 0x34302a, 0x7a7262, 0xb8b0a0, 0xfffdf8)),
        mk("Porcelain", true, 0xf6f7f9, 0xe9ecf1, 0x2a2f38, 0x2f6fb5, 0xcfd9ea, 0x2f6fb5, 0xb8651f,
            ansi_from(LIGHT_HUES, 0x2a2f38, 0x707889, 0xb4bbc7, 0xffffff)),
    ]
}

/// Nombres de paletas antiguas → su sustituta actual (para configuraciones previas).
pub fn legacy_alias(name: &str) -> Option<&'static str> {
    Some(match name {
        "Claude Ember" => "Claude Ash",
        "Synthwave" | "Midnight Orchid" => "Dusk",
        "Aurora" => "Operator",
        "Solar Flare" => "Obsidian",
        "Lavender Paper" => "Parchment",
        _ => return None,
    })
}

/// Busca una paleta por nombre (con alias antiguos); si no existe, la predeterminada.
pub fn find_or_default(themes: &[Theme], name: &str) -> Theme {
    let n = legacy_alias(name).unwrap_or(name);
    themes.iter().find(|t| t.name == n).cloned().unwrap_or_else(default_theme)
}

/// Relación de contraste WCAG entre dos colores.
#[cfg(test)]
pub fn contrast(a: Hex, b: Hex) -> f32 {
    let lin = |c: u8| {
        let v = c as f32 / 255.0;
        if v <= 0.03928 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
    };
    let l = |h: Hex| 0.2126 * lin(h.0[0]) + 0.7152 * lin(h.0[1]) + 0.0722 * lin(h.0[2]);
    let (la, lb) = (l(a), l(b));
    (la.max(lb) + 0.05) / (la.min(lb) + 0.05)
}

pub fn default_theme() -> Theme {
    builtin().remove(0) // Claude Ash
}

pub fn themes_dir() -> Option<PathBuf> {
    crate::config::config_dir().map(|d| d.join("themes"))
}

pub fn file_name_for(name: &str) -> String {
    let s: String = name
        .chars()
        .map(|c| if c.is_alphanumeric() || c == '-' || c == '_' { c } else { '_' })
        .collect();
    format!("{}.toml", if s.is_empty() { "tema".into() } else { s })
}

impl Theme {
    pub fn save_to(&self, dir: &Path) -> anyhow::Result<PathBuf> {
        std::fs::create_dir_all(dir)?;
        let p = dir.join(file_name_for(&self.name));
        std::fs::write(&p, toml::to_string_pretty(self)?)?;
        Ok(p)
    }
    pub fn load_from(path: &Path) -> anyhow::Result<Theme> {
        Ok(toml::from_str(&std::fs::read_to_string(path)?)?)
    }
}

/// Carga todos los temas de usuario de un directorio (los inválidos se ignoran).
pub fn load_user_themes(dir: &Path) -> Vec<Theme> {
    let mut out = vec![];
    if let Ok(rd) = std::fs::read_dir(dir) {
        for e in rd.flatten() {
            let p = e.path();
            if p.extension().is_some_and(|x| x == "toml")
                && let Ok(t) = Theme::load_from(&p) {
                    out.push(t);
                }
        }
    }
    out.sort_by(|a, b| a.name.cmp(&b.name));
    out
}

/// Todos los temas disponibles; los de usuario sobrescriben a los integrados con el mismo nombre.
pub fn all_themes() -> Vec<Theme> {
    let mut v = builtin();
    if let Some(d) = themes_dir() {
        for t in load_user_themes(&d) {
            if let Some(slot) = v.iter_mut().find(|x| x.name == t.name) {
                *slot = t;
            } else {
                v.push(t);
            }
        }
    }
    v
}

pub fn is_builtin(name: &str) -> bool {
    builtin().iter().any(|t| t.name == name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hex_roundtrip() {
        assert_eq!(Hex::parse("#a77bff"), Some(Hex([0xa7, 0x7b, 0xff])));
        assert_eq!(Hex::parse("fff"), Some(Hex([255, 255, 255])));
        assert_eq!(Hex::parse("#12345"), None);
        assert_eq!(Hex::parse("zzzzzz"), None);
        assert_eq!(Hex([1, 2, 3]).to_string(), "#010203");
    }

    #[test]
    fn builtin_unique_and_valid() {
        let b = builtin();
        assert!(b.len() >= 8);
        let mut names: Vec<_> = b.iter().map(|t| t.name.clone()).collect();
        names.sort();
        names.dedup();
        assert_eq!(names.len(), b.len());
        for t in &b {
            assert_eq!(t.light, t.background.luma() > 0.5, "{}", t.name);
        }
    }

    #[test]
    fn builtin_contrast_is_comfortable() {
        for t in builtin() {
            let bg = t.background;
            assert!(contrast(t.foreground, bg) >= 7.0, "{}: texto/fondo {:.2}", t.name, contrast(t.foreground, bg));
            assert!(contrast(t.foreground, t.selection) >= 4.5, "{}: texto/selección", t.name);
            assert!(contrast(t.cursor, bg) >= 3.0, "{}: cursor", t.name);
            assert!(contrast(t.accent, bg) >= 3.0, "{}: acento {:.2}", t.name, contrast(t.accent, bg));
            assert!(contrast(t.accent2, bg) >= 3.0, "{}: acento2", t.name);
            assert!(contrast(t.foreground, t.surface) >= 6.0, "{}: texto/superficie", t.name);
            let min = if t.light { 3.4 } else { 4.5 };
            for i in (1..=6).chain(9..=14) {
                assert!(contrast(t.ansi[i], bg) >= min, "{}: ansi[{i}] {:.2} < {min}", t.name, contrast(t.ansi[i], bg));
            }
            assert!(contrast(t.ansi[8], bg) >= 2.8, "{}: negro brillante {:.2}", t.name, contrast(t.ansi[8], bg));
        }
    }

    #[test]
    fn legacy_names_still_resolve() {
        let all = builtin();
        assert_eq!(find_or_default(&all, "Claude Ember").name, "Claude Ash");
        assert_eq!(find_or_default(&all, "Synthwave").name, "Dusk");
        assert_eq!(find_or_default(&all, "no existe").name, default_theme().name);
        assert_eq!(find_or_default(&all, "Graphite").name, "Graphite");
    }

    #[test]
    fn theme_toml_roundtrip() {
        for t in builtin() {
            let s = toml::to_string_pretty(&t).unwrap();
            let back: Theme = toml::from_str(&s).unwrap();
            assert_eq!(t, back);
        }
    }

    #[test]
    fn save_and_load_user_theme() {
        let dir = std::env::temp_dir().join(format!("dusk-test-themes-{}", std::process::id()));
        let mut t = default_theme();
        t.name = "Mi tema/raro".into();
        let p = t.save_to(&dir).unwrap();
        assert!(p.ends_with("Mi_tema_raro.toml"));
        std::fs::write(dir.join("roto.toml"), "esto no es un tema").unwrap();
        let loaded = load_user_themes(&dir);
        assert_eq!(loaded.len(), 1);
        assert_eq!(loaded[0], t);
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn mix_endpoints() {
        let a = Hex([0, 0, 0]);
        let b = Hex([200, 100, 50]);
        assert_eq!(a.mix(b, 0.0), a);
        assert_eq!(a.mix(b, 1.0), b);
        assert_eq!(a.mix(b, 0.5), Hex([100, 50, 25]));
    }
}
