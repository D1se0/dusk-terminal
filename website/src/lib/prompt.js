// Port a JavaScript del motor de plantillas de prompt de Dusk (src/prompt.rs).
// Mantiene la misma sintaxis y las mismas reglas para que la vista previa de la web coincida con la app.
import { contrast, mix } from './color.js';

export const VAR_NAMES = ['user', 'host', 'cwd', 'cwd_base', 'git', 'status', 'time', 'time_s', 'date', 'symbol', 'ip', 'vpn', 'root'];
const DYNAMIC = new Set(['git', 'status', 'ip', 'vpn', 'root']);
export const COLOR_NAMES = ['accent', 'accent2', 'text', 'dim', 'ok', 'err', 'warn', 'info', 'magenta', 'cyan'];

/** Interpreta una plantilla → { segs, warnings }. Nunca lanza: los errores se reportan como avisos. */
export function parse(template) {
  const warnings = [];
  const stack = [];
  let cur = [];
  let text = '';
  const chars = [...template];
  const flush = () => {
    if (text) {
      cur.push({ t: 'text', v: text });
      text = '';
    }
  };
  let i = 0;
  while (i < chars.length) {
    const c = chars[i];
    if (c === '{' && chars[i + 1] === '{') {
      text += '{';
      i += 2;
    } else if (c === '}' && chars[i + 1] === '}') {
      text += '}';
      i += 2;
    } else if (c === '{') {
      const rel = chars.slice(i + 1).indexOf('}');
      if (rel < 0) {
        warnings.push('Falta «}» al final de un token');
        text += chars.slice(i).join('');
        break;
      }
      const tok = chars.slice(i + 1, i + 1 + rel).join('').trim();
      i += rel + 2;
      flush();
      if (tok === 'nl') cur.push({ t: 'nl' });
      else if (tok === 'bold') cur.push({ t: 'bold' });
      else if (tok === 'italic') cur.push({ t: 'italic' });
      else if (tok === 'reset') cur.push({ t: 'reset' });
      else if (tok === '/') {
        const top = stack.pop();
        if (top) {
          const body = cur;
          cur = top.outer;
          cur.push({ t: 'if', kind: top.kind, negate: top.negate, body });
        } else warnings.push('«{/}» sin bloque abierto');
      } else if (tok.startsWith('?')) {
        let name = tok.slice(1);
        let negate = false;
        if (name.startsWith('!')) {
          negate = true;
          name = name.slice(1);
        }
        if (VAR_NAMES.includes(name)) {
          stack.push({ kind: name, negate, outer: cur });
          cur = [];
        } else {
          warnings.push(`Condición desconocida: {${tok}}`);
          cur.push({ t: 'text', v: `{${tok}}` });
        }
      } else if (tok.startsWith('#')) {
        if (/^#[0-9a-fA-F]{6}$/.test(tok)) cur.push({ t: 'fg', c: { rgb: tok } });
        else {
          warnings.push(`Color inválido: {${tok}}`);
          cur.push({ t: 'text', v: `{${tok}}` });
        }
      } else if (COLOR_NAMES.includes(tok)) cur.push({ t: 'fg', c: { name: tok } });
      else if (VAR_NAMES.includes(tok)) cur.push({ t: 'var', k: tok });
      else {
        warnings.push(`Token desconocido: {${tok}}`);
        cur.push({ t: 'text', v: `{${tok}}` });
      }
    } else {
      text += c;
      i += 1;
    }
  }
  flush();
  while (stack.length) {
    warnings.push('Hay un bloque «{?…}» sin cerrar con «{/}»');
    const top = stack.pop();
    const body = cur;
    cur = top.outer;
    cur.push({ t: 'if', kind: top.kind, negate: top.negate, body });
  }
  return { segs: cur, warnings };
}

/** Color de un token según la paleta (idéntico a `resolve_color` de la app). */
export function resolveColor(c, th) {
  if (c.rgb) return c.rgb;
  switch (c.name) {
    case 'accent': return th.accent;
    case 'accent2': return th.accent2;
    case 'dim': return th.ansi[8];
    case 'ok': return th.ansi[2];
    case 'err': return th.ansi[1];
    case 'warn': return th.ansi[3];
    case 'info': return th.ansi[4];
    case 'magenta': return th.ansi[5];
    case 'cyan': return th.ansi[6];
    default: return th.fg;
  }
}

export const defaultSample = () => ({
  user: 'operador', host: 'lab-01', cwd: '~/proyectos/auditoria', cwd_base: 'auditoria',
  git: 'main', status: null, ip: '192.168.1.24', vpn: '10.10.14.7', root: false,
});

function value(k, s) {
  switch (k) {
    case 'user': return s.user;
    case 'host': return s.host;
    case 'cwd': return s.cwd;
    case 'cwd_base': return s.cwd_base;
    case 'git': return s.git || null;
    case 'status': return s.status && s.status !== 0 ? String(s.status) : null;
    case 'time': return '14:32';
    case 'time_s': return '14:32:07';
    case 'date': return '2026-12-17';
    case 'symbol': return s.root ? '#' : '$';
    case 'ip': return s.ip || null;
    case 'vpn': return s.vpn || null;
    case 'root': return s.root ? 'root' : null;
    default: return null;
  }
}

/** Renderiza con valores de ejemplo → líneas de tramos { text, color, bold, italic }. */
export function preview(segs, th, sample = defaultSample()) {
  const st = { color: th.fg, bold: false, italic: false, lines: [[]] };
  const go = (list) => {
    for (const s of list) {
      if (s.t === 'text') push(s.v);
      else if (s.t === 'var') {
        const v = value(s.k, sample);
        if (v != null) push(v);
      } else if (s.t === 'if') {
        const present = value(s.kind, sample) != null;
        if (present !== s.negate) go(s.body);
      } else if (s.t === 'nl') st.lines.push([]);
      else if (s.t === 'fg') st.color = resolveColor(s.c, th);
      else if (s.t === 'bold') st.bold = true;
      else if (s.t === 'italic') st.italic = true;
      else if (s.t === 'reset') Object.assign(st, { color: th.fg, bold: false, italic: false });
    }
  };
  const push = (text) => {
    if (text) st.lines[st.lines.length - 1].push({ text, color: st.color, bold: st.bold, italic: st.italic });
  };
  go(segs);
  return st.lines;
}

export { contrast, mix };
