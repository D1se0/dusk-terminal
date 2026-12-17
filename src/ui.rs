//! Dibujo de la interfaz: barra de pestañas, terminal, estado y superposiciones.

use crate::app::{fuzzy_score, gradient_corners, Action, App};
use crate::input::{self, MouseKind};
use crate::render::{self, PaintOpts};
use alacritty_terminal::grid::{Dimensions, Scroll};
use alacritty_terminal::index::{Column, Line, Side};
use alacritty_terminal::selection::{Selection, SelectionType};
use alacritty_terminal::term::TermMode;
use eframe::egui::{
    self, Align2, Color32, Context, CornerRadius, Event, FontId, Id, Key, Modifiers, PointerButton, Pos2, Rect, Sense,
    Stroke, Vec2,
};
use std::time::Duration;

const TAB_BAR_H: f32 = 38.0;
const STATUS_H: f32 = 24.0;

impl eframe::App for App {
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        if self.cfg.transparent { [0.0, 0.0, 0.0, 0.0] } else { self.theme.background.color32().to_normalized_gamma_f32() }
    }

    fn ui(&mut self, root: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = &root.ctx().clone();
        self.shown_frames += 1;
        self.apply_style(ctx);

        // Eventos de las sesiones.
        let mut closed = vec![];
        let mut copied = None;
        let mut rang = false;
        for (i, t) in self.tabs.iter_mut().enumerate() {
            t.session.pump();
            if t.session.bell {
                t.session.bell = false;
                rang = true;
            }
            if let Some(s) = t.session.clipboard_out.take() {
                copied = Some(s);
            }
            if t.session.exit_code.is_some() {
                closed.push(i);
            }
        }
        if rang {
            self.bell_at_internal();
        }
        if let Some(s) = copied {
            ctx.copy_text(s);
        }
        for i in closed.into_iter().rev() {
            self.close_tab(i, ctx);
        }
        if self.tabs.is_empty() {
            return;
        }

        self.process_key_capture(ctx);
        self.global_shortcuts(ctx);
        if self.tabs.is_empty() {
            return;
        }

        // Título de la ventana.
        let title = {
            let t = &self.tabs[self.active].session.title;
            if t.is_empty() { "Dusk".to_string() } else { format!("{t} — Dusk") }
        };
        if self.last_title != title {
            ctx.send_viewport_cmd(egui::ViewportCommand::Title(title.clone()));
            self.last_title = title;
        }

        let theme = self.theme.clone();
        let screen = ctx.content_rect();
        let alpha = if self.cfg.transparent { self.cfg.opacity } else { 1.0 };
        let bg = theme.background.color32().gamma_multiply(alpha);

        // Fondo + resplandor.
        {
            let p = ctx.layer_painter(egui::LayerId::background());
            p.rect_filled(screen, 0.0, bg);
            if self.cfg.glow && self.cfg.glow_strength > 0.0 {
                // Una sola tonalidad (el acento) muy tenue, arriba-izquierda: da profundidad sin «arcoíris».
                let a = theme.accent.color32();
                let s = self.cfg.glow_strength;
                let g = |al: f32| Color32::from_rgba_unmultiplied(a.r(), a.g(), a.b(), (al * s * 255.0 * alpha) as u8);
                let h = screen.height() * 0.6;
                let top = Rect::from_min_size(screen.min, Vec2::new(screen.width(), h));
                gradient_corners(&p, top, [g(0.10), g(0.03), g(0.0), g(0.0)]);
            }
        }

        self.tab_bar(root);
        self.status_bar(root);
        if self.settings_open {
            self.settings_panel(root);
        }
        self.terminal_area(root);
        self.overlays(ctx);
        self.shortcuts_overlay(ctx);

        // Guardado diferido de la configuración.
        if let Some(t) = self.cfg_dirty_since {
            if t.elapsed() > Duration::from_millis(600) {
                self.cfg_dirty_since = None;
                self.cfg.sanitize();
                if let Err(e) = self.cfg.save() {
                    self.toast(format!("No se pudo guardar: {e}"));
                }
            } else {
                ctx.request_repaint_after(Duration::from_millis(650));
            }
        }
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        if self.cfg_dirty_since.take().is_some() {
            let _ = self.cfg.save();
        }
    }
}

fn icon_plus(p: &egui::Painter, c: Pos2, col: Color32) {
    let s = Stroke::new(1.6, col);
    p.line_segment([c - Vec2::new(5.0, 0.0), c + Vec2::new(5.0, 0.0)], s);
    p.line_segment([c - Vec2::new(0.0, 5.0), c + Vec2::new(0.0, 5.0)], s);
}

