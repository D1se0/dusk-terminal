//! Atajos de teclado: combinaciones, valores por defecto por plataforma, personalización,
//! detección de conflictos y coincidencia exacta con los eventos de egui.

use eframe::egui::{Event, InputState, Key, Modifiers};
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Combo {
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
    /// Tecla Cmd de macOS.
    pub meta: bool,
    pub key: Key,
}

impl Combo {
    pub const fn new(ctrl: bool, alt: bool, shift: bool, meta: bool, key: Key) -> Combo {
        Combo { ctrl, alt, shift, meta, key }
    }
    pub fn from_event(key: Key, m: Modifiers) -> Combo {
        Combo { ctrl: m.ctrl, alt: m.alt, shift: m.shift, meta: m.mac_cmd, key }
    }
    pub fn matches(&self, key: Key, m: Modifiers) -> bool {
        self.key == key && self.ctrl == m.ctrl && self.alt == m.alt && self.shift == m.shift && self.meta == m.mac_cmd
    }

    /// Formato persistente (`Ctrl+Shift+T`, `Ctrl+Plus`, `F11`).
    pub fn to_config(self) -> String {
        let mut s = String::new();
        for (on, n) in [(self.ctrl, "Ctrl"), (self.alt, "Alt"), (self.shift, "Shift"), (self.meta, "Cmd")] {
            if on {
                s.push_str(n);
                s.push('+');
            }
        }
        s.push_str(self.key.name());
        s
    }

    pub fn parse(text: &str) -> Option<Combo> {
        let mut c = Combo { ctrl: false, alt: false, shift: false, meta: false, key: Key::A };
        let parts: Vec<&str> = text.split('+').map(str::trim).collect();
        let (last, mods) = parts.split_last()?;
        for m in mods {
            match m.to_ascii_lowercase().as_str() {
                "ctrl" | "control" => c.ctrl = true,
                "alt" | "option" | "opt" => c.alt = true,
                "shift" => c.shift = true,
                "cmd" | "command" | "meta" | "super" | "win" => c.meta = true,
                _ => return None,
            }
        }
        c.key = key_from_text(last)?;
        Some(c)
    }

    /// Partes para mostrar como «chips»: `["Ctrl", "Shift", "T"]`.
    pub fn parts(&self) -> Vec<String> {
        let mut v = vec![];
        for (on, n) in [(self.ctrl, "Ctrl"), (self.alt, "Alt"), (self.shift, "Shift"), (self.meta, "Cmd")] {
            if on {
                v.push(n.to_string());
            }
        }
        v.push(key_display(self.key));
        v
    }

    pub fn display(&self) -> String {
        self.parts().join("+")
    }
}

fn key_from_text(t: &str) -> Option<Key> {
    if let Some(k) = Key::from_name(t) {
        return Some(k);
    }
    // Insensible a mayúsculas para nombres como «pageup» o «f11».
    Key::ALL.iter().copied().find(|k| k.name().eq_ignore_ascii_case(t))
}

pub fn key_display(k: Key) -> String {
    match k {
        Key::Plus => "+".into(),
        Key::Minus => "-".into(),
        Key::Equals => "=".into(),
        Key::Comma => ",".into(),
        Key::Period => ".".into(),
        Key::Slash => "/".into(),
        Key::Backslash => "\\".into(),
        Key::Semicolon => ";".into(),
        Key::OpenBracket => "[".into(),
        Key::CloseBracket => "]".into(),
        Key::Backtick => "`".into(),
        Key::Quote => "'".into(),
        Key::ArrowUp => "↑".into(),
        Key::ArrowDown => "↓".into(),
        Key::ArrowLeft => "←".into(),
        Key::ArrowRight => "→".into(),
        other => other.name().to_string(),
    }
}

/// Acción personalizable.
pub struct ActionInfo {
    pub id: &'static str,
    pub label: &'static str,
    pub group: &'static str,
}

macro_rules! a {
    ($id:expr, $label:expr, $group:expr) => {
        ActionInfo { id: $id, label: $label, group: $group }
    };
}

