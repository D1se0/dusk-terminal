//! Aplicación principal: pestañas, atajos, paneles y composición de la interfaz.

use crate::config::{Config, CursorShape};
use crate::keys::Keymap;
use crate::prompt;
use crate::render::{self, CursorAnim, Metrics};
use crate::session::{Session, Size};
use crate::theme::{self, Theme};
use eframe::egui::{
    self, Color32, Context, CornerRadius, FontId, Rect, Stroke, Vec2,
};
use std::time::Instant;

pub struct Tab {
    pub session: Session,
    pub anim: CursorAnim,
    pub scroll_acc: f32,
    pub mouse_down: Option<u8>,
    pub last_mouse_cell: Option<(usize, usize)>,
    pub selecting: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Action {
    NewTab,
    CloseTab,
    NextTab,
    PrevTab,
    Settings,
    Search,
    ZoomIn,
    ZoomOut,
    ZoomReset,
    ToggleGlow,
    ToggleSmoothCursor,
    ToggleBlink,
    Fullscreen,
    ClearHistory,
    SetTheme(String),
    SetCursor(CursorShape),
    Copy,
    Paste,
    Quit,
    TogglePalette,
    GotoTab(usize),
    ShowShortcuts,
    NextTheme,
    PrevTheme,
    ScrollPageUp,
    ScrollPageDown,
    ScrollTop,
    ScrollBottom,
}

impl Action {
    /// Id de la acción en la tabla de atajos (`keys::ACTIONS`), si es personalizable.
    pub fn key_id(&self) -> Option<&'static str> {
        Some(match self {
            Action::NewTab => "new_tab",
            Action::CloseTab => "close_tab",
            Action::NextTab => "next_tab",
            Action::PrevTab => "prev_tab",
            Action::Settings => "settings",
            Action::Search => "search",
            Action::ZoomIn => "zoom_in",
            Action::ZoomOut => "zoom_out",
            Action::ZoomReset => "zoom_reset",
            Action::Fullscreen => "fullscreen",
            Action::ClearHistory => "clear_history",
            Action::Copy => "copy",
            Action::Paste => "paste",
            Action::TogglePalette => "palette",
            Action::ShowShortcuts => "shortcuts_help",
            Action::NextTheme => "next_theme",
            Action::PrevTheme => "prev_theme",
            Action::ScrollPageUp => "scroll_page_up",
            Action::ScrollPageDown => "scroll_page_down",
            Action::ScrollTop => "scroll_top",
            Action::ScrollBottom => "scroll_bottom",
            _ => return None,
        })
    }

    /// Acción asociada a un id de atajo.
    pub fn from_key_id(id: &str) -> Option<Action> {
        if let Some(n) = id.strip_prefix("goto_tab_") {
            return n.parse::<usize>().ok().filter(|n| (1..=9).contains(n)).map(|n| Action::GotoTab(n - 1));
        }
        Some(match id {
            "new_tab" => Action::NewTab,
            "close_tab" => Action::CloseTab,
            "next_tab" => Action::NextTab,
            "prev_tab" => Action::PrevTab,
            "settings" => Action::Settings,
            "search" => Action::Search,
            "zoom_in" => Action::ZoomIn,
            "zoom_out" => Action::ZoomOut,
            "zoom_reset" => Action::ZoomReset,
            "fullscreen" => Action::Fullscreen,
            "clear_history" => Action::ClearHistory,
            "copy" => Action::Copy,
            "paste" => Action::Paste,
            "palette" => Action::TogglePalette,
            "shortcuts_help" => Action::ShowShortcuts,
            "next_theme" => Action::NextTheme,
            "prev_theme" => Action::PrevTheme,
            "scroll_page_up" => Action::ScrollPageUp,
            "scroll_page_down" => Action::ScrollPageDown,
            "scroll_top" => Action::ScrollTop,
            "scroll_bottom" => Action::ScrollBottom,
            _ => return None,
        })
    }
}