fn icon_close(p: &egui::Painter, c: Pos2, col: Color32) {
    let s = Stroke::new(1.5, col);
    p.line_segment([c - Vec2::splat(3.5), c + Vec2::splat(3.5)], s);
    p.line_segment([c + Vec2::new(-3.5, 3.5), c + Vec2::new(3.5, -3.5)], s);
}

fn icon_sliders(p: &egui::Painter, c: Pos2, col: Color32) {
    let s = Stroke::new(1.5, col);
    for (i, kx) in [-3.0f32, 3.0, -1.0].into_iter().enumerate() {
        let y = c.y - 5.0 + i as f32 * 5.0;
        p.line_segment([Pos2::new(c.x - 7.0, y), Pos2::new(c.x + 7.0, y)], s);
        p.circle_filled(Pos2::new(c.x + kx, y), 2.4, col);
    }
}

impl App {
    fn tab_bar(&mut self, root: &mut egui::Ui) {
        let ctx = &root.ctx().clone();
        let theme = self.theme.clone();
        let surface = theme.surface.color32();
        let acc = theme.accent.color32();
        let dim = theme.foreground.mix(theme.surface, 0.45).color32();
        let fg = theme.foreground.color32();
        let alpha = if self.cfg.transparent { self.cfg.opacity.max(0.6) } else { 1.0 };
        egui::Panel::top("tabs")
            .exact_size(TAB_BAR_H)
            .frame(egui::Frame::NONE.fill(surface.gamma_multiply(alpha)))
            .show(root, |ui| {
                let rect = ui.max_rect();
                let p = ui.painter().clone();
                // Filete inferior neutro.
                p.line_segment([Pos2::new(rect.min.x, rect.max.y - 0.5), Pos2::new(rect.max.x, rect.max.y - 0.5)], Stroke::new(1.0, theme.surface.mix(theme.foreground, 0.12).color32()));

                let right_w = 76.0;
                let left_pad = 8.0;
                let new_w = 30.0;
                let n = self.tabs.len();
                let avail = rect.width() - left_pad - right_w - new_w - 8.0;
                let tab_w = (avail / n as f32).clamp(84.0, 210.0);
                let mut x = rect.min.x + left_pad;
                let mut to_close: Option<usize> = None;
                let mut to_select: Option<usize> = None;
                let tab_h = TAB_BAR_H - 8.0;
                for i in 0..n {
                    let r = Rect::from_min_size(Pos2::new(x, rect.min.y + 6.0), Vec2::new(tab_w - 4.0, tab_h));
                    x += tab_w;
                    if r.max.x > rect.max.x - right_w {
                        break;
                    }
                    let id = Id::unique(("tab", self.tabs[i].session.id));
                    let resp = ui.interact(r, id, Sense::click());
                    let active = i == self.active;
                    let hovered = resp.hovered();
                    let fill = if active {
                        theme.background.color32().gamma_multiply(alpha)
                    } else if hovered {
                        theme.surface.mix(theme.foreground, 0.06).color32()
                    } else {
                        Color32::TRANSPARENT
                    };
                    p.rect_filled(r, CornerRadius { nw: 8, ne: 8, sw: 0, se: 0 }, fill);
                    if active {
                        // Línea de acento fina, sólida, en el borde superior.
                        p.rect_filled(Rect::from_min_size(Pos2::new(r.min.x + 1.0, r.min.y), Vec2::new(r.width() - 2.0, 2.0)), CornerRadius { nw: 2, ne: 2, sw: 0, se: 0 }, acc);
                        p.rect_filled(Rect::from_min_max(Pos2::new(r.min.x, r.max.y), Pos2::new(r.max.x, r.max.y + 2.0)), 0.0, theme.background.color32().gamma_multiply(alpha));
                    }
                    // Título recortado.
                    let raw = &self.tabs[i].session.title;
                    let label = if raw.is_empty() { format!("Terminal {}", i + 1) } else { raw.clone() };
                    let max_chars = ((tab_w - 44.0) / 7.2).max(4.0) as usize;
                    let label = if label.chars().count() > max_chars {
                        let s: String = label.chars().take(max_chars.saturating_sub(1)).collect();
                        format!("{s}…")
                    } else {
                        label
                    };
                    p.text(Pos2::new(r.min.x + 14.0, r.center().y + 1.0), Align2::LEFT_CENTER, label, FontId::proportional(13.0), if active { fg } else { dim });
                    // Botón cerrar.
                    if active || hovered {
                        let cr = Rect::from_center_size(Pos2::new(r.max.x - 14.0, r.center().y + 1.0), Vec2::splat(18.0));
                        let cresp = ui.interact(cr, id.with("x"), Sense::click());
                        if cresp.hovered() {
                            p.rect_filled(cr, 5.0, theme.surface.mix(theme.foreground, 0.14).color32());
                        }
                        icon_close(&p, cr.center(), if cresp.hovered() { fg } else { dim });
                        if cresp.clicked() {
                            to_close = Some(i);
                        }
                        cresp.on_hover_text("Cerrar pestaña");
                    }
                    if resp.clicked() {
                        to_select = Some(i);
                    }
                    if resp.middle_clicked() {
                        to_close = Some(i);
                    }
                    if active && self.tab_scroll_to_active {
                        ui.scroll_to_rect(r, None);
                    }
                }
                self.tab_scroll_to_active = false;
                // Botón "+".
                let nr = Rect::from_min_size(Pos2::new((x + 2.0).min(rect.max.x - right_w - new_w), rect.min.y + 6.0), Vec2::new(new_w, tab_h));
                let nresp = ui.interact(nr, Id::unique("newtab"), Sense::click());
                if nresp.hovered() {
                    p.rect_filled(nr.shrink2(Vec2::new(2.0, 3.0)), 7.0, theme.surface.mix(theme.foreground, 0.1).color32());
                }
                icon_plus(&p, nr.center(), if nresp.hovered() { fg } else { dim });
                if nresp.on_hover_text(format!("Nueva pestaña ({})", self.keymap.label("new_tab"))).clicked() {
                    self.perform(ctx, Action::NewTab);
                }
                // Botones derechos: paleta y ajustes.
                let pr = Rect::from_center_size(Pos2::new(rect.max.x - 52.0, rect.center().y), Vec2::new(30.0, 26.0));
                let presp = ui.interact(pr, Id::unique("palbtn"), Sense::click());
                if presp.hovered() {
                    p.rect_filled(pr, 7.0, theme.surface.mix(theme.foreground, 0.1).color32());
                }
                p.text(pr.center(), Align2::CENTER_CENTER, ">_", FontId::monospace(13.0), if presp.hovered() { fg } else { dim });
                if presp.on_hover_text(format!("Paleta de comandos ({})", self.keymap.label("palette"))).clicked() {
                    self.palette.open = true;
                    self.palette.query.clear();
                    self.palette.sel = 0;
                }
                let sr = Rect::from_center_size(Pos2::new(rect.max.x - 20.0, rect.center().y), Vec2::new(30.0, 26.0));
                let sresp = ui.interact(sr, Id::unique("setbtn"), Sense::click());
                if sresp.hovered() || self.settings_open {
                    p.rect_filled(sr, 7.0, if self.settings_open { acc.gamma_multiply(0.35) } else { theme.surface.mix(theme.foreground, 0.1).color32() });
                }
                icon_sliders(&p, sr.center(), if sresp.hovered() || self.settings_open { fg } else { dim });
                if sresp.on_hover_text(format!("Ajustes ({})", self.keymap.label("settings"))).clicked() {
                    self.settings_open = !self.settings_open;
                }
                if let Some(i) = to_select {
                    self.active = i;
                }
                if let Some(i) = to_close {
                    self.close_tab(i, ctx);
                }
            });
    }

