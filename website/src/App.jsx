import { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import { Ctx } from './ctx.js';
import generated from './data/generated.json';
import { applyThemeVars, switchTheme } from './lib/theme.js';
import { ACTIONS, initialKeymap, comboFromEvent, comboEq, display } from './lib/keys.js';
import { useActiveSection, useMouseGlow, useScrollProgress } from './hooks.js';
import Hero from './components/Hero.jsx';
import Sky from './components/Sky.jsx';
import { ShortcutMarquee, Features, Anatomy, Palettes, Architecture, Install, Testing, Faq } from './components/Sections.jsx';
import PromptLab from './components/PromptLab.jsx';
import KeysLab, { CheatSheet } from './components/KeysLab.jsx';
import ConfigLab from './components/ConfigLab.jsx';
import Roadmap from './components/Roadmap.jsx';
import Footer from './components/Footer.jsx';

const NAV = [
  ['inicio', '00', 'Inicio'], ['que-es', '01', 'Qué es'], ['anatomia', '02', 'Anatomía'], ['paletas', '03', 'Paletas'], ['arquitectura', '04', 'Por dentro'],
  ['laboratorio-prompt', '05', 'Prompt'], ['laboratorio-atajos', '06', 'Atajos'], ['configuracion', '07', 'Config'], ['instalacion', '08', 'Instalar'],
  ['pruebas', '09', 'Pruebas'], ['roadmap', '10', 'Roadmap'], ['faq', '11', 'FAQ'],
];
const IDS = NAV.map((n) => n[0]);

const saved = (k, d) => { try { return JSON.parse(localStorage.getItem(k)) ?? d; } catch { return d; } };

export default function App() {
  const initialTheme = useMemo(() => generated.themes.find((t) => t.name === saved('dusk-theme', 'Claude Ash')) || generated.themes[0], []);
  const [theme, setTheme] = useState(initialTheme);
  const [km, setKm] = useState(initialKeymap);
  const [promptTpl, setPromptTpl] = useState(generated.presets[0].template);
  const [fontSize, setFontSize] = useState(14);
  const [help, setHelp] = useState(false);
  const [toast, setToast] = useState(null);
  const toastT = useRef(0);

  useScrollProgress();
  useMouseGlow();
  const active = useActiveSection(IDS);

  useEffect(() => { applyThemeVars(theme); }, []); // eslint-disable-line react-hooks/exhaustive-deps

  const say = useCallback((t) => {
    setToast(t);
    clearTimeout(toastT.current);
    toastT.current = setTimeout(() => setToast(null), 2200);
  }, []);

  const setThemeTide = useCallback((t, e) => {
    localStorage.setItem('dusk-theme', JSON.stringify(t.name));
    switchTheme(t, setTheme, e ? { x: e.clientX, y: e.clientY } : undefined);
  }, []);

  // Atajos «reales» sobre la web: lo que configures en el laboratorio se puede probar aquí.
  const kmRef = useRef(km); kmRef.current = km;
  const themeRef = useRef(theme); themeRef.current = theme;
  useEffect(() => {
    const on = (e) => {
      if (e.defaultPrevented || ['INPUT', 'TEXTAREA', 'SELECT'].includes(e.target.tagName)) return;
      const c = comboFromEvent(e);
      const id = ACTIONS.find((a) => kmRef.current[a.id].some((x) => comboEq(x, c)))?.id;
      if (!id) return;
      const idx = generated.themes.findIndex((t) => t.name === themeRef.current.name);
      const n = generated.themes.length;
      const handled = {
        shortcuts_help: () => setHelp((v) => !v),
        next_theme: () => setThemeTide(generated.themes[(idx + 1) % n]),
        prev_theme: () => setThemeTide(generated.themes[(idx + n - 1) % n]),
        zoom_in: () => setFontSize((v) => Math.min(24, v + 1)),
        zoom_out: () => setFontSize((v) => Math.max(10, v - 1)),
        zoom_reset: () => setFontSize(14),
      }[id];
      e.preventDefault();
      if (handled) { handled(); say(`${display(c)} → ${ACTIONS.find((a) => a.id === id).label}`); }
      else say(`${display(c)} → «${ACTIONS.find((a) => a.id === id).label}» (en la app ejecuta esta acción)`);
    };
    window.addEventListener('keydown', on);
    return () => window.removeEventListener('keydown', on);
  }, [say, setThemeTide]);

  const ctx = useMemo(() => ({ theme, setThemeTide, km, setKm, promptTpl, setPromptTpl, fontSize, cursorShape: 'block', openHelp: () => setHelp(true), toast: say }), [theme, setThemeTide, km, promptTpl, fontSize, say]);

  // Posición del cursor del rail.
  const railRef = useRef(null);
  useEffect(() => {
    const el = railRef.current?.querySelector('a.on');
    if (el) railRef.current.style.setProperty('--cy', `${el.offsetTop + (el.offsetHeight - 16) / 2}px`);
  }, [active]);

  return (
    <Ctx.Provider value={ctx}>
      <div className="bg-layer" aria-hidden="true">
        <div className="gridlines" />
        <div className="sun" />
        <div className="spot" />
        <Sky />
        <div className="grain" />
      </div>
      <div className="progress" aria-hidden="true"><i /></div>
      <nav className="rail" ref={railRef} aria-label="Secciones">
        <i className="caret" />
        {NAV.map(([id, n, l]) => (
          <a key={id} href={`#${id}`} className={active === id ? 'on' : ''}><span className="n">{n}</span><span className="l">{l}</span></a>
        ))}
      </nav>
      <div className="app">
        <main>
          <Hero />
          <ShortcutMarquee />
          <Features />
          <Anatomy />
          <Palettes />
          <Architecture />
          <PromptLab />
          <KeysLab />
          <ConfigLab />
          <Install />
          <Testing />
          <Roadmap />
          <Faq />
          <Footer />
        </main>
      </div>
      <div className="dock" role="toolbar" aria-label="Cambiar paleta de la web">
        <span className="lbl">paleta</span>
        {generated.themes.map((t) => (
          <button key={t.name} className={`sw ${t.name === theme.name ? 'on' : ''}`} style={{ '--c1': t.bg, '--c2': t.accent }} onClick={(e) => setThemeTide(t, e)} aria-label={`Paleta ${t.name}`} aria-pressed={t.name === theme.name}>
            <span className="tip">{t.name}</span>
          </button>
        ))}
      </div>
      {toast && <div className="toast" role="status">{toast}</div>}
      {help && <CheatSheet onClose={() => setHelp(false)} />}
    </Ctx.Provider>
  );
}