pub struct Palette {
    pub open: bool,
    pub query: String,
    pub sel: usize,
}

pub struct SearchState {
    pub open: bool,
    pub query: String,
    pub matches: Vec<(i32, usize, usize)>,
    pub current: usize,
    pub dirty: bool,
}

pub struct App {
    pub cfg: Config,
    pub themes: Vec<Theme>,
    pub theme: Theme,
    pub draft: Theme,
    pub tabs: Vec<Tab>,
    pub active: usize,
    next_id: u64,
    metrics: Option<(f32, Metrics)>,
    pub settings_open: bool,
    pub palette: Palette,
    pub search: SearchState,
    pub toast: Option<(String, Instant)>,
    pub cfg_dirty_since: Option<Instant>,
    applied_theme: Option<Theme>,
    last_input: Instant,
    bell_at: Option<Instant>,
    fullscreen: bool,
    pub startup_command: Option<(String, Vec<String>)>,
    pending_quit: bool,
    pub shown_frames: u64,
    pub tab_scroll_to_active: bool,
    pub last_title: String,
    pub keymap: Keymap,
    /// Mientras se captura una combinación nueva, los atajos globales y el terminal no reciben teclas.
    pub capturing_keys: bool,
    pub help_open: bool,
    pub prompts: Vec<prompt::PromptDef>,
    pub st: crate::settings::SettingsState,
}

/// Puntuación de coincidencia (mayor = mejor). `None` si no coincide.
/// Orden: subcadena exacta (mejor al inicio de palabra) > acrónimo de iniciales > subsecuencia compacta.
pub fn fuzzy_score(query: &str, text: &str) -> Option<i32> {
    let q: Vec<char> = query.chars().flat_map(|c| c.to_lowercase()).filter(|c| !c.is_whitespace()).collect();
    if q.is_empty() {
        return Some(0);
    }
    let t: Vec<char> = text.chars().flat_map(|c| c.to_lowercase()).collect();
    let word_start = |i: usize| i == 0 || !t[i - 1].is_alphanumeric();
    // Subcadena exacta (la consulta puede llevar espacios internos: se compara tal cual).
    let q_exact: Vec<char> = query.trim().chars().flat_map(|c| c.to_lowercase()).collect();
    if !q_exact.is_empty() && t.len() >= q_exact.len()
        && let Some(pos) = (0..=t.len() - q_exact.len()).find(|&i| t[i..i + q_exact.len()] == q_exact[..]) {
            return Some(1000 - pos as i32 + if word_start(pos) { 200 } else { 0 });
        }
    // Subsecuencia voraz.
    let mut idx = Vec::with_capacity(q.len());
    let mut from = 0;
    for qc in &q {
        let p = (from..t.len()).find(|&i| t[i] == *qc)?;
        idx.push(p);
        from = p + 1;
    }
    let span = idx[idx.len() - 1] - idx[0] + 1;
    if idx.iter().all(|&i| word_start(i)) {
        return Some(600 - span as i32);
    }
    if span <= q.len() * 2 {
        return Some(400 - span as i32);
    }
    None
}