    fn status_bar(&mut self, root: &mut egui::Ui) {
        let theme = self.theme.clone();
        let dim = theme.foreground.mix(theme.surface, 0.4).color32();
        let acc = theme.accent.color32();
        let acc2 = theme.accent2.color32();
        let alpha = if self.cfg.transparent { self.cfg.opacity.max(0.6) } else { 1.0 };
        let tab = &self.tabs[self.active];
        let (cols, rows) = (tab.session.size.cols, tab.session.size.rows);
        let (off, hist, mode) = {
            let t = tab.session.term.lock();
            (t.grid().display_offset(), t.grid().history_size(), *t.mode())
        };
        egui::Panel::bottom("status")
            .exact_size(STATUS_H)
            .frame(egui::Frame::NONE.fill(theme.surface.color32().gamma_multiply(alpha)))
            .show(root, |ui| {
                let r = ui.max_rect();
                let p = ui.painter().clone();
                p.line_segment([r.left_top(), r.right_top()], Stroke::new(1.0, theme.surface.mix(theme.foreground, 0.12).color32()));
                let f = FontId::proportional(11.5);
                let cy = r.center().y;
                // Marca con diamante degradado.
                let d = Pos2::new(r.min.x + 14.0, cy);
                p.add(egui::Shape::convex_polygon(
                    vec![d + Vec2::new(0.0, -5.0), d + Vec2::new(5.0, 0.0), d + Vec2::new(0.0, 5.0), d + Vec2::new(-5.0, 0.0)],
                    acc,
                    Stroke::NONE,
                ));
                let mut x = r.min.x + 28.0;
                let put = |text: String, col: Color32, x: &mut f32| {
                    let g = p.layout_no_wrap(text, f.clone(), col);
                    let w = g.size().x;
                    p.galley(Pos2::new(*x, cy - g.size().y / 2.0), g, col);
                    *x += w + 14.0;
                };
                put("Dusk".into(), theme.foreground.color32(), &mut x);
                put(format!("{cols}×{rows}"), dim, &mut x);
                if off > 0 {
                    put(format!("↑ {off}/{hist}"), acc2, &mut x);
                }
                if mode.contains(TermMode::ALT_SCREEN) {
                    put("pantalla alterna".into(), dim, &mut x);
                }
                if mode.intersects(TermMode::MOUSE_MODE) {
                    put("ratón (Shift para seleccionar)".into(), dim, &mut x);
                }
                // Derecha.
                let right = format!("{}  ·  {:.0}pt  ·  {}", self.theme.name, self.cfg.font_size, self.keymap.label("palette"));
                p.text(Pos2::new(r.max.x - 12.0, cy), Align2::RIGHT_CENTER, right, f, dim);
            });
    }

