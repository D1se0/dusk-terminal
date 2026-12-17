//! Configuración persistente (TOML) en el directorio de configuración del sistema.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CursorShape {
    Block,
    Beam,
    Underline,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub theme: String,
    pub font_size: f32,
    pub line_height: f32,
    pub padding: f32,
    /// Opacidad del fondo (0.3..=1.0). Requiere compositor para verse translúcido.
    pub opacity: f32,
    /// Crea la ventana translúcida (requiere reiniciar y un compositor).
    pub transparent: bool,
    pub scrollback: usize,
    pub cursor_shape: CursorShape,
    pub cursor_blink: bool,
    pub smooth_cursor: bool,
    /// Tinte ambiental muy suave de un solo tono (el del acento).
    pub glow: bool,
    /// Intensidad del tinte ambiental (0..=1).
    pub glow_strength: f32,
    pub bold_is_bright: bool,
    pub copy_on_select: bool,
    /// Programa de shell; vacío = el predeterminado del sistema.
    pub shell: String,
    pub shell_args: Vec<String>,
    pub working_dir: String,
    pub window_width: f32,
    pub window_height: f32,
    /// Prompt: nombre de un preset/propio, o «Predeterminado» para no tocar el del shell.
    pub prompt: String,
    /// Atajos personalizados: id de acción → combinaciones separadas por coma (vacío = sin atajo).
    pub keys: BTreeMap<String, String>,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            theme: "Claude Ash".into(),
            font_size: 15.0,
            line_height: 1.15,
            padding: 10.0,
            opacity: 1.0,
            transparent: false,
            scrollback: 10_000,
            cursor_shape: CursorShape::Block,
            cursor_blink: true,
            smooth_cursor: true,
            glow: true,
            glow_strength: 0.5,
            bold_is_bright: false,
            copy_on_select: false,
            shell: String::new(),
            shell_args: vec![],
            working_dir: String::new(),
            window_width: 1100.0,
            window_height: 680.0,
            prompt: "Dusk".into(),
            keys: BTreeMap::new(),
        }
    }
}

impl Config {
    /// Limita valores a rangos seguros (un archivo editado a mano no debe romper la app).
    pub fn sanitize(&mut self) {
        self.font_size = self.font_size.clamp(8.0, 40.0);
        self.line_height = self.line_height.clamp(1.0, 2.0);
        self.padding = self.padding.clamp(0.0, 48.0);
        self.glow_strength = self.glow_strength.clamp(0.0, 1.0);
        self.opacity = self.opacity.clamp(0.3, 1.0);
        self.scrollback = self.scrollback.min(200_000);
        self.window_width = self.window_width.clamp(300.0, 8000.0);
        self.window_height = self.window_height.clamp(200.0, 8000.0);
        for v in [&mut self.font_size, &mut self.line_height, &mut self.padding, &mut self.opacity, &mut self.glow_strength] {
            if !v.is_finite() {
                *v = 1.0;
            }
        }
    }

    /// Interpreta el TOML de forma tolerante: las claves inválidas se ignoran una a una
    /// (conservando el resto) en vez de descartar toda la configuración.
    pub fn parse_lenient(text: &str) -> Config {
        if let Ok(c) = toml::from_str::<Config>(text) {
            return c;
        }
        let Ok(user) = text.parse::<toml::Table>() else { return Config::default() };
        let Ok(mut base) = toml::Table::try_from(Config::default()) else { return Config::default() };
        for (k, v) in user {
            let mut trial = base.clone();
            trial.insert(k.clone(), v.clone());
            if trial.try_into::<Config>().is_ok() {
                base.insert(k, v);
            }
        }
        base.try_into().unwrap_or_default()
    }

    pub fn load_from(path: &Path) -> Config {
        let mut c = std::fs::read_to_string(path).map(|s| Config::parse_lenient(&s)).unwrap_or_default();
        c.sanitize();
        c
    }

    pub fn save_to(&self, path: &Path) -> anyhow::Result<()> {
        if let Some(p) = path.parent() {
            std::fs::create_dir_all(p)?;
        }
        std::fs::write(path, toml::to_string_pretty(self)?)?;
        Ok(())
    }

    pub fn load() -> Config {
        config_path().map(|p| Config::load_from(&p)).unwrap_or_default()
    }

    pub fn save(&self) -> anyhow::Result<()> {
        let p = config_path().ok_or_else(|| anyhow::anyhow!("sin directorio de configuración"))?;
        self.save_to(&p)
    }
}

pub fn config_dir() -> Option<PathBuf> {
    if let Ok(d) = std::env::var("DUSK_CONFIG_DIR")
        && !d.is_empty() {
            return Some(PathBuf::from(d));
        }
    dirs::config_dir().map(|d| d.join("dusk"))
}

pub fn config_path() -> Option<PathBuf> {
    config_dir().map(|d| d.join("config.toml"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp(name: &str) -> PathBuf {
        std::env::temp_dir().join(format!("dusk-test-{}-{name}", std::process::id()))
    }

    #[test]
    fn roundtrip() {
        let p = tmp("cfg.toml");
        let c = Config { theme: "Aurora".into(), font_size: 18.0, cursor_shape: CursorShape::Beam, ..Config::default() };
        c.save_to(&p).unwrap();
        assert_eq!(Config::load_from(&p), c);
        std::fs::remove_file(&p).ok();
    }

    #[test]
    fn partial_and_garbage_files() {
        let p = tmp("partial.toml");
        std::fs::write(&p, "font_size = 20.0\n").unwrap();
        let c = Config::load_from(&p);
        assert_eq!(c.font_size, 20.0);
        assert_eq!(c.theme, "Claude Ash");
        std::fs::write(&p, "{{{ basura").unwrap();
        assert_eq!(Config::load_from(&p), Config::default());
        std::fs::remove_file(&p).ok();
        assert_eq!(Config::load_from(&tmp("noexiste")), Config::default());
    }

    #[test]
    fn keys_and_prompt_roundtrip() {
        let p = tmp("keys.toml");
        let mut c = Config { prompt: "Mi prompt".into(), ..Config::default() };
        c.keys.insert("new_tab".into(), "Ctrl+Alt+N".into());
        c.keys.insert("close_tab".into(), String::new());
        c.save_to(&p).unwrap();
        let back = Config::load_from(&p);
        assert_eq!(back, c);
        assert_eq!(back.keys["new_tab"], "Ctrl+Alt+N");
        std::fs::remove_file(&p).ok();
    }

    #[test]
    fn one_bad_key_keeps_the_rest() {
        let c = Config::parse_lenient("theme = \"Aurora\"\nfont_size = 999.0\nopacity = \"mucho\"\ncursor_shape = \"beam\"\nclave_rara = 3\n");
        assert_eq!(c.theme, "Aurora");
        assert_eq!(c.cursor_shape, CursorShape::Beam);
        assert_eq!(c.font_size, 999.0); // se limitará en sanitize()
        assert_eq!(c.opacity, Config::default().opacity);
    }

    #[test]
    fn sanitize_clamps() {
        let mut c = Config { font_size: 500.0, opacity: -3.0, padding: f32::NAN, scrollback: usize::MAX, ..Config::default() };
        c.sanitize();
        assert_eq!(c.font_size, 40.0);
        assert_eq!(c.opacity, 0.3);
        assert!(c.padding.is_finite());
        assert_eq!(c.scrollback, 200_000);
    }
}