/// Rectángulo con colores independientes por esquina (TL, TR, BR, BL).
pub fn gradient_corners(p: &egui::Painter, r: Rect, c: [Color32; 4]) {
    let mut m = egui::Mesh::default();
    m.colored_vertex(r.left_top(), c[0]);
    m.colored_vertex(r.right_top(), c[1]);
    m.colored_vertex(r.right_bottom(), c[2]);
    m.colored_vertex(r.left_bottom(), c[3]);
    m.add_triangle(0, 1, 2);
    m.add_triangle(0, 2, 3);
    p.add(egui::Shape::mesh(m));
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>, mut cfg: Config, command: Option<(String, Vec<String>)>) -> App {
        cfg.sanitize();
        let themes = theme::all_themes();
        let theme = theme::find_or_default(&themes, &cfg.theme);
        cfg.theme = theme.name.clone();
        let keymap = Keymap::from_overrides(&cfg.keys, cfg!(target_os = "macos"));
        let mut app = App {
            cfg,
            themes,
            draft: theme.clone(),
            theme,
            tabs: vec![],
            active: 0,
            next_id: 1,
            metrics: None,
            settings_open: false,
            palette: Palette { open: false, query: String::new(), sel: 0 },
            search: SearchState { open: false, query: String::new(), matches: vec![], current: 0, dirty: false },
            toast: None,
            cfg_dirty_since: None,
            applied_theme: None,
            last_input: Instant::now(),
            bell_at: None,
            fullscreen: false,
            startup_command: command,
            pending_quit: false,
            shown_frames: 0,
            tab_scroll_to_active: false,
            last_title: String::new(),
            keymap,
            capturing_keys: false,
            help_open: false,
            prompts: prompt::all_prompts(),
            st: crate::settings::SettingsState::default(),
        };
        crate::fonts::install(&cc.egui_ctx);
        app.apply_style(&cc.egui_ctx);
        app.new_tab(&cc.egui_ctx);
        app
    }

    pub fn metrics(&mut self, ctx: &Context) -> Metrics {
        let key = self.cfg.font_size * 1000.0 + self.cfg.line_height;
        if let Some((k, m)) = &self.metrics
            && (*k - key).abs() < f32::EPSILON {
                return m.clone();
            }
        let m = render::measure(ctx, &self.cfg);
        self.metrics = Some((key, m.clone()));
        m
    }

    fn cell_px(&mut self, ctx: &Context) -> (u16, u16) {
        let m = self.metrics(ctx);
        let ppp = ctx.pixels_per_point();
        ((m.cw * ppp) as u16, (m.ch * ppp) as u16)
    }

    pub fn new_tab(&mut self, ctx: &Context) {
        let cell = self.cell_px(ctx);
        let size = Size { cols: 100, rows: 30 };
        let id = self.next_id;
        self.next_id += 1;
        let cmd = if self.tabs.is_empty() { self.startup_command.clone() } else { None };
        let result = match cmd {
            Some(c) => Session::spawn_cmd(ctx, &self.cfg, size, cell, id, Some(c)),
            None => Session::spawn_launch(ctx, &self.cfg, size, cell, id, self.prompt_launch()),
        };
        match result {
            Ok(session) => {
                self.tabs.push(Tab { session, anim: CursorAnim::default(), scroll_acc: 0.0, mouse_down: None, last_mouse_cell: None, selecting: false });
                self.active = self.tabs.len() - 1;
                self.tab_scroll_to_active = true;
            }
            Err(e) => self.toast(format!("No se pudo abrir el shell: {e}")),
        }
    }

    /// Arranque del shell con el prompt elegido (`None` = shell tal cual, sin tocar su prompt).
    pub fn prompt_launch(&self) -> Option<prompt::Launch> {
        if self.cfg.prompt == prompt::NATIVE {
            return None;
        }
        let def = self.prompts.iter().find(|p| p.name == self.cfg.prompt).or_else(|| self.prompts.first())?;
        let (segs, _) = prompt::parse(&def.template);
        let shell = if self.cfg.shell.trim().is_empty() { prompt::default_shell() } else { self.cfg.shell.clone() };
        let dir = prompt::init_dir()?;
        prompt::build_launch(&shell, &self.cfg.shell_args, &segs, &self.theme, &dir)
    }

    /// Guarda los atajos personalizados en la configuración.
    pub fn save_keymap(&mut self) {
        self.cfg.keys = self.keymap.to_overrides();
        self.mark_cfg_dirty();
    }

    pub fn close_tab(&mut self, idx: usize, ctx: &Context) {
        if idx < self.tabs.len() {
            self.tabs.remove(idx);
        }
        if self.tabs.is_empty() {
            self.pending_quit = true;
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            return;
        }
        if self.active >= self.tabs.len() {
            self.active = self.tabs.len() - 1;
        } else if idx < self.active {
            self.active -= 1;
        }
    }

    pub fn toast(&mut self, msg: impl Into<String>) {
        self.toast = Some((msg.into(), Instant::now()));
    }

    pub fn mark_cfg_dirty(&mut self) {
        self.cfg_dirty_since = Some(Instant::now());
    }

    pub fn set_theme(&mut self, t: Theme) {
        self.cfg.theme = t.name.clone();
        self.draft = t.clone();
        self.theme = t;
        self.mark_cfg_dirty();
    }

    pub fn apply_style(&mut self, ctx: &Context) {
        if self.applied_theme.as_ref() == Some(&self.theme) {
            return;
        }
        let t = &self.theme;
        let mut v = if t.light { egui::Visuals::light() } else { egui::Visuals::dark() };
        let surface = t.surface.color32();
        let acc = t.accent.color32();
        let fg = t.foreground.color32();
        v.panel_fill = surface;
        v.window_fill = surface;
        v.extreme_bg_color = t.background.color32();
        v.faint_bg_color = t.surface.mix(t.foreground, 0.04).color32();
        v.window_stroke = Stroke::new(1.0, acc.gamma_multiply(0.5));
        v.window_corner_radius = CornerRadius::same(10);
        v.menu_corner_radius = CornerRadius::same(8);
        v.override_text_color = Some(fg);
        v.hyperlink_color = t.accent2.color32();
        v.selection.bg_fill = acc.gamma_multiply(0.55);
        v.selection.stroke = Stroke::new(1.0, fg);
        let base = t.surface.mix(t.foreground, 0.07).color32();
        let hov = t.surface.mix(t.accent, 0.28).color32();
        v.widgets.noninteractive.bg_fill = surface;
        v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, t.surface.mix(t.foreground, 0.14).color32());
        v.widgets.noninteractive.fg_stroke = Stroke::new(1.0, fg);
        v.widgets.inactive.bg_fill = base;
        v.widgets.inactive.weak_bg_fill = base;
        v.widgets.inactive.fg_stroke = Stroke::new(1.0, fg);
        v.widgets.hovered.bg_fill = hov;
        v.widgets.hovered.weak_bg_fill = hov;
        v.widgets.hovered.fg_stroke = Stroke::new(1.5, fg);
        v.widgets.hovered.bg_stroke = Stroke::new(1.0, acc);
        v.widgets.active.bg_fill = t.surface.mix(t.accent, 0.5).color32();
        v.widgets.active.weak_bg_fill = v.widgets.active.bg_fill;
        v.widgets.active.bg_stroke = Stroke::new(1.0, t.accent2.color32());
        v.widgets.active.fg_stroke = Stroke::new(1.5, fg);
        v.widgets.open.bg_fill = base;
        for w in [&mut v.widgets.inactive, &mut v.widgets.hovered, &mut v.widgets.active, &mut v.widgets.open] {
            w.corner_radius = CornerRadius::same(6);
        }
        ctx.set_visuals(v);
        ctx.global_style_mut(|s| {
            use egui::TextStyle::*;
            s.text_styles.insert(Body, FontId::proportional(13.5));
            s.text_styles.insert(Button, FontId::proportional(13.5));
            s.text_styles.insert(Small, FontId::proportional(11.5));
            s.text_styles.insert(Heading, FontId::proportional(17.0));
            s.spacing.item_spacing = Vec2::new(8.0, 6.0);
            s.spacing.button_padding = Vec2::new(8.0, 4.0);
            s.interaction.selectable_labels = false;
        });
        self.applied_theme = Some(self.theme.clone());
    }

    // ---------- Acciones ----------
    pub fn perform(&mut self, ctx: &Context, a: Action) {
        match a.clone() {
            Action::NewTab => self.new_tab(ctx),
            Action::CloseTab => {
                let i = self.active;
                self.close_tab(i, ctx)
            }
            Action::NextTab => {
                self.active = (self.active + 1) % self.tabs.len().max(1);
                self.tab_scroll_to_active = true;
            }
            Action::PrevTab => {
                let n = self.tabs.len().max(1);
                self.active = (self.active + n - 1) % n;
                self.tab_scroll_to_active = true;
            }
            Action::Settings => self.settings_open = !self.settings_open,
            Action::Search => {
                self.search.open = true;
                self.search.dirty = true;
            }
            Action::ZoomIn => self.zoom(1.0),
            Action::ZoomOut => self.zoom(-1.0),
            Action::ZoomReset => {
                self.cfg.font_size = Config::default().font_size;
                self.mark_cfg_dirty();
            }
            Action::ToggleGlow => {
                self.cfg.glow = !self.cfg.glow;
                self.mark_cfg_dirty();
            }
            Action::ToggleSmoothCursor => {
                self.cfg.smooth_cursor = !self.cfg.smooth_cursor;
                self.mark_cfg_dirty();
            }
            Action::ToggleBlink => {
                self.cfg.cursor_blink = !self.cfg.cursor_blink;
                self.apply_cfg_to_sessions();
                self.mark_cfg_dirty();
            }
            Action::Fullscreen => {
                self.fullscreen = !self.fullscreen;
                ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(self.fullscreen));
            }
            Action::ClearHistory => {
                if let Some(t) = self.tabs.get(self.active) {
                    t.session.term.lock().grid_mut().clear_history();
                }
            }
            Action::SetTheme(n) => {
                if let Some(t) = self.themes.iter().find(|t| t.name == n).cloned() {
                    self.toast(format!("Tema: {}", t.name));
                    self.set_theme(t);
                }
            }
            Action::SetCursor(s) => {
                self.cfg.cursor_shape = s;
                self.apply_cfg_to_sessions();
                self.mark_cfg_dirty();
            }
            Action::Copy => self.copy_selection(ctx),
            Action::Paste => {
                // El portapapeles llega como Event::Paste; aquí se pide explícitamente.
                ctx.send_viewport_cmd(egui::ViewportCommand::RequestPaste);
            }
            Action::Quit => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
            Action::TogglePalette => {
                self.palette.open = !self.palette.open;
                self.palette.query.clear();
                self.palette.sel = 0;
            }
            Action::GotoTab(n) => {
                if n < self.tabs.len() {
                    self.active = n;
                    self.tab_scroll_to_active = true;
                }
            }
            Action::ShowShortcuts => self.help_open = !self.help_open,
            Action::NextTheme | Action::PrevTheme => {
                let n = self.themes.len();
                if n > 0 {
                    let cur = self.themes.iter().position(|t| t.name == self.theme.name).unwrap_or(0);
                    let next = if a == Action::NextTheme { (cur + 1) % n } else { (cur + n - 1) % n };
                    let name = self.themes[next].name.clone();
                    self.perform(ctx, Action::SetTheme(name));
                }
            }
            Action::ScrollPageUp | Action::ScrollPageDown | Action::ScrollTop | Action::ScrollBottom => {
                use alacritty_terminal::grid::Scroll;
                if let Some(t) = self.tabs.get(self.active) {
                    t.session.scroll(match a {
                        Action::ScrollPageUp => Scroll::PageUp,
                        Action::ScrollPageDown => Scroll::PageDown,
                        Action::ScrollTop => Scroll::Top,
                        _ => Scroll::Bottom,
                    });
                }
            }
        }
    }

    fn zoom(&mut self, d: f32) {
        self.cfg.font_size = (self.cfg.font_size + d).clamp(8.0, 40.0);
        self.mark_cfg_dirty();
    }

    pub fn apply_cfg_to_sessions(&self) {
        for t in &self.tabs {
            t.session.apply_config(&self.cfg);
        }
    }

    fn copy_selection(&mut self, ctx: &Context) {
        if let Some(t) = self.tabs.get(self.active)
            && let Some(s) = t.session.selection_text()
                && !s.is_empty() {
                    ctx.copy_text(s);
                    self.toast("Copiado");
                }
    }

    pub fn palette_entries(&self) -> Vec<(String, Action)> {
        let mut v = vec![
            ("Nueva pestaña".to_string(), Action::NewTab),
            ("Cerrar pestaña".into(), Action::CloseTab),
            ("Pestaña siguiente".into(), Action::NextTab),
            ("Pestaña anterior".into(), Action::PrevTab),
            ("Ajustes".into(), Action::Settings),
            ("Buscar en el historial".into(), Action::Search),
            ("Copiar selección".into(), Action::Copy),
            ("Pegar".into(), Action::Paste),
            ("Aumentar fuente".into(), Action::ZoomIn),
            ("Reducir fuente".into(), Action::ZoomOut),
            ("Restablecer fuente".into(), Action::ZoomReset),
            ("Alternar resplandor de fondo".into(), Action::ToggleGlow),
            ("Alternar cursor suave".into(), Action::ToggleSmoothCursor),
            ("Alternar parpadeo del cursor".into(), Action::ToggleBlink),
            ("Cursor: bloque".into(), Action::SetCursor(CursorShape::Block)),
            ("Cursor: barra".into(), Action::SetCursor(CursorShape::Beam)),
            ("Cursor: subrayado".into(), Action::SetCursor(CursorShape::Underline)),
            ("Pantalla completa".into(), Action::Fullscreen),
            ("Borrar historial".into(), Action::ClearHistory),
        ];
        for t in &self.themes {
            v.push((format!("Tema: {}", t.name), Action::SetTheme(t.name.clone())));
        }
        v.push(("Salir".into(), Action::Quit));
        v
    }

    // ---------- Atajos ----------
    pub fn global_shortcuts(&mut self, ctx: &Context) {
        if self.capturing_keys {
            return;
        }
        let ids = ctx.input_mut(|i| self.keymap.poll(i));
        for id in ids {
            if let Some(a) = Action::from_key_id(id) {
                self.perform(ctx, a);
            }
        }
    }

    /// Texto del atajo asociado a una acción (vacío si no tiene).
    pub fn hint(&self, a: &Action) -> String {
        a.key_id().map(|id| self.keymap.label(id)).unwrap_or_default()
    }
}