    fn terminal_area(&mut self, root: &mut egui::Ui) {
        let ctx = &root.ctx().clone();
        let theme = self.theme.clone();
        let m = self.metrics(ctx);
        let pad = self.cfg.padding;
        let overlay_text = self.palette.open || self.search.open || self.help_open || self.capturing_keys;
        let search_matches = if self.search.open { self.search.matches.clone() } else { vec![] };
        let current = if self.search.open && !search_matches.is_empty() { Some(self.search.current) } else { None };
        let cell_px = ((m.cw * ctx.pixels_per_point()) as u16, (m.ch * ctx.pixels_per_point()) as u16);
        let focused_win = ctx.input(|i| i.focused);
        let dt = ctx.input(|i| i.stable_dt);
        let cfg = self.cfg.clone();
        let idx = self.active;
        let mut actions: Vec<Action> = vec![];
        let mut scroll_pill_click = false;
        let since_input = self.last_input_elapsed();
        let blink_on = since_input < 0.5 || ((since_input * 1000.0 / 530.0) as u64).is_multiple_of(2);

        egui::CentralPanel::no_frame().show(root, |ui| {
            let rect = ui.max_rect();
            let id = Id::unique("terminal_area");
            let resp = ui.interact(rect, id, Sense::click_and_drag());
            let origin = rect.min + Vec2::splat(pad);
            let (cols, rows) = render::grid_size(rect.size(), &m, pad);

            let tab = &mut self.tabs[idx];
            tab.session.resize(crate::session::Size { cols, rows }, cell_px);

            // Foco del teclado en el terminal salvo que un campo de texto lo necesite.
            if !overlay_text && !ctx.egui_wants_keyboard_input() {
                ctx.memory_mut(|mem| {
                    mem.request_focus(id);
                    mem.set_focus_lock_filter(id, egui::EventFilter { tab: true, horizontal_arrows: true, vertical_arrows: true, escape: true });
                });
            }
            let has_focus = ctx.memory(|mem| mem.has_focus(id)) && focused_win;

            let (mode, offset) = {
                let t = tab.session.term.lock();
                (*t.mode(), t.grid().display_offset())
            };
            let mods = ctx.input(|i| i.modifiers);
            let reporting = mode.intersects(TermMode::MOUSE_MODE) && !mods.shift;
            let hover = resp.hover_pos().or_else(|| ctx.pointer_latest_pos().filter(|p| rect.contains(*p)));

            // ---- Ratón ----
            let events = ctx.input(|i| i.events.clone());
            let mut hover_link = None;
            let mut link_url: Option<String> = None;
            if let Some(hp) = hover {
                let (pt, _) = render::point_at(hp, origin, &m, cols, rows, offset);
                if mods.command && !reporting {
                    let line: Vec<char> = {
                        let t = tab.session.term.lock();
                        let g = t.grid();
                        (0..g.columns()).map(|c| g[pt.line][Column(c)].c).collect()
                    };
                    if let Some((s, e, url)) = render::find_url(&line, pt.column.0) {
                        hover_link = Some((pt.line.0, s, e));
                        link_url = Some(url);
                        ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
                    }
                } else if reporting {
                    ctx.set_cursor_icon(egui::CursorIcon::Default);
                } else {
                    ctx.set_cursor_icon(egui::CursorIcon::Text);
                }
            }
            for ev in &events {
                match ev {
                    Event::PointerButton { pos, button, pressed, modifiers } if rect.contains(*pos) || tab.mouse_down.is_some() || tab.selecting => {
                        let (pt, right_half) = render::point_at(*pos, origin, &m, cols, rows, offset);
                        let b = match button {
                            PointerButton::Primary => 0u8,
                            PointerButton::Middle => 1,
                            PointerButton::Secondary => 2,
                            _ => continue,
                        };
                        if reporting {
                            let row = (pt.line.0 + offset as i32).max(0) as usize;
                            if *pressed {
                                if rect.contains(*pos) {
                                    tab.mouse_down = Some(b);
                                    if let Some(v) = input::encode_mouse(b, MouseKind::Press, pt.column.0, row, *modifiers, mode) {
                                        tab.session.write(v);
                                    }
                                }
                            } else if tab.mouse_down.take().is_some()
                                && let Some(v) = input::encode_mouse(b, MouseKind::Release, pt.column.0, row, *modifiers, mode) {
                                    tab.session.write(v);
                                }
                            continue;
                        }
                        if b == 0 && *pressed {
                            if modifiers.command && link_url.is_some() {
                                if let Some(u) = link_url.take()
                                    && (u.starts_with("http://") || u.starts_with("https://")) {
                                        let _ = webbrowser::open(&u);
                                    }
                                continue;
                            }
                            let clicks = ctx.input(|i| if i.pointer.button_triple_clicked(PointerButton::Primary) { 3 } else if i.pointer.button_double_clicked(PointerButton::Primary) { 2 } else { 1 });
                            let ty = match clicks {
                                3 => SelectionType::Lines,
                                2 => SelectionType::Semantic,
                                _ if modifiers.alt => SelectionType::Block,
                                _ => SelectionType::Simple,
                            };
                            let side = if right_half { Side::Right } else { Side::Left };
                            tab.session.term.lock().selection = Some(Selection::new(ty, pt, side));
                            tab.selecting = true;
                        } else if b == 0 && !*pressed && tab.selecting {
                            tab.selecting = false;
                            let mut t = tab.session.term.lock();
                            if t.selection.as_ref().is_some_and(|s| s.is_empty()) && !matches!(t.selection.as_ref().map(|s| s.ty), Some(SelectionType::Semantic | SelectionType::Lines)) {
                                t.selection = None;
                            }
                            drop(t);
                            if cfg.copy_on_select
                                && let Some(s) = tab.session.selection_text()
                                    && !s.is_empty() {
                                        ctx.copy_text(s);
                                    }
                        } else if b == 1 && *pressed {
                            ctx.send_viewport_cmd(egui::ViewportCommand::RequestPaste);
                        }
                    }
                    Event::PointerMoved(pos) => {
                        if reporting {
                            let (pt, _) = render::point_at(*pos, origin, &m, cols, rows, offset);
                            let row = (pt.line.0 + offset as i32).max(0) as usize;
                            let cell = (pt.column.0, row);
                            if tab.last_mouse_cell != Some(cell) {
                                tab.last_mouse_cell = Some(cell);
                                let (kind, b) = match tab.mouse_down {
                                    Some(b) => (MouseKind::Drag, b),
                                    None => (MouseKind::Move, 0),
                                };
                                if (rect.contains(*pos) || tab.mouse_down.is_some())
                                    && let Some(v) = input::encode_mouse(b, kind, cell.0, cell.1, mods, mode) {
                                        tab.session.write(v);
                                    }
                            }
                        } else if tab.selecting {
                            let (pt, right_half) = render::point_at(*pos, origin, &m, cols, rows, offset);
                            let side = if right_half { Side::Right } else { Side::Left };
                            if let Some(s) = tab.session.term.lock().selection.as_mut() {
                                s.update(pt, side);
                            }
                            // Autodesplazamiento al arrastrar fuera del área.
                            if pos.y < rect.min.y {
                                tab.session.scroll(Scroll::Delta(1));
                            } else if pos.y > rect.max.y {
                                tab.session.scroll(Scroll::Delta(-1));
                            }
                        }
                    }
                    _ => {}
                }
            }
            if tab.selecting {
                ctx.request_repaint();
            }

            // Rueda.
            if resp.hovered() || hover.is_some() {
                let (raw, ctrl) = ctx.input(|i| (i.smooth_scroll_delta.y, i.modifiers.command));
                if raw != 0.0 && !ctrl {
                    tab.scroll_acc += raw / m.ch;
                    let lines = tab.scroll_acc.trunc() as i32;
                    if lines != 0 {
                        tab.scroll_acc -= lines as f32;
                        if reporting {
                            if let Some(hp) = hover {
                                let (pt, _) = render::point_at(hp, origin, &m, cols, rows, offset);
                                let row = (pt.line.0 + offset as i32).max(0) as usize;
                                let b = if lines > 0 { 64 } else { 65 };
                                for _ in 0..lines.abs() {
                                    if let Some(v) = input::encode_mouse(b, MouseKind::Press, pt.column.0, row, mods, mode) {
                                        tab.session.write(v);
                                    }
                                }
                            }
                        } else if mode.contains(TermMode::ALT_SCREEN) && mode.contains(TermMode::ALTERNATE_SCROLL) {
                            let key = if lines > 0 { Key::ArrowUp } else { Key::ArrowDown };
                            for _ in 0..lines.abs() {
                                if let Some(v) = input::encode_key(key, Modifiers::NONE, mode) {
                                    tab.session.write(v);
                                }
                            }
                        } else {
                            tab.session.scroll(Scroll::Delta(lines));
                        }
                    }
                }
            }

            // ---- Teclado ----
            if has_focus && !overlay_text {
                let mut typed = false;
                for ev in &events {
                    match ev {
                        Event::Text(s) => {
                            if !s.is_empty() {
                                tab.session.write(input::encode_text(s, mods));
                                typed = true;
                            }
                        }
                        Event::Key { key, pressed: true, modifiers, .. } => {
                            if let Some(v) = input::encode_key(*key, *modifiers, mode) {
                                tab.session.write(v);
                                typed = true;
                            }
                        }
                        // egui-winit convierte Ctrl+C / Ctrl+X en Copy / Cut (sin evento de tecla).
                        Event::Copy => {
                            if cfg!(target_os = "macos") || (cfg!(windows) && tab.session.selection_text().is_some_and(|s| !s.is_empty())) {
                                actions.push(Action::Copy);
                            } else {
                                tab.session.write(vec![0x03u8]);
                                typed = true;
                            }
                        }
                        Event::Cut => {
                            if !cfg!(target_os = "macos") {
                                tab.session.write(vec![0x18u8]);
                                typed = true;
                            }
                        }
                        Event::Paste(s) => {
                            tab.session.write(input::encode_paste(s, mode));
                            typed = true;
                        }
                        Event::WindowFocused(f) if mode.contains(TermMode::FOCUS_IN_OUT) => {
                            tab.session.write(if *f { b"\x1b[I".to_vec() } else { b"\x1b[O".to_vec() });
                        }
                        _ => {}
                    }
                }
                if typed {
                    {
                        let mut t = tab.session.term.lock();
                        t.selection = None;
                        if t.grid().display_offset() > 0 {
                            t.scroll_display(Scroll::Bottom);
                        }
                    }
                    self.mark_input();
                }
            }

            // ---- Dibujo ----
            let tab = &mut self.tabs[idx];
            let painter = ui.painter_at(rect);
            let opts = PaintOpts {
                theme: &theme,
                cfg: &cfg,
                focused: has_focus,
                blink_on,
                dt,
                matches: &search_matches,
                current_match: current,
                hover_link,
            };
            let res = render::paint_grid(&painter, origin, &m, &tab.session, &opts, &mut tab.anim);
            if res.animating {
                ctx.request_repaint();
            }
            if has_focus && cfg.cursor_blink {
                // Repinta solo cuando el cursor cambia de estado.
                let wait = if since_input < 0.5 { 0.5 - since_input } else { 0.53 - (since_input % 0.53) };
                ctx.request_repaint_after(Duration::from_secs_f32(wait.max(0.02) + 0.01));
            }

            // Barra de desplazamiento y botón "ir al final".
            let (off, hist) = {
                let t = tab.session.term.lock();
                (t.grid().display_offset(), t.grid().history_size())
            };
            if hist > 0 {
                let track = Rect::from_min_max(Pos2::new(rect.max.x - 5.0, rect.min.y + 4.0), Pos2::new(rect.max.x - 2.0, rect.max.y - 4.0));
                let total = (hist + rows) as f32;
                let th = (rows as f32 / total * track.height()).max(18.0);
                let top = track.min.y + (1.0 - (off as f32 / hist as f32)) * (track.height() - th);
                let thumb = Rect::from_min_size(Pos2::new(track.min.x, top), Vec2::new(track.width(), th));
                let a = if off > 0 { 0.8 } else { 0.28 };
                painter.rect_filled(thumb, 2.0, theme.accent.color32().gamma_multiply(a));
            }
            if off > 0 {
                let pill = Rect::from_center_size(Pos2::new(rect.center().x, rect.max.y - 22.0), Vec2::new(110.0, 26.0));
                let pr = ui.interact(pill, Id::unique("pill"), Sense::click());
                let c = if pr.hovered() { theme.accent2.color32() } else { theme.accent.color32() };
                painter.rect_filled(pill, 13.0, c.gamma_multiply(0.92));
                painter.text(pill.center(), Align2::CENTER_CENTER, "↓ al final", FontId::proportional(12.5), theme.background.color32());
                if pr.clicked() {
                    scroll_pill_click = true;
                }
            }

            // Destello de campana.
            if let Some(t) = self.bell_at_get() {
                let k = 1.0 - t.elapsed().as_secs_f32() / 0.35;
                if k > 0.0 {
                    painter.rect_stroke(rect.shrink(1.0), 0.0, Stroke::new(2.0, theme.accent.color32().gamma_multiply(k * 0.7)), egui::StrokeKind::Inside);
                    ctx.request_repaint();
                }
            }

            // Menú contextual (si la aplicación no captura el ratón).
            if !reporting {
                resp.context_menu(|ui| {
                    if ui.button("Copiar").clicked() { actions.push(Action::Copy); ui.close(); }
                    if ui.button("Pegar").clicked() { actions.push(Action::Paste); ui.close(); }
                    ui.separator();
                    if ui.button("Buscar…").clicked() { actions.push(Action::Search); ui.close(); }
                    if ui.button("Nueva pestaña").clicked() { actions.push(Action::NewTab); ui.close(); }
                    if ui.button("Borrar historial").clicked() { actions.push(Action::ClearHistory); ui.close(); }
                    ui.separator();
                    if ui.button("Ajustes").clicked() { actions.push(Action::Settings); ui.close(); }
                });
            }
        });

        if scroll_pill_click {
            self.tabs[idx].session.scroll(Scroll::Bottom);
        }
        // Zoom con Ctrl+rueda.
        let (sy, cmd) = ctx.input(|i| (i.smooth_scroll_delta.y, i.modifiers.command));
        if cmd && sy != 0.0 && ctx.pointer_latest_pos().is_some() {
            actions.push(if sy > 0.0 { Action::ZoomIn } else { Action::ZoomOut });
        }
        for a in actions {
            self.perform(ctx, a);
        }
    }

