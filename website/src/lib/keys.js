// Port a JavaScript del sistema de atajos de Dusk (src/keys.rs): formato, validación y asignación.
import generated from '../data/generated.json' with { type: 'json' };

export const ACTIONS = generated.actions;
export const MODIFIER_CODES = ['ShiftLeft', 'ShiftRight', 'ControlLeft', 'ControlRight', 'AltLeft', 'AltRight', 'MetaLeft', 'MetaRight'];

const NAMES = { Equal: 'Equals', Minus: 'Minus', Comma: ',', Period: '.', Backquote: '`', Slash: '/', Backslash: '\\', Semicolon: ';', Quote: "'", BracketLeft: '[', BracketRight: ']' };

/** Convierte un KeyboardEvent en un nombre de tecla canónico (por posición física, como en la app). */
export function keyName(e) {
  const c = e.code;
  if (/^Key[A-Z]$/.test(c)) return c.slice(3);
  if (/^Digit\d$/.test(c)) return c.slice(5);
  if (/^F\d{1,2}$/.test(c)) return c;
  if (c === 'NumpadAdd') return 'Plus';
  if (NAMES[c]) return NAMES[c];
  return c.replace('Arrow', '');
}

export const combo = (ctrl, alt, shift, meta, key) => ({ ctrl, alt, shift, meta, key });
export const comboFromEvent = (e) => combo(e.ctrlKey, e.altKey, e.shiftKey, e.metaKey, keyName(e));
export const comboEq = (a, b) => a.ctrl === b.ctrl && a.alt === b.alt && a.shift === b.shift && a.meta === b.meta && a.key === b.key;
export const display = (c) => [c.ctrl && 'Ctrl', c.alt && 'Alt', c.shift && 'Shift', c.meta && 'Cmd', c.key].filter(Boolean).join('+');
export const parts = (c) => [c.ctrl && 'Ctrl', c.alt && 'Alt', c.shift && 'Shift', c.meta && 'Cmd', c.key].filter(Boolean);

export function parseCombo(text) {
  const bits = text.split('+').map((s) => s.trim()).filter(Boolean);
  if (!bits.length) return null;
  const c = combo(false, false, false, false, '');
  for (const b of bits) {
    const l = b.toLowerCase();
    if (l === 'ctrl') c.ctrl = true;
    else if (l === 'alt') c.alt = true;
    else if (l === 'shift') c.shift = true;
    else if (l === 'cmd' || l === 'meta' || l === 'super') c.meta = true;
    else c.key = b.length === 1 ? b.toUpperCase() : b;
  }
  return c.key ? c : null;
}

const isFn = (k) => /^F([1-9]|1[0-2])$/.test(k);
/** Devuelve null si es válido o el motivo del rechazo (mismos mensajes que la app). */
export function validate(c) {
  if (['Escape', 'Enter', 'Backspace', 'Delete', 'Space', 'Tab'].includes(c.key) && !(c.ctrl || c.alt || c.meta))
    return 'Esa tecla sola es necesaria para escribir en el terminal';
  const nav = ['PageUp', 'PageDown', 'Home', 'End', 'Insert'].includes(c.key);
  if (!(c.ctrl || c.alt || c.meta) && !isFn(c.key) && !(c.shift && nav)) return 'Añade Ctrl, Alt o Cmd (las teclas normales se escriben en el terminal)';
  if (c.ctrl && !c.alt && !c.shift && ['C', 'X', 'V'].includes(c.key)) return 'Ctrl+C / Ctrl+X / Ctrl+V están reservados (interrumpir, cortar, pegar)';
  return null;
}

const P = (key) => combo(true, false, true, false, key);
const Z = (key) => combo(true, false, false, false, key);
export function defaultCombos(id) {
  const m = id.match(/^goto_tab_(\d)$/);
  if (m) return [combo(false, true, false, false, m[1])];
  const t = {
    new_tab: [P('T')], close_tab: [P('W')], next_tab: [Z('Tab')], prev_tab: [combo(true, false, true, false, 'Tab')],
    copy: [P('C'), Z('Insert')], paste: [P('V'), combo(false, false, true, false, 'Insert')], search: [P('F')], clear_history: [P('K')],
    scroll_page_up: [combo(false, false, true, false, 'PageUp')], scroll_page_down: [combo(false, false, true, false, 'PageDown')],
    scroll_top: [combo(false, false, true, false, 'Home')], scroll_bottom: [combo(false, false, true, false, 'End')],
    zoom_in: [Z('Equals'), Z('Plus')], zoom_out: [Z('Minus')], zoom_reset: [Z('0')], fullscreen: [combo(false, false, false, false, 'F11')],
    next_theme: [P('L')], prev_theme: [], palette: [P('P')], settings: [Z(',')], shortcuts_help: [combo(false, false, false, false, 'F1')],
  };
  return t[id] || [];
}

export const initialKeymap = () => Object.fromEntries(ACTIONS.map((a) => [a.id, defaultCombos(a.id)]));
export const isModified = (km, id) => JSON.stringify(km[id]) !== JSON.stringify(defaultCombos(id));
export const conflict = (km, c, except) => ACTIONS.find((a) => a.id !== except && km[a.id].some((x) => comboEq(x, c)))?.id ?? null;

/** Asigna una combinación; si otra acción la usaba se la quita. → { km, displaced } o { error }. */
export function assign(km, id, c) {
  const error = validate(c);
  if (error) return { error };
  const displaced = conflict(km, c, id);
  const next = { ...km, [id]: [c] };
  if (displaced) next[displaced] = km[displaced].filter((x) => !comboEq(x, c));
  return { km: next, displaced };
}

/** Sección [keys] de config.toml con solo lo modificado. */
export function toToml(km) {
  const lines = ACTIONS.filter((a) => isModified(km, a.id)).map((a) => `${a.id} = "${km[a.id].map(display).join(', ')}"`);
  return lines.length ? ['[keys]', ...lines].join('\n') : '# (sin cambios: se usan los atajos por defecto)';
}
