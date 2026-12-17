//! Dibujo geométrico de caracteres de caja y bloques (TUI nítidas, sin huecos entre líneas).

use eframe::egui::{Color32, Painter, Pos2, Rect, Vec2};

/// Peso de cada brazo: 0 ninguno, 1 fino, 2 grueso, 3 doble. Orden: arriba, abajo, izquierda, derecha.
pub fn box_arms(c: char) -> Option<[u8; 4]> {
    let t: &[(&str, [u8; 4])] = &[
        ("─", [0, 0, 1, 1]), ("━", [0, 0, 2, 2]), ("│", [1, 1, 0, 0]), ("┃", [2, 2, 0, 0]),
        ("┌", [0, 1, 0, 1]), ("┏", [0, 2, 0, 2]), ("┐", [0, 1, 1, 0]), ("┓", [0, 2, 2, 0]),
        ("└", [1, 0, 0, 1]), ("┗", [2, 0, 0, 2]), ("┘", [1, 0, 1, 0]), ("┛", [2, 0, 2, 0]),
        ("├", [1, 1, 0, 1]), ("┣", [2, 2, 0, 2]), ("┤", [1, 1, 1, 0]), ("┫", [2, 2, 2, 0]),
        ("┬", [0, 1, 1, 1]), ("┳", [0, 2, 2, 2]), ("┴", [1, 0, 1, 1]), ("┻", [2, 0, 2, 2]),
        ("┼", [1, 1, 1, 1]), ("╋", [2, 2, 2, 2]),
        ("╭", [0, 1, 0, 1]), ("╮", [0, 1, 1, 0]), ("╰", [1, 0, 0, 1]), ("╯", [1, 0, 1, 0]),
        ("═", [0, 0, 3, 3]), ("║", [3, 3, 0, 0]), ("╔", [0, 3, 0, 3]), ("╗", [0, 3, 3, 0]),
        ("╚", [3, 0, 0, 3]), ("╝", [3, 0, 3, 0]), ("╠", [3, 3, 0, 3]), ("╣", [3, 3, 3, 0]),
        ("╦", [0, 3, 3, 3]), ("╩", [3, 0, 3, 3]), ("╬", [3, 3, 3, 3]),
        ("╴", [0, 0, 1, 0]), ("╵", [1, 0, 0, 0]), ("╶", [0, 0, 0, 1]), ("╷", [0, 1, 0, 0]),
    ];
    t.iter().find(|(s, _)| s.starts_with(c)).map(|(_, a)| *a)
}

/// Fracción (x0,y0,x1,y1) rellena de un carácter de bloque, más la opacidad.
pub fn block_rects(c: char) -> Option<(Vec<[f32; 4]>, f32)> {
    let u = c as u32;
    Some(match c {
        '█' => (vec![[0., 0., 1., 1.]], 1.0),
        '▀' => (vec![[0., 0., 1., 0.5]], 1.0),
        '▄' => (vec![[0., 0.5, 1., 1.]], 1.0),
        '▌' => (vec![[0., 0., 0.5, 1.]], 1.0),
        '▐' => (vec![[0.5, 0., 1., 1.]], 1.0),
        '░' => (vec![[0., 0., 1., 1.]], 0.25),
        '▒' => (vec![[0., 0., 1., 1.]], 0.5),
        '▓' => (vec![[0., 0., 1., 1.]], 0.75),
        '▘' => (vec![[0., 0., 0.5, 0.5]], 1.0),
        '▝' => (vec![[0.5, 0., 1., 0.5]], 1.0),
        '▖' => (vec![[0., 0.5, 0.5, 1.]], 1.0),
        '▗' => (vec![[0.5, 0.5, 1., 1.]], 1.0),
        '▚' => (vec![[0., 0., 0.5, 0.5], [0.5, 0.5, 1., 1.]], 1.0),
        '▞' => (vec![[0.5, 0., 1., 0.5], [0., 0.5, 0.5, 1.]], 1.0),
        '▙' => (vec![[0., 0., 0.5, 1.], [0.5, 0.5, 1., 1.]], 1.0),
        '▛' => (vec![[0., 0., 1., 0.5], [0., 0.5, 0.5, 1.]], 1.0),
        '▜' => (vec![[0., 0., 1., 0.5], [0.5, 0.5, 1., 1.]], 1.0),
        '▟' => (vec![[0.5, 0., 1., 1.], [0., 0.5, 0.5, 1.]], 1.0),
        // ▁..▇ octavos inferiores
        '\u{2581}'..='\u{2587}' => {
            let n = (u - 0x2580) as f32 / 8.0;
            (vec![[0., 1. - n, 1., 1.]], 1.0)
        }
        // ▉..▏ octavos izquierdos
        '\u{2589}'..='\u{258F}' => {
            let n = (0x2590 - u) as f32 / 8.0;
            (vec![[0., 0., n, 1.]], 1.0)
        }
        '▔' => (vec![[0., 0., 1., 0.125]], 1.0),
        '▕' => (vec![[0.875, 0., 1., 1.]], 1.0),
        _ => return None,
    })
}

