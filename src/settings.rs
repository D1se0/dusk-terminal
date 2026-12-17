//! Panel de ajustes (Apariencia, Prompt, Atajos, Terminal), captura de atajos y chuleta F1.

use crate::app::{Action, App};
use crate::config::CursorShape;
use crate::keys::{self, Combo};
use crate::prompt::{self, PromptDef, Sample};
use crate::theme::{self, Hex, Theme};
use eframe::egui::{self, Align2, Color32, Context, Event, FontId, Key, Pos2, Rect, RichText, Sense, Stroke, Vec2};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum SettingsTab {
    #[default]
    Appearance,
    Prompt,
    Keys,
    Terminal,
    About,
}

pub struct SettingsState {
    pub tab: SettingsTab,
    pub prompt_name: String,
    pub prompt_template: String,
    pub prompt_loaded: bool,
    pub sample_status: bool,
    pub sample_git: bool,
    pub sample_vpn: bool,
    pub sample_root: bool,
    pub key_filter: String,
    pub capturing: Option<&'static str>,
    pub key_notice: Option<String>,
}

impl Default for SettingsState {
    fn default() -> Self {
        SettingsState {
            tab: SettingsTab::Appearance,
            prompt_name: String::new(),
            prompt_template: String::new(),
            prompt_loaded: false,
            sample_status: false,
            sample_git: true,
            sample_vpn: true,
            sample_root: false,
            key_filter: String::new(),
            capturing: None,
            key_notice: None,
        }
    }
}

/// Atajos que no se pueden cambiar (acciones del ratón o del propio terminal).
pub const FIXED_SHORTCUTS: &[(&str, &str)] = &[
    ("Ctrl+C", "Interrumpir el programa (^C). En Windows, copia si hay texto seleccionado"),
    ("Ctrl+V", "Pegar (con paste entre corchetes si el programa lo soporta)"),
    ("Ctrl+clic", "Abrir el enlace bajo el cursor"),
    ("Ctrl+rueda", "Aumentar o reducir la fuente"),
    ("Doble clic", "Seleccionar palabra"),
    ("Triple clic", "Seleccionar línea"),
    ("Arrastrar", "Seleccionar texto (copia automática si está activada)"),
    ("Shift+clic", "Seleccionar aunque el programa use el ratón (vim, htop…)"),
    ("Rueda", "Desplazar el historial (o enviar al programa en pantalla alternativa)"),
    ("Ctrl+Tab", "Cambiar de pestaña (si no lo has modificado)"),
];

fn color_row(ui: &mut egui::Ui, label: &str, h: &mut Hex) -> bool {
    let mut rgb = h.0;
    let mut changed = false;
    ui.horizontal(|ui| {
        changed = ui.color_edit_button_srgb(&mut rgb).changed();
        ui.label(label);
    });
    if changed {
        *h = Hex(rgb);
    }
    changed
}

fn dim_color(t: &Theme) -> Color32 {
    t.foreground.mix(t.surface, 0.5).color32()
}

/// Etiqueta de tecla tipo «keycap».
fn keycap(ui: &mut egui::Ui, text: &str, t: &Theme, active: bool) -> egui::Response {
    let font = FontId::monospace(12.0);
    let galley = ui.painter().layout_no_wrap(text.to_string(), font, t.foreground.color32());
    let size = Vec2::new(galley.size().x + 16.0, 22.0);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    let p = ui.painter();
    let fill = if active { t.accent.mix(t.surface, 0.6) } else if resp.hovered() { t.surface.mix(t.foreground, 0.14) } else { t.surface.mix(t.foreground, 0.08) };
    p.rect_filled(rect, 5.0, fill.color32());
    let stroke = if active { t.accent.color32() } else { t.surface.mix(t.foreground, 0.22).color32() };
    p.rect_stroke(rect, 5.0, Stroke::new(1.0, stroke), egui::StrokeKind::Inside);
    p.galley(Pos2::new(rect.min.x + 8.0, rect.center().y - galley.size().y / 2.0), galley, t.foreground.color32());
    resp
}