pub const ACTIONS: &[ActionInfo] = &[
    a!("new_tab", "Nueva pestaña", "Pestañas"),
    a!("close_tab", "Cerrar pestaña", "Pestañas"),
    a!("next_tab", "Pestaña siguiente", "Pestañas"),
    a!("prev_tab", "Pestaña anterior", "Pestañas"),
    a!("goto_tab_1", "Ir a la pestaña 1", "Pestañas"),
    a!("goto_tab_2", "Ir a la pestaña 2", "Pestañas"),
    a!("goto_tab_3", "Ir a la pestaña 3", "Pestañas"),
    a!("goto_tab_4", "Ir a la pestaña 4", "Pestañas"),
    a!("goto_tab_5", "Ir a la pestaña 5", "Pestañas"),
    a!("goto_tab_6", "Ir a la pestaña 6", "Pestañas"),
    a!("goto_tab_7", "Ir a la pestaña 7", "Pestañas"),
    a!("goto_tab_8", "Ir a la pestaña 8", "Pestañas"),
    a!("goto_tab_9", "Ir a la pestaña 9", "Pestañas"),
    a!("copy", "Copiar selección", "Edición"),
    a!("paste", "Pegar", "Edición"),
    a!("search", "Buscar en el historial", "Edición"),
    a!("clear_history", "Borrar historial", "Edición"),
    a!("scroll_page_up", "Historial: página arriba", "Historial"),
    a!("scroll_page_down", "Historial: página abajo", "Historial"),
    a!("scroll_top", "Historial: ir al principio", "Historial"),
    a!("scroll_bottom", "Historial: ir al final", "Historial"),
    a!("zoom_in", "Aumentar fuente", "Vista"),
    a!("zoom_out", "Reducir fuente", "Vista"),
    a!("zoom_reset", "Restablecer fuente", "Vista"),
    a!("fullscreen", "Pantalla completa", "Vista"),
    a!("next_theme", "Siguiente paleta", "Vista"),
    a!("prev_theme", "Paleta anterior", "Vista"),
    a!("palette", "Paleta de comandos", "Aplicación"),
    a!("settings", "Abrir ajustes", "Aplicación"),
    a!("shortcuts_help", "Mostrar chuleta de atajos", "Aplicación"),
];

pub fn info(id: &str) -> Option<&'static ActionInfo> {
    ACTIONS.iter().find(|a| a.id == id)
}

const fn c(ctrl: bool, alt: bool, shift: bool, meta: bool, key: Key) -> Combo {
    Combo::new(ctrl, alt, shift, meta, key)
}

/// Combinaciones por defecto (en macOS el modificador principal es Cmd).
pub fn default_combos(id: &str, mac: bool) -> Vec<Combo> {
    // `p`: modificador principal; en Linux/Windows Ctrl+Shift (para no chocar con el shell), en macOS Cmd.
    let p = |key: Key| if mac { c(false, false, false, true, key) } else { c(true, false, true, false, key) };
    let ps = |key: Key| if mac { c(false, false, true, true, key) } else { c(true, false, true, false, key) };
    let z = |key: Key| if mac { c(false, false, false, true, key) } else { c(true, false, false, false, key) };
    if let Some(n) = id.strip_prefix("goto_tab_") {
        let key = match n {
            "1" => Key::Num1, "2" => Key::Num2, "3" => Key::Num3, "4" => Key::Num4, "5" => Key::Num5,
            "6" => Key::Num6, "7" => Key::Num7, "8" => Key::Num8, "9" => Key::Num9,
            _ => return vec![],
        };
        return vec![if mac { c(false, false, false, true, key) } else { c(false, true, false, false, key) }];
    }
    match id {
        "new_tab" => vec![p(Key::T)],
        "close_tab" => vec![p(Key::W)],
        "next_tab" => {
            let mut v = vec![c(true, false, false, false, Key::Tab)];
            if mac {
                v.push(c(false, false, true, true, Key::CloseBracket));
            }
            v
        }
        "prev_tab" => {
            let mut v = vec![c(true, false, true, false, Key::Tab)];
            if mac {
                v.push(c(false, false, true, true, Key::OpenBracket));
            }
            v
        }
        "copy" => {
            let mut v = vec![p(Key::C)];
            if !mac {
                v.push(c(true, false, false, false, Key::Insert));
            }
            v
        }
        "paste" => {
            let mut v = vec![p(Key::V)];
            if !mac {
                v.push(c(false, false, true, false, Key::Insert));
            }
            v
        }
        "search" => vec![if mac { c(false, false, false, true, Key::F) } else { ps(Key::F) }],
        "clear_history" => vec![p(Key::K)],
        "scroll_page_up" => vec![c(false, false, true, false, Key::PageUp)],
        "scroll_page_down" => vec![c(false, false, true, false, Key::PageDown)],
        "scroll_top" => vec![c(false, false, true, false, Key::Home)],
        "scroll_bottom" => vec![c(false, false, true, false, Key::End)],
        "zoom_in" => vec![z(Key::Equals), z(Key::Plus)],
        "zoom_out" => vec![z(Key::Minus)],
        "zoom_reset" => vec![z(Key::Num0)],
        "fullscreen" => vec![c(false, false, false, false, Key::F11)],
        "next_theme" => vec![ps(Key::L)],
        "prev_theme" => vec![],
        "palette" => vec![ps(Key::P)],
        "settings" => vec![z(Key::Comma)],
        "shortcuts_help" => vec![c(false, false, false, false, Key::F1)],
        _ => vec![],
    }
}

