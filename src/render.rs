//! Dibujo de la rejilla del terminal con egui.

use crate::boxdraw;
use crate::config::{Config, CursorShape};
use crate::session::Session;
use crate::theme::{Hex, Theme};
use alacritty_terminal::grid::Dimensions;
use alacritty_terminal::index::{Column, Line, Point};
use alacritty_terminal::term::cell::Flags;
use alacritty_terminal::term::{color::Colors, TermMode};
use alacritty_terminal::vte::ansi::{Color as AColor, NamedColor};
use eframe::egui::{self, text::LayoutJob, Align, Color32, FontId, Painter, Pos2, Rect, Stroke, TextFormat, Vec2};

#[derive(Clone)]
pub struct Metrics {
    pub cw: f32,
    pub ch: f32,
    pub font: FontId,
}

pub fn measure(ctx: &egui::Context, cfg: &Config) -> Metrics {
    let font = crate::fonts::font_id(cfg.font_size, false, false);
    let (w, h) = ctx.fonts_mut(|f| (f.glyph_width(&font, 'M'), f.row_height(&font)));
    Metrics { cw: w.max(1.0), ch: (h * cfg.line_height).round().max(1.0), font }
}

/// Cuadrícula (columnas, filas) que cabe en `avail` puntos.
pub fn grid_size(avail: Vec2, m: &Metrics, pad: f32) -> (usize, usize) {
    let cols = ((avail.x - 2.0 * pad) / m.cw).floor().max(2.0) as usize;
    let rows = ((avail.y - 2.0 * pad) / m.ch).floor().max(1.0) as usize;
    (cols, rows)
}

pub fn indexed_rgb(i: u8) -> [u8; 3] {
    match i {
        16..=231 => {
            let n = i - 16;
            let lv = |v: u8| if v == 0 { 0 } else { 55 + 40 * v };
            [lv(n / 36), lv((n / 6) % 6), lv(n % 6)]
        }
        232..=255 => {
            let v = 8 + 10 * (i - 232);
            [v, v, v]
        }
        _ => [0, 0, 0],
    }
}

pub fn resolve_color(c: AColor, theme: &Theme, colors: &Colors, flags: Flags, bold_bright: bool) -> Color32 {
    let ansi = |i: usize| theme.ansi[i.min(15)];
    let bg = theme.background;
    let hex: Hex = match c {
        AColor::Spec(rgb) => Hex([rgb.r, rgb.g, rgb.b]),
        AColor::Indexed(i) if i == crate::prompt::ACCENT_IDX && colors[i as usize].is_none() => theme.accent,
        AColor::Indexed(i) if i == crate::prompt::ACCENT2_IDX && colors[i as usize].is_none() => theme.accent2,
        AColor::Indexed(i) => {
            if let Some(o) = colors[i as usize] {
                Hex([o.r, o.g, o.b])
            } else if i < 16 {
                let i = if bold_bright && flags.contains(Flags::BOLD) && i < 8 { i + 8 } else { i };
                ansi(i as usize)
            } else {
                Hex(indexed_rgb(i))
            }
        }
        AColor::Named(n) => {
            if let Some(o) = colors[n as usize] {
                Hex([o.r, o.g, o.b])
            } else {
                match n {
                    NamedColor::Foreground => theme.foreground,
                    NamedColor::Background => theme.background,
                    NamedColor::Cursor => theme.cursor,
                    NamedColor::BrightForeground => theme.foreground.mix(Hex([255, 255, 255]), 0.25),
                    NamedColor::DimForeground => theme.foreground.mix(bg, 0.4),
                    NamedColor::DimBlack | NamedColor::DimRed | NamedColor::DimGreen | NamedColor::DimYellow
                    | NamedColor::DimBlue | NamedColor::DimMagenta | NamedColor::DimCyan | NamedColor::DimWhite => {
                        ansi(n as usize - NamedColor::DimBlack as usize).mix(bg, 0.4)
                    }
                    other => {
                        let i = other as usize;
                        let i = if bold_bright && flags.contains(Flags::BOLD) && i < 8 { i + 8 } else { i };
                        ansi(i)
                    }
                }
            }
        }
    };
    hex.color32()
}