impl App {
    pub fn bell_at_internal(&mut self) {
        self.bell_at = Some(Instant::now());
    }
    pub fn bell_at_get(&self) -> Option<Instant> {
        self.bell_at
    }
    pub fn last_input_elapsed(&self) -> f32 {
        self.last_input.elapsed().as_secs_f32()
    }
    pub fn mark_input(&mut self) {
        self.last_input = Instant::now();
    }
    pub fn toast_ref(&self) -> Option<(String, Instant)> {
        self.toast.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fuzzy_matching() {
        let fuzzy = |q: &str, t: &str| fuzzy_score(q, t).is_some();
        assert!(fuzzy("", "lo que sea"));
        assert!(fuzzy("np", "Nueva pestaña")); // iniciales
        assert!(fuzzy("tema aur", "Tema: Aurora"));
        assert!(fuzzy("AURORA", "Tema: Aurora"));
        assert!(!fuzzy("zzz", "Tema: Aurora"));
        assert!(!fuzzy("aa", "ab"));
        // Regresión: «aurora» no debe coincidir con «Alternar cursor suave».
        assert!(!fuzzy("aurora", "Alternar cursor suave"));
        assert!(fuzzy("aurora", "Tema: Aurora"));
    }

    #[test]
    fn fuzzy_ranking() {
        let s = |t: &str| fuzzy_score("tema", t).unwrap();
        assert!(s("Tema: Dusk") > s("Cambiar el sistema"));
        assert!(fuzzy_score("cur", "Cursor: barra").unwrap() > fuzzy_score("cur", "Alternar cursor suave").unwrap());
    }

}