/// Teclas modificadoras (egui las emite como teclas físicas): nunca forman parte de un atajo por sí solas.
pub fn is_modifier_key(k: Key) -> bool {
    matches!(
        k,
        Key::ShiftLeft | Key::ShiftRight | Key::ControlLeft | Key::ControlRight | Key::AltLeft | Key::AltRight | Key::SuperLeft | Key::SuperRight
    )
}

pub fn is_function_key(k: Key) -> bool {
    matches!(k, Key::F1 | Key::F2 | Key::F3 | Key::F4 | Key::F5 | Key::F6 | Key::F7 | Key::F8 | Key::F9 | Key::F10 | Key::F11 | Key::F12)
}

/// Comprueba que una combinación se puede asignar sin romper el uso normal del terminal.
pub fn validate(c: &Combo, mac: bool) -> Result<(), &'static str> {
    if is_modifier_key(c.key) {
        return Err("Un modificador solo no es un atajo");
    }
    if matches!(c.key, Key::Escape | Key::Enter | Key::Backspace | Key::Delete | Key::Space | Key::Tab)
        && !(c.ctrl || c.alt || c.meta)
    {
        return Err("Esa tecla sola es necesaria para escribir en el terminal");
    }
    let nav = matches!(c.key, Key::PageUp | Key::PageDown | Key::Home | Key::End | Key::Insert);
    if !(c.ctrl || c.alt || c.meta) && !is_function_key(c.key) && !(c.shift && nav) {
        return Err("Añade Ctrl, Alt o Cmd (las teclas normales se escriben en el terminal)");
    }
    // egui-winit convierte Ctrl/Cmd+C/X/V en eventos de portapapeles, no en teclas.
    if !mac && c.ctrl && !c.alt && !c.shift && matches!(c.key, Key::C | Key::X | Key::V) {
        return Err("Ctrl+C / Ctrl+X / Ctrl+V están reservados (interrumpir, cortar, pegar)");
    }
    if mac && c.meta && !c.alt && !c.shift && matches!(c.key, Key::C | Key::X | Key::V) {
        return Err("Cmd+C / Cmd+X / Cmd+V están reservados por el sistema");
    }
    Ok(())
}

#[derive(Clone, Debug, PartialEq)]
pub struct Keymap {
    map: BTreeMap<&'static str, Vec<Combo>>,
    mac: bool,
}

impl Keymap {
    pub fn defaults(mac: bool) -> Keymap {
        let map = ACTIONS.iter().map(|a| (a.id, default_combos(a.id, mac))).collect();
        Keymap { map, mac }
    }

    /// Aplica los cambios del usuario (ignora ids desconocidos y combinaciones ilegibles o inválidas).
    pub fn from_overrides(over: &BTreeMap<String, String>, mac: bool) -> Keymap {
        let mut km = Keymap::defaults(mac);
        for (id, text) in over {
            let Some(a) = info(id) else { continue };
            let mut combos = vec![];
            let mut ok = true;
            for part in text.split(',').map(str::trim).filter(|s| !s.is_empty()) {
                match Combo::parse(part) {
                    Some(cmb) if validate(&cmb, mac).is_ok() => combos.push(cmb),
                    _ => ok = false,
                }
            }
            if ok {
                km.map.insert(a.id, combos);
            }
        }
        km
    }