impl App {
    pub fn settings_panel(&mut self, root: &mut egui::Ui) {
        let t = self.theme.clone();
        egui::Panel::right("settings")
            .default_size(470.0)
            .size_range(380.0..=700.0)
            .resizable(true)
            .frame(egui::Frame::NONE.fill(t.surface.color32()).inner_margin(egui::Margin::same(14)).stroke(Stroke::new(1.0, t.surface.mix(t.foreground, 0.16).color32())))
            .show(root, |ui| {
                ui.horizontal(|ui| {
                    ui.heading("Ajustes");
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button("Cerrar").clicked() {
                            self.settings_open = false;
                        }
                    });
                });
                ui.add_space(6.0);
                self.settings_tabs(ui);
                ui.add_space(8.0);
                egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                    // Deja sitio a la barra de desplazamiento sin que el panel crezca.
                    let w = ui.available_width() - 14.0;
                    ui.set_max_width(w);
                    match self.st.tab {
                    SettingsTab::Appearance => {
                        self.settings_themes(ui);
                        ui.add_space(6.0);
                        self.settings_editor(ui);
                        ui.add_space(6.0);
                        self.settings_appearance(ui);
                    }
                    SettingsTab::Prompt => self.settings_prompt(ui),
                    SettingsTab::Keys => self.settings_keys(ui),
                    SettingsTab::Terminal => self.settings_terminal(ui),
                    SettingsTab::About => self.settings_about(ui),
                    }
                });
            });
    }

    fn settings_tabs(&mut self, ui: &mut egui::Ui) {
        let t = self.theme.clone();
        let tabs = [
            (SettingsTab::Appearance, "Apariencia"),
            (SettingsTab::Prompt, "Prompt"),
            (SettingsTab::Keys, "Atajos"),
            (SettingsTab::Terminal, "Terminal"),
            (SettingsTab::About, "Acerca de"),
        ];
        let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 30.0), Sense::hover());
        let p = ui.painter().clone();
        p.line_segment([rect.left_bottom(), rect.right_bottom()], Stroke::new(1.0, t.surface.mix(t.foreground, 0.14).color32()));
        let mut x = rect.min.x;
        for (tab, name) in tabs {
            let galley = p.layout_no_wrap(name.to_string(), FontId::proportional(13.5), t.foreground.color32());
            let w = galley.size().x + 22.0;
            let r = Rect::from_min_size(Pos2::new(x, rect.min.y), Vec2::new(w, rect.height()));
            let resp = ui.interact(r, egui::Id::unique(format!("stab-{name}")), Sense::click());
            let sel = self.st.tab == tab;
            let col = if sel { t.foreground.color32() } else if resp.hovered() { t.foreground.mix(t.surface, 0.2).color32() } else { dim_color(&t) };
            p.text(r.center() - Vec2::new(0.0, 1.0), Align2::CENTER_CENTER, name, FontId::proportional(13.5), col);
            if sel {
                p.rect_filled(Rect::from_min_size(Pos2::new(r.min.x + 8.0, r.max.y - 2.0), Vec2::new(w - 16.0, 2.0)), 1.0, t.accent.color32());
            }
            if resp.clicked() {
                if self.st.capturing.is_some() {
                    self.st.capturing = None;
                    self.capturing_keys = false;
                }
                self.st.tab = tab;
            }
            x += w;
        }
    }

    fn section(&self, ui: &mut egui::Ui, title: &str) {
        ui.add_space(4.0);
        ui.label(RichText::new(title.to_uppercase()).size(11.0).strong().color(dim_color(&self.theme)));
        ui.add_space(2.0);
    }

    fn settings_themes(&mut self, ui: &mut egui::Ui) {
        self.section(ui, "Paletas");
        let themes = self.themes.clone();
        let mut pick: Option<Theme> = None;
        let cols = 2;
        let w = (ui.available_width() - 8.0 * (cols as f32 - 1.0)) / cols as f32;
        egui::Grid::new("theme_grid").num_columns(cols).spacing([8.0, 8.0]).show(ui, |ui| {
            for (i, th) in themes.iter().enumerate() {
                let (r, resp) = ui.allocate_exact_size(Vec2::new(w, 64.0), Sense::click());
                let sel = th.name == self.theme.name;
                let p = ui.painter();
                p.rect_filled(r, 8.0, th.background.color32());
                let stroke = if sel { Stroke::new(2.0, th.accent.color32()) } else if resp.hovered() { Stroke::new(1.5, th.foreground.mix(th.background, 0.5).color32()) } else { Stroke::new(1.0, th.foreground.mix(th.background, 0.82).color32()) };
                p.rect_stroke(r, 8.0, stroke, egui::StrokeKind::Inside);
                p.text(r.min + Vec2::new(10.0, 15.0), Align2::LEFT_CENTER, &th.name, FontId::proportional(13.0), th.foreground.color32());
                if sel {
                    p.circle_filled(Pos2::new(r.max.x - 14.0, r.min.y + 15.0), 4.0, th.accent.color32());
                }
                let chips = [th.accent, th.accent2, th.ansi[1], th.ansi[2], th.ansi[3], th.ansi[4], th.ansi[5], th.ansi[6]];
                let sw = (r.width() - 20.0) / 8.0;
                for (k, c) in chips.iter().enumerate() {
                    let sr = Rect::from_min_size(r.min + Vec2::new(10.0 + k as f32 * sw, 36.0), Vec2::new(sw - 3.0, 14.0));
                    p.rect_filled(sr, 3.0, c.color32());
                }
                if resp.clicked() {
                    pick = Some(th.clone());
                }
                if i % cols == cols - 1 {
                    ui.end_row();
                }
            }
        });
        if let Some(t) = pick {
            self.perform(ui.ctx(), Action::SetTheme(t.name));
        }
    }

    fn settings_editor(&mut self, ui: &mut egui::Ui) {
        egui::CollapsingHeader::new(RichText::new("Crear / editar paleta").strong()).default_open(false).show(ui, |ui| {
            let mut changed = false;
            ui.horizontal(|ui| {
                ui.label("Nombre");
                ui.text_edit_singleline(&mut self.draft.name);
            });
            ui.checkbox(&mut self.draft.light, "Tema claro (afecta a la interfaz)");
            ui.add_space(2.0);
            let d = &mut self.draft;
            changed |= color_row(ui, "Fondo", &mut d.background);
            changed |= color_row(ui, "Texto", &mut d.foreground);
            changed |= color_row(ui, "Cursor", &mut d.cursor);
            changed |= color_row(ui, "Selección", &mut d.selection);
            changed |= color_row(ui, "Acento (principal)", &mut d.accent);
            changed |= color_row(ui, "Acento 2 (secundario)", &mut d.accent2);
            changed |= color_row(ui, "Superficie (barras)", &mut d.surface);
            ui.add_space(4.0);
            ui.label("ANSI (normal / brillante)");
            let names = ["Negro", "Rojo", "Verde", "Amarillo", "Azul", "Magenta", "Cian", "Blanco"];
            for i in 0..8 {
                ui.horizontal(|ui| {
                    let mut a = d.ansi[i].0;
                    let mut b = d.ansi[i + 8].0;
                    if ui.color_edit_button_srgb(&mut a).changed() { d.ansi[i] = Hex(a); changed = true; }
                    if ui.color_edit_button_srgb(&mut b).changed() { d.ansi[i + 8] = Hex(b); changed = true; }
                    ui.label(names[i]);
                });
            }
            if changed {
                self.theme = self.draft.clone();
                self.cfg.theme = self.draft.name.clone();
            }
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                if ui.button("Guardar paleta").clicked() {
                    self.save_draft(ui.ctx());
                }
                let user = !theme::is_builtin(&self.draft.name) && self.themes.iter().any(|t| t.name == self.draft.name);
                if ui.add_enabled(user, egui::Button::new("Eliminar")).clicked() {
                    self.delete_draft(ui.ctx());
                }
            });
            ui.label(RichText::new("Se guarda como archivo TOML en la carpeta «themes» y se puede compartir.").small().weak());
        });
    }

    pub fn save_draft(&mut self, ctx: &Context) {
        let name = self.draft.name.trim().to_string();
        if name.is_empty() {
            self.toast("Pon un nombre a la paleta");
            return;
        }
        if theme::is_builtin(&name) {
            self.toast("Ese nombre es de una paleta integrada: elige otro");
            return;
        }
        self.draft.name = name;
        let Some(dir) = theme::themes_dir() else {
            self.toast("Sin directorio de configuración");
            return;
        };
        match self.draft.save_to(&dir) {
            Ok(_) => {
                let d = self.draft.clone();
                if let Some(s) = self.themes.iter_mut().find(|t| t.name == d.name) {
                    *s = d.clone();
                } else {
                    self.themes.push(d.clone());
                }
                self.set_theme(d.clone());
                self.toast(format!("Paleta «{}» guardada", d.name));
            }
            Err(e) => self.toast(format!("Error al guardar: {e}")),
        }
        let _ = ctx;
    }

    fn delete_draft(&mut self, _ctx: &Context) {
        let name = self.draft.name.clone();
        if theme::is_builtin(&name) {
            return;
        }
        if let Some(dir) = theme::themes_dir() {
            let _ = std::fs::remove_file(dir.join(theme::file_name_for(&name)));
        }
        self.themes.retain(|t| t.name != name);
        self.set_theme(theme::default_theme());
        self.toast(format!("Paleta «{name}» eliminada"));
    }

    fn settings_appearance(&mut self, ui: &mut egui::Ui) {
        self.section(ui, "Fuente y espaciado");
        let mut ch = false;
        egui::Grid::new("g1").num_columns(2).spacing([10.0, 8.0]).show(ui, |ui| {
            ui.label("Tamaño de fuente");
            ch |= ui.add(egui::Slider::new(&mut self.cfg.font_size, 8.0..=40.0).step_by(0.5)).changed();
            ui.end_row();
            ui.label("Interlineado");
            ch |= ui.add(egui::Slider::new(&mut self.cfg.line_height, 1.0..=1.8)).changed();
            ui.end_row();
            ui.label("Margen interior");
            ch |= ui.add(egui::Slider::new(&mut self.cfg.padding, 0.0..=40.0)).changed();
            ui.end_row();
        });
        self.section(ui, "Ambiente");
        ch |= ui.checkbox(&mut self.cfg.glow, "Luz ambiental sutil en el fondo").changed();
        ui.add_enabled_ui(self.cfg.glow, |ui| {
            ui.horizontal(|ui| {
                ui.label("Intensidad");
                ch |= ui.add(egui::Slider::new(&mut self.cfg.glow_strength, 0.0..=1.0)).changed();
            });
        });
        ch |= ui.checkbox(&mut self.cfg.transparent, "Ventana translúcida (reiniciar)").changed();
        ui.add_enabled_ui(self.cfg.transparent, |ui| {
            ui.horizontal(|ui| {
                ui.label("Opacidad");
                ch |= ui.add(egui::Slider::new(&mut self.cfg.opacity, 0.3..=1.0)).changed();
            });
        });
        ch |= ui.checkbox(&mut self.cfg.bold_is_bright, "Negrita con colores brillantes").changed();
        self.section(ui, "Cursor");
        let mut cursor_ch = false;
        ui.horizontal(|ui| {
            for (s, n) in [(CursorShape::Block, "Bloque"), (CursorShape::Beam, "Barra"), (CursorShape::Underline, "Subrayado")] {
                if ui.selectable_label(self.cfg.cursor_shape == s, n).clicked() {
                    self.cfg.cursor_shape = s;
                    cursor_ch = true;
                }
            }
        });
        cursor_ch |= ui.checkbox(&mut self.cfg.cursor_blink, "Parpadeo").changed();
        cursor_ch |= ui.checkbox(&mut self.cfg.smooth_cursor, "Animación suave").changed();
        if cursor_ch {
            self.apply_cfg_to_sessions();
        }
        if ch || cursor_ch {
            self.mark_cfg_dirty();
        }
    }

    // ---------- Prompt ----------

    fn load_prompt_editor(&mut self) {
        let cur = self.cfg.prompt.clone();
        if let Some(p) = self.prompts.iter().find(|p| p.name == cur) {
            self.st.prompt_name = p.name.clone();
            self.st.prompt_template = p.template.clone();
        } else {
            self.st.prompt_name = String::new();
            self.st.prompt_template = self.prompts.first().map(|p| p.template.clone()).unwrap_or_default();
        }
        self.st.prompt_loaded = true;
    }

    fn settings_prompt(&mut self, ui: &mut egui::Ui) {
        if !self.st.prompt_loaded {
            self.load_prompt_editor();
        }
        let t = self.theme.clone();
        self.section(ui, "Elegir prompt");
        ui.label(RichText::new("El prompt se aplica a las pestañas nuevas. Dusk lo inyecta sin tocar tus archivos de configuración (.bashrc, .zshrc, perfil de PowerShell).").small().weak());
        ui.add_space(4.0);

        let mut choose: Option<String> = None;
        let mut entries: Vec<(String, String, bool)> = vec![(prompt::NATIVE.to_string(), "El prompt original de tu shell, sin cambios".to_string(), true)];
        for p in &self.prompts {
            entries.push((p.name.clone(), String::new(), p.builtin));
        }
        let sample = Sample::default();
        for (name, desc, _) in &entries {
            let sel = self.cfg.prompt == *name;
            let (rect, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 44.0), Sense::click());
            let p = ui.painter();
            let fill = if sel { t.surface.mix(t.accent, 0.16) } else if resp.hovered() { t.surface.mix(t.foreground, 0.07) } else { t.surface.mix(t.foreground, 0.035) };
            p.rect_filled(rect, 7.0, fill.color32());
            if sel {
                p.rect_filled(Rect::from_min_size(rect.min + Vec2::new(0.0, 7.0), Vec2::new(3.0, rect.height() - 14.0)), 1.5, t.accent.color32());
            }
            p.text(rect.min + Vec2::new(14.0, 12.0), Align2::LEFT_CENTER, name, FontId::proportional(13.5), t.foreground.color32());
            if desc.is_empty() {
                if let Some(def) = self.prompts.iter().find(|d| d.name == *name) {
                    let (segs, _) = prompt::parse(&def.template);
                    let lines = prompt::preview(&segs, &t, &sample);
                    let mut x = rect.min.x + 14.0;
                    // Primera línea del prompt (suele ser la más informativa).
                    if let Some(line) = lines.first() {
                        for s in line {
                            let g = p.layout_no_wrap(s.text.clone(), crate::fonts::font_id(12.0, s.bold, s.italic), Color32::from_rgb(s.color[0], s.color[1], s.color[2]));
                            let w = g.size().x;
                            if x + w > rect.max.x - 8.0 {
                                break;
                            }
                            p.galley(Pos2::new(x, rect.min.y + 24.0), g, Color32::WHITE);
                            x += w;
                        }
                    }
                }
            } else {
                p.text(rect.min + Vec2::new(14.0, 30.0), Align2::LEFT_CENTER, desc, FontId::proportional(11.5), dim_color(&t));
            }
            if resp.clicked() {
                choose = Some(name.clone());
            }
            ui.add_space(2.0);
        }
        if let Some(n) = choose {
            self.cfg.prompt = n;
            self.load_prompt_editor();
            self.mark_cfg_dirty();
            self.toast("Prompt elegido: se aplicará a las pestañas nuevas");
        }

        ui.add_space(6.0);
        if ui.button("Abrir pestaña nueva con este prompt").clicked() {
            self.new_tab(ui.ctx());
        }

        // ----- Editor -----
        self.section(ui, "Crear o editar un prompt");
        ui.horizontal(|ui| {
            ui.label("Nombre");
            ui.add(egui::TextEdit::singleline(&mut self.st.prompt_name).desired_width(f32::INFINITY));
        });
        ui.add_space(2.0);
        ui.add(
            egui::TextEdit::multiline(&mut self.st.prompt_template)
                .font(FontId::monospace(12.5))
                .desired_rows(4)
                .desired_width(f32::INFINITY)
                .hint_text("{user}@{host} {cwd}{nl}{symbol} "),
        );
        // Fichas para insertar tokens.
        ui.add_space(4.0);
        ui.label(RichText::new("Insertar:").small().weak());
        let chips: [(&str, &str); 20] = [
            ("usuario", "{user}"), ("equipo", "{host}"), ("carpeta", "{cwd}"), ("carpeta (nombre)", "{cwd_base}"),
            ("git", "{git}"), ("código salida", "{status}"), ("hora", "{time}"), ("fecha", "{date}"),
            ("símbolo", "{symbol}"), ("IP", "{ip}"), ("VPN", "{vpn}"), ("línea nueva", "{nl}"),
            ("acento", "{accent}"), ("acento 2", "{accent2}"), ("verde", "{ok}"), ("rojo", "{err}"),
            ("ámbar", "{warn}"), ("tenue", "{dim}"), ("negrita", "{bold}"), ("reset", "{reset}"),
        ];
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(4.0, 4.0);
            for (label, tok) in chips {
                if ui.small_button(label).on_hover_text(tok).clicked() {
                    self.st.prompt_template.push_str(tok);
                }
            }
            if ui.small_button("{?git}…{/}").on_hover_text("Bloque que solo aparece si hay valor").clicked() {
                self.st.prompt_template.push_str("{?git} ({git}){/}");
            }
        });

        // Avisos y vista previa.
        let (segs, warnings) = prompt::parse(&self.st.prompt_template);
        for w in &warnings {
            ui.label(RichText::new(format!("⚠ {w}")).small().color(t.ansi[3].color32()));
        }
        ui.add_space(6.0);
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new("Vista previa con:").small().weak());
            ui.checkbox(&mut self.st.sample_git, "repo git");
            ui.checkbox(&mut self.st.sample_status, "comando fallido");
            ui.checkbox(&mut self.st.sample_vpn, "VPN");
            ui.checkbox(&mut self.st.sample_root, "root");
        });
        let mut sample = Sample::default();
        if !self.st.sample_git { sample.git = None; }
        if self.st.sample_status { sample.status = Some(127); }
        if !self.st.sample_vpn { sample.vpn = None; }
        sample.root = self.st.sample_root;
        if sample.root { sample.user = "root".into(); }
        let lines = prompt::preview(&segs, &t, &sample);
        let font_size = 13.5;
        let lh = font_size * 1.35;
        let height = (lines.len() as f32 + 1.0) * lh + 18.0;
        let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), height), Sense::hover());
        let p = ui.painter();
        p.rect_filled(rect, 8.0, t.background.color32());
        p.rect_stroke(rect, 8.0, Stroke::new(1.0, t.surface.mix(t.foreground, 0.16).color32()), egui::StrokeKind::Inside);
        let mut y = rect.min.y + 10.0;
        for (li, line) in lines.iter().enumerate() {
            let mut x = rect.min.x + 12.0;
            for s in line {
                let g = p.layout_no_wrap(s.text.clone(), crate::fonts::font_id(font_size, s.bold, s.italic), Color32::from_rgb(s.color[0], s.color[1], s.color[2]));
                let w = g.size().x;
                p.galley(Pos2::new(x, y), g, Color32::WHITE);
                x += w;
            }
            if li + 1 == lines.len() {
                // Cursor de muestra tras el último prompt.
                p.rect_filled(Rect::from_min_size(Pos2::new(x, y), Vec2::new(font_size * 0.6, font_size * 1.2)), 1.0, t.cursor.color32());
            }
            y += lh;
        }

        ui.add_space(6.0);
        ui.horizontal_wrapped(|ui| {
            let name = self.st.prompt_name.trim().to_string();
            let builtin = prompt::is_builtin(&name);
            if ui.add_enabled(!name.is_empty() && !builtin, egui::Button::new("Guardar y usar")).on_hover_text("Guarda el prompt como archivo TOML y lo activa").clicked() {
                let def = PromptDef { name: name.clone(), template: self.st.prompt_template.clone(), builtin: false };
                match prompt::prompts_dir().ok_or_else(|| anyhow::anyhow!("sin directorio de configuración")).and_then(|d| prompt::save_user_prompt(&d, &def)) {
                    Ok(_) => {
                        self.prompts = prompt::all_prompts();
                        self.cfg.prompt = name.clone();
                        self.mark_cfg_dirty();
                        self.toast(format!("Prompt «{name}» guardado"));
                    }
                    Err(e) => self.toast(format!("Error al guardar: {e}")),
                }
            }
            let is_user = self.prompts.iter().any(|p| p.name == name && !p.builtin);
            if ui.add_enabled(is_user, egui::Button::new("Eliminar")).clicked() {
                if let Some(d) = prompt::prompts_dir() {
                    prompt::delete_user_prompt(&d, &name);
                }
                self.prompts = prompt::all_prompts();
                if self.cfg.prompt == name {
                    self.cfg.prompt = "Dusk".into();
                    self.mark_cfg_dirty();
                }
                self.load_prompt_editor();
                self.toast(format!("Prompt «{name}» eliminado"));
            }
            if ui.button("Restaurar").on_hover_text("Descarta los cambios del editor").clicked() {
                self.load_prompt_editor();
            }
        });
        if prompt::is_builtin(self.st.prompt_name.trim()) {
            ui.label(RichText::new("Los prompts integrados no se sobrescriben: cambia el nombre para guardar tu versión.").small().weak());
        }

        egui::CollapsingHeader::new(RichText::new("Referencia de tokens").strong()).default_open(false).show(ui, |ui| {
            egui::Grid::new("tokhelp").num_columns(2).spacing([12.0, 4.0]).show(ui, |ui| {
                for (tok, desc) in prompt::TOKEN_HELP {
                    ui.label(RichText::new(*tok).monospace().color(t.accent.color32()));
                    ui.label(*desc);
                    ui.end_row();
                }
            });
            ui.label(RichText::new("Los colores salen de la paleta activa: al cambiar de paleta, tu prompt se adapta.").small().weak());
        });
    }

    // ---------- Atajos ----------

    /// Captura la siguiente combinación pulsada para la acción en edición. Se llama una vez por fotograma.
    pub fn process_key_capture(&mut self, ctx: &Context) {
        let Some(id) = self.st.capturing else {
            self.capturing_keys = false;
            return;
        };
        if !self.settings_open {
            self.st.capturing = None;
            self.capturing_keys = false;
            return;
        }
        self.capturing_keys = true;
        let mut result: Option<(Key, egui::Modifiers)> = None;
        ctx.input_mut(|i| {
            i.events.retain(|ev| {
                if result.is_none()
                    && let Event::Key { key, pressed: true, modifiers, .. } = ev {
                        if keys::is_modifier_key(*key) {
                            return false; // se espera a la tecla principal
                        }
                        result = Some((*key, *modifiers));
                        return false;
                    }
                true
            });
        });
        let Some((key, mods)) = result else { return };
        if key == Key::Escape && !mods.any() {
            self.st.capturing = None;
            self.capturing_keys = false;
            self.st.key_notice = None;
            return;
        }
        if matches!(key, Key::Delete | Key::Backspace) && !mods.any() {
            self.keymap.clear(id);
            self.st.key_notice = Some(format!("«{}» ya no tiene atajo", keys::info(id).map(|a| a.label).unwrap_or(id)));
        } else {
            let combo = Combo::from_event(key, mods);
            match self.keymap.assign(id, combo) {
                Ok(displaced) => {
                    self.st.key_notice = Some(match displaced {
                        Some(d) => format!("{} ahora es «{}». Se ha quitado de «{}».", combo.display(), keys::info(id).map(|a| a.label).unwrap_or(id), keys::info(d).map(|a| a.label).unwrap_or(d)),
                        None => format!("{} asignado a «{}»", combo.display(), keys::info(id).map(|a| a.label).unwrap_or(id)),
                    });
                }
                Err(e) => {
                    self.st.key_notice = Some(format!("No se puede usar {}: {e}", combo.display()));
                    return; // seguimos esperando otra combinación
                }
            }
        }
        self.st.capturing = None;
        self.capturing_keys = false;
        self.save_keymap();
    }

    fn key_chips(&mut self, ui: &mut egui::Ui, id: &'static str) {
        let t = self.theme.clone();
        let capturing = self.st.capturing == Some(id);
        let combos = self.keymap.combos(id).to_vec();
        if capturing {
            let r = keycap(ui, "pulsa las teclas…", &t, true);
            let _ = r;
        } else if combos.is_empty() {
            if keycap(ui, "sin atajo", &t, false).on_hover_text("Clic para asignar").clicked() {
                self.st.capturing = Some(id);
            }
        } else {
            for c in &combos {
                if keycap(ui, &c.display(), &t, false).on_hover_text("Clic para cambiar").clicked() {
                    self.st.capturing = Some(id);
                }
            }
        }
    }

    fn key_row(&mut self, ui: &mut egui::Ui, id: &'static str, label: &str) {
        let t = self.theme.clone();
        ui.horizontal(|ui| {
            ui.set_min_height(26.0);
            let modified = self.keymap.is_modified(id);
            let text = if modified { RichText::new(format!("{label} •")).color(t.accent.color32()) } else { RichText::new(label) };
            ui.label(text);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if modified && ui.small_button("↺").on_hover_text("Restablecer este atajo").clicked() {
                    self.keymap.reset(id);
                    self.save_keymap();
                }
                ui.spacing_mut().item_spacing.x = 4.0;
                self.key_chips(ui, id);
            });
        });
    }

    fn settings_keys(&mut self, ui: &mut egui::Ui) {
        let t = self.theme.clone();
        ui.horizontal(|ui| {
            ui.add(egui::TextEdit::singleline(&mut self.st.key_filter).hint_text("Buscar acción o atajo…").desired_width(ui.available_width() - 130.0));
            if ui.button("Restablecer todos").clicked() {
                self.keymap.reset_all();
                self.st.capturing = None;
                self.capturing_keys = false;
                self.st.key_notice = Some("Atajos restablecidos a los valores por defecto".into());
                self.save_keymap();
            }
        });
        ui.label(RichText::new("Haz clic en un atajo y pulsa la nueva combinación. Esc cancela · Supr lo quita.").small().weak());
        if let Some(n) = self.st.key_notice.clone() {
            ui.add_space(2.0);
            ui.label(RichText::new(n).small().color(t.accent.color32()));
        }
        let filter = self.st.key_filter.trim().to_lowercase();
        let mut last_group = "";
        for a in keys::ACTIONS {
            let combos_text: String = self.keymap.combos(a.id).iter().map(|c| c.display()).collect::<Vec<_>>().join(" ");
            if !filter.is_empty() && !a.label.to_lowercase().contains(&filter) && !combos_text.to_lowercase().contains(&filter) && !a.group.to_lowercase().contains(&filter) {
                continue;
            }
            if a.group != last_group {
                self.section(ui, a.group);
                last_group = a.group;
            }
            if a.id.starts_with("goto_tab_") {
                if a.id == "goto_tab_1" {
                    egui::CollapsingHeader::new("Ir a la pestaña 1…9").default_open(!filter.is_empty()).show(ui, |ui| {
                        for g in keys::ACTIONS.iter().filter(|g| g.id.starts_with("goto_tab_")) {
                            self.key_row(ui, g.id, g.label);
                        }
                    });
                }
                continue;
            }
            self.key_row(ui, a.id, a.label);
        }
        if filter.is_empty() || "ratón fijos".contains(&filter) {
            self.section(ui, "Fijos (no se pueden cambiar)");
            for (k, d) in FIXED_SHORTCUTS {
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new(*k).monospace().color(t.accent2.color32()));
                    ui.label(RichText::new(*d).small());
                });
            }
        }
        ui.add_space(8.0);
        ui.label(RichText::new("Los cambios se guardan solos en config.toml (sección [keys]) y se reflejan en la paleta de comandos, los tooltips, la barra de estado y la chuleta (F1 por defecto).").small().weak());
    }

    fn settings_terminal(&mut self, ui: &mut egui::Ui) {
        let mut ch = false;
        self.section(ui, "Shell");
        ui.label("Programa (vacío = predeterminado del sistema)");
        ch |= ui.text_edit_singleline(&mut self.cfg.shell).changed();
        ui.label("Directorio inicial (vacío = carpeta personal)");
        ch |= ui.text_edit_singleline(&mut self.cfg.working_dir).changed();
        ui.label(RichText::new("Se aplican a las pestañas nuevas. Si defines argumentos propios del shell, Dusk no inyecta el prompt.").small().weak());
        self.section(ui, "Historial y selección");
        ui.horizontal(|ui| {
            ui.label("Historial (líneas)");
            ch |= ui.add(egui::DragValue::new(&mut self.cfg.scrollback).range(0..=200_000).speed(100.0)).changed();
        });
        ch |= ui.checkbox(&mut self.cfg.copy_on_select, "Copiar al seleccionar").changed();
        if ch {
            self.apply_cfg_to_sessions();
            self.mark_cfg_dirty();
        }
    }

    fn settings_about(&mut self, ui: &mut egui::Ui) {
        let t = self.theme.clone();
        self.section(ui, "Dusk");
        ui.label(format!("Versión {}", env!("CARGO_PKG_VERSION")));
        ui.label(RichText::new("Terminal en Rust · egui + alacritty_terminal").small().weak());
        self.section(ui, "Archivos");
        let rows: [(&str, Option<std::path::PathBuf>); 3] = [
            ("Configuración", crate::config::config_path()),
            ("Paletas", theme::themes_dir()),
            ("Prompts", prompt::prompts_dir()),
        ];
        for (n, p) in rows {
            if let Some(p) = p {
                ui.label(RichText::new(n).small().color(dim_color(&t)));
                ui.label(RichText::new(p.display().to_string()).monospace().size(11.5));
            }
        }
        ui.add_space(8.0);
        if ui.button("Ver chuleta de atajos").clicked() {
            self.help_open = true;
        }
    }

    // ---------- Chuleta de atajos (F1) ----------

    pub fn shortcuts_overlay(&mut self, ctx: &Context) {
        if !self.help_open {
            return;
        }
        let t = self.theme.clone();
        if ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, Key::Escape)) {
            self.help_open = false;
            return;
        }
        let screen = ctx.content_rect();
        // Fondo atenuado.
        ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground, egui::Id::unique("help_dim"))).rect_filled(screen, 0.0, Color32::from_black_alpha(120));
        let mut open_settings = false;
        let mut close = false;
        let width = (screen.width() - 60.0).clamp(420.0, 860.0);
        egui::Area::new(egui::Id::unique("help_area")).order(egui::Order::Tooltip).fixed_pos(Pos2::new(screen.center().x - width / 2.0, screen.min.y + 28.0)).show(ctx, |ui| {
            egui::Frame::popup(ui.style()).fill(t.surface.color32()).corner_radius(12).stroke(Stroke::new(1.0, t.surface.mix(t.foreground, 0.2).color32())).inner_margin(18).show(ui, |ui| {
                ui.set_width(width - 36.0);
                ui.horizontal(|ui| {
                    ui.heading("Atajos de teclado");
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button("Cerrar").clicked() {
                            close = true;
                        }
                        if ui.button("Personalizar…").clicked() {
                            open_settings = true;
                        }
                    });
                });
                ui.label(RichText::new("Reflejan tus cambios al instante. Esc para cerrar.").small().weak());
                ui.add_space(8.0);
                egui::ScrollArea::vertical().max_height((screen.height() - 215.0).max(160.0)).min_scrolled_height((screen.height() - 215.0).max(160.0)).auto_shrink([false, true]).show(ui, |ui| {
                    // Grupos → (etiqueta, atajo), repartidos en dos columnas equilibradas.
                    let mut groups: Vec<(&str, Vec<(String, String)>)> = vec![];
                    for a in keys::ACTIONS {
                        if a.id.starts_with("goto_tab_") && a.id != "goto_tab_1" {
                            continue;
                        }
                        let txt = {
                            let c = self.keymap.combos(a.id);
                            if c.is_empty() { "—".to_string() } else { c.iter().map(|c| c.display()).collect::<Vec<_>>().join("  ") }
                        };
                        let (label, txt) = if a.id == "goto_tab_1" { ("Ir a la pestaña 1…9".to_string(), txt.replace('1', "1…9")) } else { (a.label.to_string(), txt) };
                        match groups.iter_mut().find(|g| g.0 == a.group) {
                            Some(g) => g.1.push((label, txt)),
                            None => groups.push((a.group, vec![(label, txt)])),
                        }
                    }
                    let ncols = if width > 640.0 { 2 } else { 1 };
                    let mut cols: Vec<Vec<usize>> = vec![vec![]; ncols];
                    let mut heights = vec![0usize; ncols];
                    for (i, g) in groups.iter().enumerate() {
                        let c = (0..ncols).min_by_key(|&c| heights[c]).unwrap_or(0);
                        cols[c].push(i);
                        heights[c] += g.1.len() + 2;
                    }
                    ui.columns(ncols, |uis| {
                        for (c, ui) in uis.iter_mut().enumerate() {
                            for &gi in &cols[c] {
                                let (name, items) = &groups[gi];
                                ui.label(RichText::new(name.to_uppercase()).size(11.0).strong().color(dim_color(&t)));
                                egui::Grid::new(("help_grid", gi)).num_columns(2).spacing([16.0, 3.0]).show(ui, |ui| {
                                    for (l, k) in items {
                                        ui.label(l.as_str());
                                        ui.label(RichText::new(k.as_str()).monospace().color(t.accent.color32()));
                                        ui.end_row();
                                    }
                                });
                                ui.add_space(10.0);
                            }
                        }
                    });
                    ui.add_space(10.0);
                    ui.label(RichText::new("FIJOS").size(11.0).strong().color(dim_color(&t)));
                    for (k, d) in FIXED_SHORTCUTS {
                        ui.horizontal_wrapped(|ui| {
                            ui.label(RichText::new(*k).monospace().color(t.accent2.color32()));
                            ui.label(RichText::new(*d).small());
                        });
                    }
                });
            });
        });
        if open_settings {
            self.help_open = false;
            self.settings_open = true;
            self.st.tab = SettingsTab::Keys;
        }
        if close {
            self.help_open = false;
        }
    }
}