#[derive(Default)]
pub struct CursorAnim {
    pub pos: Option<Pos2>,
}

pub struct PaintOpts<'a> {
    pub theme: &'a Theme,
    pub cfg: &'a Config,
    pub focused: bool,
    pub blink_on: bool,
    pub dt: f32,
    /// (línea de la rejilla, columna, longitud)
    pub matches: &'a [(i32, usize, usize)],
    pub current_match: Option<usize>,
    pub hover_link: Option<(i32, usize, usize)>,
}

pub struct PaintResult {
    pub animating: bool,
}

fn mk_rect(origin: Pos2, m: &Metrics, col: usize, row: usize, ncols: usize) -> Rect {
    Rect::from_min_size(
        Pos2::new(origin.x + col as f32 * m.cw, origin.y + row as f32 * m.ch),
        Vec2::new(ncols as f32 * m.cw, m.ch),
    )
}

#[derive(PartialEq, Clone, Copy)]
struct RunStyle {
    fg: Color32,
    bold: bool,
    italic: bool,
    underline: bool,
    strike: bool,
}

struct Run {
    style: RunStyle,
    start: usize,
    text: String,
}

fn flush_run(p: &Painter, origin: Pos2, m: &Metrics, row: usize, run: &mut Option<Run>) {
    let Some(r) = run.take() else { return };
    let text = r.text.trim_end_matches(' ');
    if text.trim().is_empty() && !r.style.underline && !r.style.strike {
        return;
    }
    let s = r.style;
    let mut job = LayoutJob::default();
    job.wrap.max_width = f32::INFINITY;
    job.append(
        text,
        0.0,
        TextFormat {
            font_id: crate::fonts::font_id(m.font.size, s.bold, s.italic),
            color: s.fg,
            underline: if s.underline { Stroke::new(1.0, s.fg) } else { Stroke::NONE },
            strikethrough: if s.strike { Stroke::new(1.0, s.fg) } else { Stroke::NONE },
            valign: Align::Center,
            ..Default::default()
        },
    );
    let galley = p.layout_job(job);
    let rect = mk_rect(origin, m, r.start, row, 1);
    let pos = Pos2::new(rect.min.x, rect.min.y + (m.ch - galley.size().y) / 2.0);
    p.galley(pos, galley, s.fg);
}