    fn overlays(&mut self, ctx: &Context) {
        let theme = self.theme.clone();
        // ---- Paleta de comandos ----
        if self.palette.open {
            let mut scored: Vec<(i32, (String, Action))> = self
                .palette_entries()
                .into_iter()
                .filter_map(|e| fuzzy_score(&self.palette.query, &e.0).map(|s| (s, e)))
                .collect();
            scored.sort_by_key(|e| std::cmp::Reverse(e.0)); // estable: conserva el orden original en empates
            let entries: Vec<(String, Action)> = scored.into_iter().map(|(_, e)| e).collect();
            let (up, down, enter, esc) = ctx.input_mut(|i| {
                (
                    i.consume_key(Modifiers::NONE, Key::ArrowUp),
                    i.consume_key(Modifiers::NONE, Key::ArrowDown),
                    i.consume_key(Modifiers::NONE, Key::Enter),
                    i.consume_key(Modifiers::NONE, Key::Escape),
                )
            });
            if up && self.palette.sel > 0 { self.palette.sel -= 1; }
            if down && self.palette.sel + 1 < entries.len() { self.palette.sel += 1; }
            self.palette.sel = self.palette.sel.min(entries.len().saturating_sub(1));
            let mut run: Option<Action> = None;
            let screen = ctx.content_rect();
            egui::Area::new(Id::unique("palette")).order(egui::Order::Foreground).fixed_pos(Pos2::new(screen.center().x - 260.0, screen.min.y + 70.0)).show(ctx, |ui| {
                egui::Frame::popup(ui.style()).fill(theme.surface.color32()).corner_radius(12).stroke(Stroke::new(1.5, theme.accent.color32())).inner_margin(10).show(ui, |ui| {
                    ui.set_width(520.0);
                    let te = egui::TextEdit::singleline(&mut self.palette.query).hint_text("Escribe un comando o un tema…").desired_width(f32::INFINITY).font(FontId::proportional(16.0));
                    let r = ui.add(te);
                    r.request_focus();
                    if r.changed() { self.palette.sel = 0; }
                    ui.add_space(6.0);
                    egui::ScrollArea::vertical().max_height(320.0).show(ui, |ui| {
                        for (i, (name, act)) in entries.iter().enumerate() {
                            let sel = i == self.palette.sel;
                            let (rect, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 26.0), Sense::click());
                            if sel || resp.hovered() {
                                ui.painter().rect_filled(rect, 6.0, theme.accent.color32().gamma_multiply(if sel { 0.45 } else { 0.22 }));
                            }
                            if sel {
                                ui.painter().rect_filled(Rect::from_min_size(rect.min + Vec2::new(0.0, 4.0), Vec2::new(3.0, rect.height() - 8.0)), 1.5, theme.accent2.color32());
                                ui.scroll_to_rect(rect, None);
                            }
                            ui.painter().text(rect.min + Vec2::new(12.0, 13.0), Align2::LEFT_CENTER, name, FontId::proportional(14.0), theme.foreground.color32());
                            let hint = self.hint(act);
                            if !hint.is_empty() {
                                ui.painter().text(rect.max - Vec2::new(12.0, 13.0), Align2::RIGHT_CENTER, hint, FontId::proportional(12.0), theme.foreground.mix(theme.surface, 0.45).color32());
                            }
                            if resp.clicked() { run = Some(act.clone()); }
                        }
                        if entries.is_empty() {
                            ui.label("Sin resultados");
                        }
                    });
                });
            });
            if enter
                && let Some((_, a)) = entries.get(self.palette.sel) { run = Some(a.clone()); }
            if esc { self.palette.open = false; }
            if let Some(a) = run {
                self.palette.open = false;
                self.perform(ctx, a);
            }
        }