    pub fn to_overrides(&self) -> BTreeMap<String, String> {
        let mut out = BTreeMap::new();
        for a in ACTIONS {
            let cur = &self.map[a.id];
            if *cur != default_combos(a.id, self.mac) {
                out.insert(a.id.to_string(), cur.iter().map(|c| c.to_config()).collect::<Vec<_>>().join(", "));
            }
        }
        out
    }

    pub fn combos(&self, id: &str) -> &[Combo] {
        self.map.get(id).map(Vec::as_slice).unwrap_or(&[])
    }

    pub fn is_modified(&self, id: &str) -> bool {
        self.combos(id) != default_combos(id, self.mac).as_slice()
    }

    /// Texto breve de la primera combinación, o «—».
    pub fn label(&self, id: &str) -> String {
        self.combos(id).first().map(Combo::display).unwrap_or_else(|| "—".into())
    }

    /// Acción que ya usa esta combinación (distinta de `except`).
    pub fn conflict(&self, combo: &Combo, except: &str) -> Option<&'static str> {
        ACTIONS.iter().find(|a| a.id != except && self.map[a.id].contains(combo)).map(|a| a.id)
    }

    /// Asigna una combinación única a la acción. Si otra acción la usaba, se la quita y se devuelve su id.
    pub fn assign(&mut self, id: &str, combo: Combo) -> Result<Option<&'static str>, &'static str> {
        validate(&combo, self.mac)?;
        let a = info(id).ok_or("Acción desconocida")?;
        let displaced = self.conflict(&combo, id);
        if let Some(d) = displaced {
            self.map.get_mut(d).unwrap().retain(|x| *x != combo);
        }
        self.map.insert(a.id, vec![combo]);
        Ok(displaced)
    }

    pub fn clear(&mut self, id: &str) {
        if let Some(a) = info(id) {
            self.map.insert(a.id, vec![]);
        }
    }

    pub fn reset(&mut self, id: &str) {
        if let Some(a) = info(id) {
            self.map.insert(a.id, default_combos(a.id, self.mac));
        }
    }

    pub fn reset_all(&mut self) {
        *self = Keymap::defaults(self.mac);
    }

    /// Consume del `InputState` las pulsaciones que coincidan exactamente con alguna acción.
    pub fn poll(&self, input: &mut InputState) -> Vec<&'static str> {
        let mut fired = vec![];
        input.events.retain(|ev| {
            if let Event::Key { key, pressed: true, modifiers, .. } = ev {
                for a in ACTIONS {
                    if self.map[a.id].iter().any(|c| c.matches(*key, *modifiers)) {
                        fired.push(a.id);
                        return false;
                    }
                }
            }
            true
        });
        fired
    }

}

#[cfg(test)]
mod tests {
    use super::*;

    fn m(ctrl: bool, shift: bool, alt: bool) -> Modifiers {
        Modifiers { ctrl, shift, alt, ..Modifiers::NONE }
    }

    #[test]
    fn modifier_keys_are_rejected() {
        assert!(validate(&Combo::new(true, false, false, false, Key::AltLeft), false).is_err());
        assert!(validate(&Combo::new(false, false, true, false, Key::ShiftRight), false).is_err());
    }

    #[test]
    fn parse_and_format_roundtrip() {
        for s in ["Ctrl+Shift+T", "Ctrl+Plus", "F11", "Alt+1", "Shift+PageUp", "Ctrl+Alt+Shift+Comma", "Cmd+K"] {
            let c = Combo::parse(s).unwrap_or_else(|| panic!("no parsea {s}"));
            assert_eq!(c.to_config(), s);
        }
        assert_eq!(Combo::parse("ctrl+shift+t").unwrap(), Combo::parse("Ctrl+Shift+T").unwrap());
        assert_eq!(Combo::parse("control + pageup").unwrap().key, Key::PageUp);
        assert!(Combo::parse("").is_none());
        assert!(Combo::parse("Ctrl+").is_none());
        assert!(Combo::parse("Hyper+T").is_none());
        assert!(Combo::parse("Ctrl+NoExiste").is_none());
        assert_eq!(Combo::parse("Ctrl+=").unwrap().key, Key::Equals);
    }

    #[test]
    fn display_chips() {
        assert_eq!(Combo::parse("Ctrl+Shift+T").unwrap().parts(), ["Ctrl", "Shift", "T"]);
        assert_eq!(Combo::parse("Ctrl+Minus").unwrap().display(), "Ctrl+-");
    }