/// Dibuja la rejilla completa. `origin` es la esquina superior izquierda del área de celdas.
pub fn paint_grid(
    p: &Painter,
    origin: Pos2,
    m: &Metrics,
    session: &Session,
    o: &PaintOpts,
    anim: &mut CursorAnim,
) -> PaintResult {
    let theme = o.theme;
    let term = session.term.lock();
    let content = term.renderable_content();
    let offset = content.display_offset as i32;
    let colors = content.colors;
    let mode = content.mode;
    let cursor = content.cursor;
    let sel = content.selection;
    let cols = term.columns();
    let rows = term.screen_lines();
    let default_bg = theme.background.color32();
    let sel_bg = theme.selection.color32();
    let cursor_col = theme.cursor.color32();

    // Pasada de fondos: se fusionan tramos contiguos por fila.
    let mut bg_runs: Vec<(usize, usize, usize, Color32)> = Vec::new();
    let mut cells: Vec<(usize, usize, char, Flags, Color32)> = Vec::with_capacity(cols * rows / 2);
    let mut cursor_cell_char: Option<(char, Flags)> = None;

    for ic in content.display_iter {
        let row = (ic.point.line.0 + offset) as usize;
        let col = ic.point.column.0;
        if row >= rows || col >= cols {
            continue;
        }
        let cell = &ic.cell;
        let flags = cell.flags;
        let mut fg = resolve_color(cell.fg, theme, colors, flags, o.cfg.bold_is_bright);
        let mut bg = resolve_color(cell.bg, theme, colors, flags, false);
        if flags.contains(Flags::INVERSE) {
            std::mem::swap(&mut fg, &mut bg);
        }
        if flags.contains(Flags::DIM) && !flags.contains(Flags::BOLD) {
            fg = Hex([fg.r(), fg.g(), fg.b()]).mix(theme.background, 0.45).color32();
        }
        let selected = sel.is_some_and(|s| s.contains(ic.point));
        if selected {
            bg = sel_bg;
        }
        if bg != default_bg {
            let width = if flags.contains(Flags::WIDE_CHAR) { 2 } else { 1 };
            match bg_runs.last_mut() {
                Some(last) if last.0 == row && last.1 + last.2 == col && last.3 == bg => last.2 += width,
                _ => bg_runs.push((row, col, width, bg)),
            }
        }
        if ic.point == cursor.point {
            cursor_cell_char = Some((cell.c, flags));
        }
        if flags.contains(Flags::WIDE_CHAR_SPACER) || flags.contains(Flags::LEADING_WIDE_CHAR_SPACER) {
            continue;
        }
        if cell.c != ' ' && cell.c != '\0' && !flags.contains(Flags::HIDDEN) {
            cells.push((row, col, cell.c, flags, fg));
        } else if flags.intersects(Flags::ALL_UNDERLINES | Flags::STRIKEOUT) && !flags.contains(Flags::HIDDEN) {
            cells.push((row, col, ' ', flags, fg));
        }
    }

    for (row, col, n, c) in &bg_runs {
        p.rect_filled(mk_rect(origin, m, *col, *row, *n).expand2(Vec2::new(0.0, 0.5)), 0.0, *c);
    }

    // Resultados de búsqueda.
    for (i, (line, col, len)) in o.matches.iter().enumerate() {
        let row = *line + offset;
        if row < 0 || row >= rows as i32 {
            continue;
        }
        let cur = o.current_match == Some(i);
        let c = if cur { theme.accent2.color32() } else { theme.accent.color32().gamma_multiply(0.45) };
        p.rect_filled(mk_rect(origin, m, *col, row as usize, *len), 3.0, c);
    }
    if let Some((line, c0, c1)) = o.hover_link {
        let row = line + offset;
        if row >= 0 && row < rows as i32 {
            let r = mk_rect(origin, m, c0, row as usize, c1 - c0);
            p.line_segment([r.left_bottom() - Vec2::new(0.0, 2.0), r.right_bottom() - Vec2::new(0.0, 2.0)], Stroke::new(1.5, theme.accent2.color32()));
        }
    }

    // Texto: tramos ASCII por fila con el mismo estilo; el resto, celda a celda.
    let mut run: Option<Run> = None;
    let mut last_row = usize::MAX;
    let mut last_col = 0usize;
    for (row, col, ch, flags, fg) in cells {
        if row != last_row {
            flush_run(p, origin, m, last_row, &mut run);
            last_row = row;
        }
        if boxdraw::is_custom(ch) {
            flush_run(p, origin, m, row, &mut run);
            boxdraw::paint(p, ch, mk_rect(origin, m, col, row, 1), fg);
            last_col = col + 1;
            continue;
        }
        let style = RunStyle {
            fg,
            bold: flags.contains(Flags::BOLD),
            italic: flags.contains(Flags::ITALIC),
            underline: flags.intersects(Flags::ALL_UNDERLINES),
            strike: flags.contains(Flags::STRIKEOUT),
        };
        let simple = ch.is_ascii();
        if simple {
            match &mut run {
                Some(r) if r.style == style && r.start + r.text.chars().count() <= col => {
                    let pad = col - (r.start + r.text.chars().count());
                    r.text.extend(std::iter::repeat_n(' ', pad));
                    r.text.push(ch);
                }
                _ => {
                    flush_run(p, origin, m, row, &mut run);
                    run = Some(Run { style, start: col, text: ch.to_string() });
                }
            }
        } else {
            flush_run(p, origin, m, row, &mut run);
            let mut r = Some(Run { style, start: col, text: ch.to_string() });
            flush_run(p, origin, m, row, &mut r);
        }
        last_col = col;
    }
    let _ = last_col;
    flush_run(p, origin, m, last_row, &mut run);

    // Cursor.
    let mut animating = false;
    let show = mode.contains(TermMode::SHOW_CURSOR) && content.display_offset == 0;
    if show {
        let row = cursor.point.line.0.max(0) as usize;
        let col = cursor.point.column.0;
        let wide = cursor_cell_char.is_some_and(|(_, f)| f.contains(Flags::WIDE_CHAR));
        let target_rect = mk_rect(origin, m, col, row, if wide { 2 } else { 1 });
        let target = target_rect.min;
        let cur = anim.pos.get_or_insert(target);
        if o.cfg.smooth_cursor {
            let k = 1.0 - (-o.dt.max(0.001) * 38.0).exp();
            let d = target - *cur;
            if d.length() > 0.4 {
                *cur += d * k;
                animating = true;
            } else {
                *cur = target;
            }
        } else {
            *cur = target;
        }
        let shown = Rect::from_min_size(*cur, target_rect.size());
        let visible = !o.cfg.cursor_blink || o.blink_on || animating;
        let shape = if !o.focused { CursorShape::Block } else { o.cfg.cursor_shape };
        if !o.focused {
            p.rect_stroke(shown.shrink(0.5), 2.0, Stroke::new(1.5, cursor_col), egui::StrokeKind::Inside);
        } else if visible {
            match shape {
                CursorShape::Block => {
                    p.rect_filled(shown, 2.0, cursor_col);
                    if !animating
                        && let Some((c, _)) = cursor_cell_char
                            && c != ' ' && c != '\0' {
                                if boxdraw::is_custom(c) {
                                    boxdraw::paint(p, c, shown, theme.background.color32());
                                } else {
                                    p.text(shown.left_center(), egui::Align2::LEFT_CENTER, c.to_string(), m.font.clone(), theme.background.color32());
                                }
                            }
                }
                CursorShape::Beam => {
                    p.rect_filled(Rect::from_min_size(shown.min, Vec2::new(2.0, shown.height())), 1.0, cursor_col);
                }
                CursorShape::Underline => {
                    p.rect_filled(Rect::from_min_size(Pos2::new(shown.min.x, shown.max.y - 2.5), Vec2::new(shown.width(), 2.5)), 1.0, cursor_col);
                }
            }
        }
    } else {
        anim.pos = None;
    }
    PaintResult { animating }
}

