//! Traducción de teclado y ratón a secuencias de bytes para el PTY.

use alacritty_terminal::term::TermMode;
use eframe::egui::{Key, Modifiers};

fn xterm_mod(m: Modifiers) -> u8 {
    1 + m.shift as u8 + 2 * m.alt as u8 + 4 * m.ctrl as u8
}

fn csi_key(final_byte: u8, m: Modifiers) -> Vec<u8> {
    if m.shift || m.alt || m.ctrl {
        format!("\x1b[1;{}{}", xterm_mod(m), final_byte as char).into_bytes()
    } else {
        vec![0x1b, b'[', final_byte]
    }
}

fn csi_tilde(n: u8, m: Modifiers) -> Vec<u8> {
    if m.shift || m.alt || m.ctrl {
        format!("\x1b[{};{}~", n, xterm_mod(m)).into_bytes()
    } else {
        format!("\x1b[{n}~").into_bytes()
    }
}

/// Bytes para una tecla "no textual". Devuelve `None` si la tecla no se envía como
/// secuencia (el texto normal llega por [`encode_text`]).
pub fn encode_key(key: Key, m: Modifiers, mode: TermMode) -> Option<Vec<u8>> {
    let app = mode.contains(TermMode::APP_CURSOR);
    let arrow = |c: u8| -> Vec<u8> {
        if app && !(m.shift || m.alt || m.ctrl) { vec![0x1b, b'O', c] } else { csi_key(c, m) }
    };
    let alt_prefix = |mut v: Vec<u8>| -> Vec<u8> {
        if m.alt {
            v.insert(0, 0x1b);
        }
        v
    };
    Some(match key {
        Key::Enter => alt_prefix(vec![b'\r']),
        Key::Tab => {
            if m.shift { b"\x1b[Z".to_vec() } else { alt_prefix(vec![b'\t']) }
        }
        Key::Backspace => {
            if m.ctrl { vec![0x17] } else { alt_prefix(vec![0x7f]) }
        }
        Key::Escape => vec![0x1b],
        Key::ArrowUp => arrow(b'A'),
        Key::ArrowDown => arrow(b'B'),
        Key::ArrowRight => arrow(b'C'),
        Key::ArrowLeft => arrow(b'D'),
        Key::Home => {
            if app && !(m.shift || m.alt || m.ctrl) { b"\x1bOH".to_vec() } else { csi_key(b'H', m) }
        }
        Key::End => {
            if app && !(m.shift || m.alt || m.ctrl) { b"\x1bOF".to_vec() } else { csi_key(b'F', m) }
        }
        Key::Insert => csi_tilde(2, m),
        Key::Delete => csi_tilde(3, m),
        Key::PageUp => csi_tilde(5, m),
        Key::PageDown => csi_tilde(6, m),
        Key::F1 | Key::F2 | Key::F3 | Key::F4 => {
            let c = match key { Key::F1 => b'P', Key::F2 => b'Q', Key::F3 => b'R', _ => b'S' };
            if m.shift || m.alt || m.ctrl {
                format!("\x1b[1;{}{}", xterm_mod(m), c as char).into_bytes()
            } else {
                vec![0x1b, b'O', c]
            }
        }
        Key::F5 => csi_tilde(15, m),
        Key::F6 => csi_tilde(17, m),
        Key::F7 => csi_tilde(18, m),
        Key::F8 => csi_tilde(19, m),
        Key::F9 => csi_tilde(20, m),
        Key::F10 => csi_tilde(21, m),
        Key::F11 => csi_tilde(23, m),
        Key::F12 => csi_tilde(24, m),
        k if m.ctrl && !m.alt => {
            // Ctrl+letra → byte de control.
            let name = k.name();
            if name.len() == 1 {
                let c = name.as_bytes()[0].to_ascii_uppercase();
                match c {
                    b'A'..=b'Z' => vec![c - b'A' + 1],
                    _ => return ctrl_symbol(k),
                }
            } else {
                return ctrl_symbol(k);
            }
        }
        _ => return None,
    })
}