        // ---- Búsqueda ----
        if self.search.open {
            let (enter, shift_enter, esc) = ctx.input_mut(|i| {
                (
                    i.consume_key(Modifiers::NONE, Key::Enter),
                    i.consume_key(Modifiers::SHIFT, Key::Enter),
                    i.consume_key(Modifiers::NONE, Key::Escape),
                )
            });
            let screen = ctx.content_rect();
            let mut changed = false;
            egui::Area::new(Id::unique("search")).order(egui::Order::Foreground).fixed_pos(Pos2::new(screen.max.x - 380.0, screen.min.y + TAB_BAR_H + 10.0)).show(ctx, |ui| {
                egui::Frame::popup(ui.style()).fill(theme.surface.color32()).corner_radius(10).stroke(Stroke::new(1.5, theme.accent.color32())).inner_margin(8).show(ui, |ui| {
                    ui.horizontal(|ui| {
                        let te = egui::TextEdit::singleline(&mut self.search.query).hint_text("Buscar…").desired_width(180.0);
                        let r = ui.add(te);
                        r.request_focus();
                        if r.changed() { changed = true; }
                        let n = self.search.matches.len();
                        let label = if self.search.query.is_empty() { String::new() } else if n == 0 { "0/0".into() } else { format!("{}/{}", self.search.current + 1, n) };
                        ui.label(label);
                        if ui.small_button("↑").clicked() { self.search_step(-1); }
                        if ui.small_button("↓").clicked() { self.search_step(1); }
                        if ui.small_button("×").clicked() { self.search.open = false; }
                    });
                });
            });
            if changed { self.search.dirty = true; }
            if enter { self.search_step(1); }
            if shift_enter { self.search_step(-1); }
            if esc { self.search.open = false; }
            if self.search.dirty {
                self.search.dirty = false;
                self.recompute_search();
            }
        }