    #[test]
    fn exact_modifier_matching() {
        // Regresión: Ctrl+Shift+Tab no debe disparar «pestaña siguiente» (Ctrl+Tab).
        let km = Keymap::defaults(false);
        let next = Combo::parse("Ctrl+Tab").unwrap();
        assert!(next.matches(Key::Tab, m(true, false, false)));
        assert!(!next.matches(Key::Tab, m(true, true, false)));
        assert!(km.combos("prev_tab")[0].matches(Key::Tab, m(true, true, false)));
    }

    #[test]
    fn defaults_have_no_internal_conflicts() {
        for mac in [false, true] {
            let km = Keymap::defaults(mac);
            for a in ACTIONS {
                for cmb in km.combos(a.id) {
                    assert_eq!(km.conflict(cmb, a.id), None, "{} choca (mac={mac}): {}", a.id, cmb.display());
                    // En macOS Cmd+C/V llegan como eventos de portapapeles: válidos por defecto pero no asignables.
                    if !(mac && matches!(a.id, "copy" | "paste")) {
                        assert!(validate(cmb, mac).is_ok(), "{} por defecto inválido: {}", a.id, cmb.display());
                    }
                }
            }
        }
    }

    #[test]
    fn overrides_roundtrip_and_only_diffs_are_stored() {
        let mut km = Keymap::defaults(false);
        assert!(km.to_overrides().is_empty());
        km.assign("new_tab", Combo::parse("Ctrl+Alt+N").unwrap()).unwrap();
        km.clear("close_tab");
        let o = km.to_overrides();
        assert_eq!(o.len(), 2);
        assert_eq!(o["new_tab"], "Ctrl+Alt+N");
        assert_eq!(o["close_tab"], "");
        let back = Keymap::from_overrides(&o, false);
        assert_eq!(back, km);
        assert_eq!(back.label("close_tab"), "—");
        assert_eq!(back.label("new_tab"), "Ctrl+Alt+N");
    }

    #[test]
    fn assign_displaces_conflicting_action() {
        let mut km = Keymap::defaults(false);
        let search = km.combos("search")[0];
        let displaced = km.assign("clear_history", search).unwrap();
        assert_eq!(displaced, Some("search"));
        assert!(km.combos("search").is_empty());
        assert_eq!(km.combos("clear_history"), [search]);
        km.reset_all();
        assert!(!km.is_modified("search") && !km.is_modified("clear_history"));
    }

    #[test]
    fn validation_rules() {
        let v = |s: &str| validate(&Combo::parse(s).unwrap(), false);
        assert!(v("Ctrl+Shift+T").is_ok());
        assert!(v("F5").is_ok());
        assert!(v("Shift+PageUp").is_ok());
        assert!(v("T").is_err());
        assert!(v("Shift+T").is_err());
        assert!(v("Enter").is_err());
        assert!(v("Ctrl+C").is_err());
        assert!(v("Ctrl+V").is_err());
        assert!(v("Ctrl+Shift+C").is_ok());
        assert!(validate(&Combo::parse("Cmd+C").unwrap(), true).is_err());
    }

    #[test]
    fn bad_overrides_are_ignored() {
        let mut o = BTreeMap::new();
        o.insert("new_tab".to_string(), "Ctrl+Nonsense".to_string());
        o.insert("accion_falsa".to_string(), "Ctrl+Q".to_string());
        o.insert("palette".to_string(), "Q".to_string()); // inválida: tecla sola
        let km = Keymap::from_overrides(&o, false);
        assert_eq!(km, Keymap::defaults(false));
    }

    #[test]
    fn poll_consumes_only_exact_matches() {
        let km = Keymap::defaults(false);
        let mut st = InputState::default();
        st.events = vec![
            Event::Key { key: Key::Tab, physical_key: None, pressed: true, repeat: false, modifiers: m(true, true, false) },
            Event::Key { key: Key::A, physical_key: None, pressed: true, repeat: false, modifiers: Modifiers::NONE },
            Event::Key { key: Key::T, physical_key: None, pressed: false, repeat: false, modifiers: m(true, true, false) },
        ];
        let fired = km.poll(&mut st);
        assert_eq!(fired, vec!["prev_tab"]);
        assert_eq!(st.events.len(), 2); // la tecla A y el «soltar» se conservan
    }
}