pub fn is_custom(c: char) -> bool {
    box_arms(c).is_some() || block_rects(c).is_some()
}

pub fn paint(p: &Painter, c: char, cell: Rect, color: Color32) {
    if let Some((rects, alpha)) = block_rects(c) {
        let col = color.gamma_multiply(alpha);
        for r in rects {
            let rr = Rect::from_min_max(
                Pos2::new(cell.min.x + r[0] * cell.width(), cell.min.y + r[1] * cell.height()),
                Pos2::new(cell.min.x + r[2] * cell.width(), cell.min.y + r[3] * cell.height()),
            );
            // Un píxel extra evita costuras entre celdas contiguas.
            p.rect_filled(rr.expand2(Vec2::new(0.25, 0.25)), 0.0, col);
        }
        return;
    }
    let Some(a) = box_arms(c) else { return };
    let cx = (cell.center().x).round();
    let cy = (cell.center().y).round();
    let thin = (cell.height() / 14.0).max(1.0).round();
    let thick = thin * 2.0;
    let gap = thin * 1.5; // separación entre trazos de las líneas dobles
    let th = |w: u8| if w == 2 { thick } else { thin };
    let line = |x0: f32, y0: f32, x1: f32, y1: f32| {
        p.rect_filled(Rect::from_min_max(Pos2::new(x0, y0), Pos2::new(x1, y1)), 0.0, color);
    };
    let [up, down, left, right] = a;
    let draw_h = |w: u8, to_left: bool| {
        if w == 0 { return; }
        let (x0, x1) = if to_left { (cell.min.x, cx + th(w.min(2)) / 2.0) } else { (cx - th(w.min(2)) / 2.0, cell.max.x) };
        if w == 3 {
            let (x0, x1) = if to_left { (cell.min.x, cx + gap) } else { (cx - gap, cell.max.x) };
            line(x0, cy - gap, x1, cy - gap + thin);
            line(x0, cy + gap - thin, x1, cy + gap);
        } else {
            line(x0, cy - th(w) / 2.0, x1, cy - th(w) / 2.0 + th(w));
        }
    };
    let draw_v = |w: u8, to_up: bool| {
        if w == 0 { return; }
        if w == 3 {
            let (y0, y1) = if to_up { (cell.min.y, cy + gap) } else { (cy - gap, cell.max.y) };
            line(cx - gap, y0, cx - gap + thin, y1);
            line(cx + gap - thin, y0, cx + gap, y1);
        } else {
            let (y0, y1) = if to_up { (cell.min.y, cy + th(w) / 2.0) } else { (cy - th(w) / 2.0, cell.max.y) };
            line(cx - th(w) / 2.0, y0, cx - th(w) / 2.0 + th(w), y1);
        }
    };
    draw_h(left, true);
    draw_h(right, false);
    draw_v(up, true);
    draw_v(down, false);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arms_table() {
        assert_eq!(box_arms('┼'), Some([1, 1, 1, 1]));
        assert_eq!(box_arms('═'), Some([0, 0, 3, 3]));
        assert_eq!(box_arms('a'), None);
        assert!(is_custom('█') && is_custom('╰') && !is_custom('x'));
    }

    #[test]
    fn blocks() {
        let (r, a) = block_rects('▄').unwrap();
        assert_eq!(r, vec![[0., 0.5, 1., 1.]]);
        assert_eq!(a, 1.0);
        let (r, _) = block_rects('\u{2584}').unwrap();
        assert_eq!(r.len(), 1);
        let (r, _) = block_rects('\u{2588}').unwrap();
        assert_eq!(r, vec![[0., 0., 1., 1.]]);
        // octavos
        let (r, _) = block_rects('\u{2581}').unwrap();
        assert!((r[0][1] - 0.875).abs() < 1e-6);
        let (r, _) = block_rects('\u{258F}').unwrap();
        assert!((r[0][2] - 0.125).abs() < 1e-6);
        assert!(block_rects('a').is_none());
    }
}