        // ---- Aviso ----
        if let Some((msg, t)) = &self.toast_ref() {
            let age = t.elapsed().as_secs_f32();
            if age < 2.2 {
                let k = if age > 1.7 { 1.0 - (age - 1.7) / 0.5 } else { 1.0 };
                let screen = ctx.content_rect();
                let p = ctx.layer_painter(egui::LayerId::new(egui::Order::Tooltip, Id::unique("toast")));
                let g = p.layout_no_wrap(msg.clone(), FontId::proportional(13.5), theme.foreground.color32().gamma_multiply(k));
                let r = Rect::from_center_size(Pos2::new(screen.center().x, screen.max.y - STATUS_H - 34.0), g.size() + Vec2::new(28.0, 16.0));
                p.rect_filled(r, 14.0, theme.surface.color32().gamma_multiply(0.97 * k));
                p.rect_stroke(r, 14.0, Stroke::new(1.0, theme.accent.color32().gamma_multiply(k)), egui::StrokeKind::Inside);
                p.galley(r.min + Vec2::new(14.0, 8.0), g, theme.foreground.color32());
                ctx.request_repaint();
            }
        }
    }

    pub fn recompute_search(&mut self) {
        let q = self.search.query.clone();
        let lines: Vec<(i32, Vec<char>)> = {
            let t = self.tabs[self.active].session.term.lock();
            let g = t.grid();
            let top = g.topmost_line().0;
            let bot = g.bottommost_line().0;
            (top..=bot).map(|l| (l, (0..g.columns()).map(|c| g[Line(l)][Column(c)].c).collect())).collect()
        };
        self.search.matches = render::find_matches(&lines, &q, 5000);
        self.search.current = self.search.matches.len().saturating_sub(1);
        self.reveal_match();
    }

    fn search_step(&mut self, d: i32) {
        let n = self.search.matches.len() as i32;
        if n == 0 { return; }
        self.search.current = ((self.search.current as i32 + d).rem_euclid(n)) as usize;
        self.reveal_match();
    }

    fn reveal_match(&mut self) {
        let Some(&(line, _, _)) = self.search.matches.get(self.search.current) else { return };
        let t = &self.tabs[self.active].session;
        let mut term = t.term.lock();
        let rows = term.screen_lines() as i32;
        let off = term.grid().display_offset() as i32;
        let row = line + off;
        if row < 0 || row >= rows {
            let want = (-line + rows / 2).max(0);
            term.scroll_display(Scroll::Delta(want - off));
        }
    }
}