/// Convierte una posición de pantalla en un punto de la rejilla (línea relativa al historial).
pub fn point_at(pos: Pos2, origin: Pos2, m: &Metrics, cols: usize, rows: usize, display_offset: usize) -> (Point, bool) {
    let fx = (pos.x - origin.x) / m.cw;
    let fy = (pos.y - origin.y) / m.ch;
    let col = (fx.floor().max(0.0) as usize).min(cols.saturating_sub(1));
    let row = (fy.floor().max(0.0) as usize).min(rows.saturating_sub(1));
    let right_half = fx - fx.floor() > 0.5;
    (Point::new(Line(row as i32 - display_offset as i32), Column(col)), right_half)
}

/// Busca una URL que contenga la columna `col` en `line`. Devuelve (inicio, fin_exclusivo, url).
pub fn find_url(line: &[char], col: usize) -> Option<(usize, usize, String)> {
    if col >= line.len() || line[col].is_whitespace() {
        return None;
    }
    let is_sep = |c: char| c.is_whitespace() || matches!(c, '"' | '\'' | '<' | '>' | '`' | '│' | '\0');
    let mut s = col;
    while s > 0 && !is_sep(line[s - 1]) {
        s -= 1;
    }
    let mut e = col + 1;
    while e < line.len() && !is_sep(line[e]) {
        e += 1;
    }
    // Recorta puntuación final y paréntesis desbalanceados.
    while e > s {
        let c = line[e - 1];
        let open = match c { ')' => Some('('), ']' => Some('['), '}' => Some('{'), _ => None };
        let trim = matches!(c, '.' | ',' | ';' | ':' | '!' | '?')
            || open.is_some_and(|o| line[s..e].iter().filter(|x| **x == o).count() < line[s..e].iter().filter(|x| **x == c).count());
        if trim { e -= 1 } else { break }
    }
    let text: String = line[s..e].iter().collect();
    let start = ["https://", "http://", "ftp://", "file://"].iter().filter_map(|p| text.find(p)).min()?;
    let prefix_chars = text[..start].chars().count();
    let s = s + prefix_chars;
    if col < s || col >= e {
        return None;
    }
    let url: String = line[s..e].iter().collect();
    if url.len() < 9 { return None; }
    Some((s, e, url))
}

