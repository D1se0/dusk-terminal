import { flushSync } from 'react-dom';
import { mix } from './color.js';
import { prefersReduced } from '../hooks.js';

/** Publica la paleta como variables CSS (--bg, --accent, --a0…--a15, derivadas…). */
export function applyThemeVars(t) {
  const r = document.documentElement.style;
  const set = (k, v) => r.setProperty(k, v);
  set('--bg', t.bg);
  set('--surface', t.surface);
  set('--fg', t.fg);
  set('--accent', t.accent);
  set('--accent2', t.accent2);
  set('--cursor', t.cursor);
  set('--sel', t.selection);
  set('--dim', t.ansi[8]);
  set('--muted', mix(t.fg, t.bg, 0.45));
  set('--line', mix(t.fg, t.bg, 0.86));
  set('--line2', mix(t.fg, t.bg, 0.74));
  set('--raise', mix(t.surface, t.fg, 0.05));
  t.ansi.forEach((c, i) => set(`--a${i}`, c));
  set('color-scheme', t.light ? 'light' : 'dark');
  document.querySelector('meta[name=theme-color]')?.setAttribute('content', t.bg);
}

/**
 * Cambia de paleta con una «marea» circular que nace en el punto de clic
 * (View Transitions API). Sin soporte o con movimiento reducido, cambia al instante.
 */
export function switchTheme(next, setTheme, origin) {
  const apply = () => {
    flushSync(() => setTheme(next));
    applyThemeVars(next);
  };
  if (!document.startViewTransition || prefersReduced()) {
    apply();
    return;
  }
  const x = origin?.x ?? window.innerWidth / 2;
  const y = origin?.y ?? window.innerHeight / 2;
  const radius = Math.hypot(Math.max(x, window.innerWidth - x), Math.max(y, window.innerHeight - y));
  const t = document.startViewTransition(apply);
  t.ready
    .then(() => {
      document.documentElement.animate(
        { clipPath: [`circle(0px at ${x}px ${y}px)`, `circle(${radius}px at ${x}px ${y}px)`] },
        { duration: 760, easing: 'cubic-bezier(.65,0,.2,1)', pseudoElement: '::view-transition-new(root)' },
      );
    })
    .catch(() => {});
}