fn ctrl_symbol(k: Key) -> Option<Vec<u8>> {
    Some(vec![match k {
        Key::Space => 0x00,
        Key::OpenBracket => 0x1b,
        Key::Backslash => 0x1c,
        Key::CloseBracket => 0x1d,
        _ => return None,
    }])
}

/// Texto tecleado (con Alt se antepone ESC).
pub fn encode_text(s: &str, m: Modifiers) -> Vec<u8> {
    let mut v = Vec::with_capacity(s.len() + 1);
    if m.alt && !m.ctrl {
        v.push(0x1b);
    }
    v.extend_from_slice(s.as_bytes());
    v
}

/// Pegado: con "bracketed paste" activo se rodea con marcas; se eliminan marcas embebidas.
pub fn encode_paste(text: &str, mode: TermMode) -> Vec<u8> {
    if mode.contains(TermMode::BRACKETED_PASTE) {
        let clean = text.replace("\x1b[201~", "").replace("\x1b[200~", "");
        let mut v = b"\x1b[200~".to_vec();
        v.extend_from_slice(clean.as_bytes());
        v.extend_from_slice(b"\x1b[201~");
        v
    } else {
        text.replace("\r\n", "\r").replace('\n', "\r").into_bytes()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MouseKind {
    Press,
    Release,
    Drag,
    Move,
}

/// Informe de ratón. `button`: 0 izq, 1 medio, 2 der, 64 rueda arriba, 65 rueda abajo.
/// `col`/`row` empiezan en 0. Devuelve `None` si el modo activo no lo solicita.
pub fn encode_mouse(button: u8, kind: MouseKind, col: usize, row: usize, m: Modifiers, mode: TermMode) -> Option<Vec<u8>> {
    if !mode.intersects(TermMode::MOUSE_MODE) {
        return None;
    }
    let is_wheel = button >= 64;
    match kind {
        MouseKind::Drag if !mode.intersects(TermMode::MOUSE_DRAG | TermMode::MOUSE_MOTION) => return None,
        MouseKind::Move if !mode.contains(TermMode::MOUSE_MOTION) => return None,
        MouseKind::Release if is_wheel => return None,
        _ => {}
    }
    let mut cb = button as u32;
    if matches!(kind, MouseKind::Drag | MouseKind::Move) {
        cb += 32;
    }
    if kind == MouseKind::Move {
        cb = 35; // movimiento sin botón
    }
    if m.shift { cb += 4; }
    if m.alt { cb += 8; }
    if m.ctrl { cb += 16; }
    if mode.contains(TermMode::SGR_MOUSE) {
        let end = if kind == MouseKind::Release { 'm' } else { 'M' };
        Some(format!("\x1b[<{};{};{}{}", cb, col + 1, row + 1, end).into_bytes())
    } else {
        if col >= 222 || row >= 222 {
            return None;
        }
        let cb = if kind == MouseKind::Release { 3 + (cb & !3) } else { cb };
        Some(vec![0x1b, b'[', b'M', 32 + cb as u8, 33 + col as u8, 33 + row as u8])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NONE: Modifiers = Modifiers::NONE;
    fn ctrl() -> Modifiers { Modifiers { ctrl: true, ..NONE } }
    fn shift() -> Modifiers { Modifiers { shift: true, ..NONE } }
    fn alt() -> Modifiers { Modifiers { alt: true, ..NONE } }
    fn k(key: Key, m: Modifiers) -> Vec<u8> { encode_key(key, m, TermMode::NONE).unwrap() }

    #[test]
    fn basic_keys() {
        assert_eq!(k(Key::Enter, NONE), b"\r");
        assert_eq!(k(Key::Backspace, NONE), [0x7f]);
        assert_eq!(k(Key::Tab, NONE), b"\t");
        assert_eq!(k(Key::Tab, shift()), b"\x1b[Z");
        assert_eq!(k(Key::Escape, NONE), [0x1b]);
        assert_eq!(k(Key::Enter, alt()), b"\x1b\r");
    }

    #[test]
    fn ctrl_letters() {
        assert_eq!(k(Key::C, ctrl()), [3]);
        assert_eq!(k(Key::D, ctrl()), [4]);
        assert_eq!(k(Key::Z, ctrl()), [26]);
        assert_eq!(k(Key::A, ctrl()), [1]);
        assert_eq!(k(Key::Space, ctrl()), [0]);
        assert_eq!(k(Key::OpenBracket, ctrl()), [0x1b]);
        assert!(encode_key(Key::A, NONE, TermMode::NONE).is_none());
    }

    #[test]
    fn arrows_and_modes() {
        assert_eq!(k(Key::ArrowUp, NONE), b"\x1b[A");
        assert_eq!(encode_key(Key::ArrowUp, NONE, TermMode::APP_CURSOR).unwrap(), b"\x1bOA");
        assert_eq!(k(Key::ArrowRight, ctrl()), b"\x1b[1;5C");
        assert_eq!(k(Key::ArrowLeft, Modifiers { ctrl: true, shift: true, ..NONE }), b"\x1b[1;6D");
        assert_eq!(encode_key(Key::ArrowUp, ctrl(), TermMode::APP_CURSOR).unwrap(), b"\x1b[1;5A");
        assert_eq!(k(Key::Home, NONE), b"\x1b[H");
        assert_eq!(k(Key::Delete, NONE), b"\x1b[3~");
        assert_eq!(k(Key::PageUp, shift()), b"\x1b[5;2~");
    }

    #[test]
    fn function_keys() {
        assert_eq!(k(Key::F1, NONE), b"\x1bOP");
        assert_eq!(k(Key::F5, NONE), b"\x1b[15~");
        assert_eq!(k(Key::F12, NONE), b"\x1b[24~");
        assert_eq!(k(Key::F2, ctrl()), b"\x1b[1;5Q");
    }

    #[test]
    fn text_and_paste() {
        assert_eq!(encode_text("a", NONE), b"a");
        assert_eq!(encode_text("á", NONE), "á".as_bytes());
        assert_eq!(encode_text("x", alt()), b"\x1bx");
        assert_eq!(encode_paste("a\nb\r\nc", TermMode::NONE), b"a\rb\rc");
        assert_eq!(encode_paste("hi", TermMode::BRACKETED_PASTE), b"\x1b[200~hi\x1b[201~");
        // Un pegado malicioso no puede cerrar el bracket antes de tiempo.
        assert_eq!(
            encode_paste("a\x1b[201~rm -rf /", TermMode::BRACKETED_PASTE),
            b"\x1b[200~arm -rf /\x1b[201~"
        );
    }

    #[test]
    fn mouse() {
        let sgr = TermMode::MOUSE_REPORT_CLICK | TermMode::SGR_MOUSE;
        assert_eq!(encode_mouse(0, MouseKind::Press, 0, 0, NONE, sgr).unwrap(), b"\x1b[<0;1;1M");
        assert_eq!(encode_mouse(0, MouseKind::Release, 4, 2, NONE, sgr).unwrap(), b"\x1b[<0;5;3m");
        assert_eq!(encode_mouse(64, MouseKind::Press, 1, 1, NONE, sgr).unwrap(), b"\x1b[<64;2;2M");
        assert!(encode_mouse(0, MouseKind::Press, 0, 0, NONE, TermMode::NONE).is_none());
        assert!(encode_mouse(0, MouseKind::Drag, 0, 0, NONE, sgr).is_none());
        let legacy = TermMode::MOUSE_REPORT_CLICK;
        assert_eq!(encode_mouse(0, MouseKind::Press, 0, 0, NONE, legacy).unwrap(), [0x1b, b'[', b'M', 32, 33, 33]);
        assert!(encode_mouse(0, MouseKind::Press, 300, 0, NONE, legacy).is_none());
    }
}