/// Busca `query` (sin distinguir mayúsculas) en cada línea; devuelve (línea, columna, longitud).
pub fn find_matches(lines: &[(i32, Vec<char>)], query: &str, limit: usize) -> Vec<(i32, usize, usize)> {
    let q: Vec<char> = query.chars().flat_map(|c| c.to_lowercase()).collect();
    let mut out = vec![];
    if q.is_empty() {
        return out;
    }
    for (ln, chars) in lines {
        let low: Vec<char> = chars.iter().map(|c| c.to_lowercase().next().unwrap_or(*c)).collect();
        if low.len() < q.len() {
            continue;
        }
        let mut i = 0;
        while i + q.len() <= low.len() {
            if low[i..i + q.len()] == q[..] {
                out.push((*ln, i, q.len()));
                if out.len() >= limit {
                    return out;
                }
                i += q.len();
            } else {
                i += 1;
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn chars(s: &str) -> Vec<char> { s.chars().collect() }

    #[test]
    fn url_detection() {
        let l = chars("visita https://example.com/a?b=1, ahora");
        let (s, e, u) = find_url(&l, 12).unwrap();
        assert_eq!(u, "https://example.com/a?b=1");
        assert_eq!(l[s], 'h');
        assert_eq!(e - s, u.len());
        assert!(find_url(&l, 2).is_none());
        assert!(find_url(&l, 6).is_none()); // el espacio
        let l = chars("(ver http://a.org/x_(y))");
        assert_eq!(find_url(&l, 8).unwrap().2, "http://a.org/x_(y)");
        let l = chars("sin url aqui");
        assert!(find_url(&l, 2).is_none());
        let l = chars("x=\"https://a.dev/p\"");
        assert_eq!(find_url(&l, 5).unwrap().2, "https://a.dev/p");
    }

    #[test]
    fn search() {
        let lines = vec![(-1, chars("Hola mundo hola")), (0, chars("nada")), (1, chars("HOLA"))];
        let m = find_matches(&lines, "hola", 100);
        assert_eq!(m, vec![(-1, 0, 4), (-1, 11, 4), (1, 0, 4)]);
        assert_eq!(find_matches(&lines, "hola", 2).len(), 2);
        assert!(find_matches(&lines, "", 10).is_empty());
        assert!(find_matches(&lines, "zzz", 10).is_empty());
    }

    #[test]
    fn palette_indices() {
        assert_eq!(indexed_rgb(16), [0, 0, 0]);
        assert_eq!(indexed_rgb(231), [255, 255, 255]);
        assert_eq!(indexed_rgb(196), [255, 0, 0]);
        assert_eq!(indexed_rgb(232), [8, 8, 8]);
        assert_eq!(indexed_rgb(255), [238, 238, 238]);
    }

    #[test]
    fn grid_math() {
        let m = Metrics { cw: 9.0, ch: 18.0, font: FontId::monospace(14.0) };
        assert_eq!(grid_size(Vec2::new(920.0, 380.0), &m, 10.0), (100, 20));
        assert_eq!(grid_size(Vec2::new(1.0, 1.0), &m, 10.0), (2, 1));
        let (pt, right) = point_at(Pos2::new(24.0, 40.0), Pos2::new(10.0, 10.0), &m, 80, 24, 0);
        assert_eq!((pt.column.0, pt.line.0), (1, 1));
        assert!(right);
        let (pt, _) = point_at(Pos2::new(24.0, 40.0), Pos2::new(10.0, 10.0), &m, 80, 24, 5);
        assert_eq!(pt.line.0, -4);
        let (pt, _) = point_at(Pos2::new(9999.0, 9999.0), Pos2::new(0.0, 0.0), &m, 80, 24, 0);
        assert_eq!((pt.column.0, pt.line.0), (79, 23));
    }
}
