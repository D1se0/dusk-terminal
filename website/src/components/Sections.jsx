import { useEffect, useMemo, useRef, useState } from 'react';
import { useApp } from '../ctx.js';
import { Section, Reveal, Win, Spans, CodeBlock, Tabs, Accordion } from './Common.jsx';
import { useInView, useCountUp } from '../hooks.js';
import { switchTheme } from '../lib/theme.js';
import { contrast } from '../lib/color.js';
import { parse, preview, defaultSample } from '../lib/prompt.js';
import { display } from '../lib/keys.js';
import { FEATURES, ANATOMY, MODULES, TESTS, STATS, FAQ, INSTALL, CLI, PATHS, SHELLS, FIXED } from '../data/content.jsx';
import generated from '../data/generated.json';

/* ---------------------------------------------------------------- Marquee */
export function ShortcutMarquee() {
  const { km } = useApp();
  const items = ['new_tab', 'close_tab', 'palette', 'search', 'copy', 'paste', 'zoom_in', 'zoom_out', 'fullscreen', 'next_theme', 'settings', 'shortcuts_help', 'scroll_page_up', 'clear_history'];
  const label = (id) => generated.actions.find((a) => a.id === id)?.label;
  const row = items.map((id) => (
    <span key={id}>
      <kbd>{km[id][0] ? display(km[id][0]) : '—'}</kbd> {label(id)}
    </span>
  ));
  return (
    <div className="marquee" aria-hidden="true">
      <div className="track">{row}{row}</div>
    </div>
  );
}

/* ---------------------------------------------------------------- Qué es */
const Icon = ({ d }) => (
  <svg className="ico" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.6" strokeLinecap="round" strokeLinejoin="round">
    <path d={d} />
  </svg>
);

export function Features() {
  return (
    <Section id="que-es" num="01" kicker="Qué es Dusk" title="Una terminal *sobria*, rápida y tuya." lead={<>Dusk es un emulador de terminal escrito <b>100 % en Rust</b> para Linux, Windows y macOS. Nace de una idea sencilla: quien pasa ocho horas delante de una consola merece colores que no cansen, un prompt a su gusto y atajos que pueda cambiar. Aquí tienes todo lo que incluye.</>}>
      <div className="grid3">
        {FEATURES.map((f, i) => (
          <Reveal key={f.t} d={(i % 3) * 90} className="card">
            <span className="tag">{f.tag}</span>
            <Icon d={f.i} />
            <h4>{f.t}</h4>
            <p>{f.p}</p>
          </Reveal>
        ))}
      </div>
    </Section>
  );
}

/* ---------------------------------------------------------------- Anatomía */
export function Anatomy() {
  const { theme, promptTpl } = useApp();
  const [on, setOn] = useState('term');
  const segs = useMemo(() => parse(promptTpl).segs, [promptTpl]);
  const lines = preview(segs, theme, { ...defaultSample(), user: 'kali', host: 'lab', cwd: '~/redes', git: 'main' });
  return (
    <Section id="anatomia" num="02" kicker="Anatomía" title="Cada pieza, *explicada*." lead="Pasa el ratón por la lista (o por la ventana) para iluminar cada zona. Es una maqueta fiel de la interfaz real y cambia con la paleta que elijas.">
      <div className="anat">
        <Reveal>
          <Win overlay={<>
            {ANATOMY.map((h, i) => (
              <div key={h.id} className={`hs ${on === h.id ? 'on' : ''}`} style={h.box} onMouseEnter={() => setOn(h.id)} onClick={() => setOn(h.id)}>
                <b>{i + 1}</b>
              </div>
            ))}
</>} tabs={[{ t: 'kali@lab: ~/redes', on: true }, { t: 'htop' }]} bodyStyle={{ height: 300 }} status={`${theme.name} · 15pt · Ctrl+Shift+P`}>
            <div style={{ width: '56%' }}>
              {lines.map((l, i) => (
                <div className="tl" key={i}><Spans spans={l} />{i === lines.length - 1 && <span className="c-dim">ip -br a</span>}</div>
              ))}
              <div className="tl"><span className="c-ok">lo</span>      UNKNOWN  127.0.0.1/8</div>
              <div className="tl"><span className="c-ok">eth0</span>    UP       192.168.1.24/24</div>
              <div className="tl"><span className="c-warn">tun0</span>    UP       10.10.14.7/23</div>
              <div className="tl">&nbsp;</div>
              {lines.map((l, i) => (
                <div className="tl" key={'b' + i}><Spans spans={l} />{i === lines.length - 1 && <span className="cur still" style={{ position: 'relative', display: 'inline-block', verticalAlign: 'text-bottom', animation: 'cblink 1.06s steps(1) infinite' }} />}</div>
              ))}
            </div>
            <div className="panel">
              <div className="tabs"><span className="on">Apariencia</span><span>Prompt</span><span>Atajos</span></div>
              <div className="c-dim" style={{ fontSize: 10, letterSpacing: '.12em' }}>PALETAS</div>
              <div className="sw">{[theme.accent, theme.accent2, ...theme.ansi.slice(1, 7)].map((c, i) => <i key={i} style={{ background: c }} />)}</div>
              <div className="row"><span>Tamaño de fuente</span><span className="c-acc">15.0</span></div>
              <div className="row"><span>Interlineado</span><span className="c-acc">1.15</span></div>
              <div className="row"><span>Luz ambiental</span><span className="c-acc">0.5</span></div>
              <div className="row"><span>Cursor</span><span className="c-acc">bloque</span></div>
            </div>
          </Win>
        </Reveal>
        <Reveal d={120}>
          <ol>
            {ANATOMY.map((h) => (
              <li key={h.id} className={on === h.id ? 'on' : ''} onMouseEnter={() => setOn(h.id)} onClick={() => setOn(h.id)}>
                <div>
                  <h4>{h.t}</h4>
                  <p>{h.p}</p>
                </div>
              </li>
            ))}
          </ol>
        </Reveal>
      </div>
    </Section>
  );
}

/* ---------------------------------------------------------------- Paletas */
function toml(t) {
  const q = (c) => `"${c}"`;
  return `name = "${t.name}"\nlight = ${t.light}\nbackground = ${q(t.bg)}\nforeground = ${q(t.fg)}\ncursor = ${q(t.cursor)}\nselection = ${q(t.selection)}\naccent = ${q(t.accent)}\naccent2 = ${q(t.accent2)}\nsurface = ${q(t.surface)}\nansi = [\n  ${t.ansi.slice(0, 8).map(q).join(', ')},\n  ${t.ansi.slice(8).map(q).join(', ')},\n]`;
}

function ContrastLab() {
  const { theme: t } = useApp();
  const [ref, seen] = useInView({ threshold: 0.2 });
  const rows = [
    ['Texto / fondo', t.fg, 7],
    ['Rojo', t.ansi[1], t.light ? 3.4 : 4.5],
    ['Verde', t.ansi[2], t.light ? 3.4 : 4.5],
    ['Amarillo', t.ansi[3], t.light ? 3.4 : 4.5],
    ['Azul', t.ansi[4], t.light ? 3.4 : 4.5],
    ['Magenta', t.ansi[5], t.light ? 3.4 : 4.5],
    ['Cian', t.ansi[6], t.light ? 3.4 : 4.5],
    ['Acento', t.accent, 3],
    ['Negro brillante', t.ansi[8], 2.8],
  ];
  const max = 16;
  return (
    <div ref={ref} className={seen ? 'in' : ''}>
      <div className="bars">
        {rows.map(([n, c, min], i) => {
          const v = contrast(c, t.bg);
          return (
            <div className="bar-row" key={n}>
              <span><i style={{ display: 'inline-block', width: 10, height: 10, borderRadius: 3, background: c, marginRight: 8 }} />{n}</span>
              <div className="track">
                <div className="fill" style={{ '--w': Math.min(100, (v / max) * 100), '--c': c, '--d': `${i * 70}ms` }} />
                <i className="mark" style={{ left: `${(min / max) * 100}%` }} title={`mínimo del test: ${min}`} />
              </div>
              <span className="v"><b>{v.toFixed(1)}</b>:1<em>{v >= min ? '✓' : '✗'}</em></span>
            </div>
          );
        })}
      </div>
      <div className="legend"><span>│ línea = mínimo exigido por el test de Dusk</span><span>WCAG: 4.5 = AA · 7 = AAA</span></div>
    </div>
  );
}

export function Palettes() {
  const { theme, setThemeTide } = useApp();
  return (
    <Section id="paletas" num="03" kicker="Paletas" title="Nueve paletas, un solo *acento*." lead={<>Cada paleta define fondo, texto, cursor, selección, <b>dos acentos</b>, superficie y los 16 colores ANSI. Todas pasan un test de contraste. Haz clic en una: toda la web cambia con una marea de color que nace donde pulsas.</>}>
      <div className="pal-grid">
        {generated.themes.map((t, i) => (
          <Reveal key={t.name} d={(i % 3) * 80}>
            <button className={`pal ${t.name === theme.name ? 'on' : ''}`} style={{ '--pbg': t.bg, '--pfg': t.fg, '--pacc': t.accent, width: '100%' }} onClick={(e) => setThemeTide(t, e)} aria-label={`Usar paleta ${t.name}`}>
              <div className="top"><b>{t.name}</b><small>{t.light ? 'CLARA' : 'OSCURA'}</small></div>
              <div className="lines">
                <div><span style={{ color: t.accent, fontWeight: 700 }}>kali</span><span style={{ color: t.ansi[8] }}>@</span>lab <span style={{ color: t.accent2 }}>~/redes</span></div>
                <div><span style={{ color: t.accent }}>$</span> ls <span style={{ color: t.ansi[4] }}>docs/</span> <span style={{ color: t.ansi[2] }}>scan.sh</span> <span style={{ color: t.ansi[1] }}>error.log</span></div>
              </div>
              <div className="strip">{t.ansi.map((c, k) => <i key={k} style={{ background: c, '--i': k }} />)}</div>
              <div className="acc"><i style={{ background: t.accent }} /><i style={{ background: t.accent2 }} /></div>
            </button>
          </Reveal>
        ))}
      </div>

      <div className="grid2" style={{ marginTop: 70, alignItems: 'start' }}>
        <div>
          <h3 className="h3">Laboratorio de <em>contraste</em></h3>
          <p className="muted">Estas barras se calculan en vivo con la misma fórmula WCAG que usa el test de Dusk para la paleta <b style={{ color: 'var(--fg)' }}>{theme.name}</b>. Si una paleta no cumple, el test de compilación falla: por eso ninguna cansa.</p>
          <ContrastLab />
        </div>
        <div>
          <h3 className="h3">Tu paleta, en <em>TOML</em></h3>
          <p className="muted">Las paletas propias son archivos TOML en <code>themes/</code>. El editor de Ajustes los crea con vista previa en vivo; también puedes escribirlos o compartirlos a mano. Esta es la paleta activa:</p>
          <CodeBlock title={`themes/${theme.name.toLowerCase().replace(/\s+/g, '-')}.toml`} code={toml(theme)} />
          <div className="sub" style={{ marginTop: 28 }}>Los 16 colores ANSI</div>
          <div style={{ display: 'grid', gridTemplateColumns: 'repeat(8, 1fr)', gap: 6 }}>
            {theme.ansi.map((c, i) => (
              <div key={i} title={c} style={{ aspectRatio: '1.4', background: c, borderRadius: 6, border: '1px solid var(--line2)', display: 'grid', placeItems: 'end start', padding: 4, font: '10px var(--mono)', color: contrast(c, '#000000') > 5 ? '#000a' : '#fffa' }}>{i}</div>
            ))}
          </div>
        </div>
      </div>
    </Section>
  );
}

/* ---------------------------------------------------------------- Arquitectura */
const NODES = {
  shell: { x: 20, y: 30, w: 170, h: 62, t: 'Shell', s: 'bash · zsh · fish · pwsh · cmd', d: 'El programa que escribe y lee del terminal. Dusk lo lanza con un rcfile/ZDOTDIR/comando temporal para inyectar el prompt sin tocar tus archivos.' },
  pty: { x: 20, y: 150, w: 170, h: 62, t: 'PTY / ConPTY', s: 'pseudo-terminal del SO', d: 'Unix: pty clásico. Windows: ConPTY (Windows 10 1809+). Es el puente de bytes entre el shell y Dusk.' },
  term: { x: 250, y: 150, w: 190, h: 62, t: 'alacritty_terminal', s: 'Term + EventLoop (hilo)', d: 'Interpreta secuencias de escape (CSI, OSC, SGR), mantiene la rejilla, el historial, la selección y los modos (ratón, pantalla alterna).' },
  sess: { x: 250, y: 30, w: 190, h: 62, t: 'Session', s: 'session.rs · input.rs', d: 'Une todo: abre el PTY con la configuración, recibe eventos (título, campana, salida) y traduce teclas y ratón a bytes.' },
  app: { x: 500, y: 30, w: 170, h: 62, t: 'App / UI', s: 'egui · ui.rs · settings.rs', d: 'Pestañas, paleta de comandos, búsqueda, ajustes, atajos (Keymap) y chuleta F1. Decide qué acción ejecuta cada pulsación.' },
  rend: { x: 500, y: 150, w: 170, h: 62, t: 'Render', s: 'render.rs · boxdraw.rs', d: 'Convierte la rejilla en formas: fondo de celdas, texto, cajas geométricas, cursor animado y resaltados. Resuelve los colores contra la paleta.' },
  gl: { x: 500, y: 270, w: 170, h: 62, t: 'OpenGL (glow)', s: 'eframe · winit', d: 'Ventana nativa y dibujo acelerado (o por software). Sin wgpu: arranca en cualquier equipo.' },
  cfg: { x: 250, y: 270, w: 190, h: 62, t: 'Configuración', s: 'config.toml · themes · prompts', d: 'Todo en archivos TOML legibles. Lectura tolerante: lo inválido se ignora sin perder el resto.' },
};
const EDGES = [
  ['shell', 'pty', 'M105 92V150'], ['pty', 'term', 'M190 181H250'], ['term', 'sess', 'M345 150V92'], ['sess', 'app', 'M440 61H500'],
  ['app', 'rend', 'M585 92V150'], ['rend', 'gl', 'M585 212V270'], ['cfg', 'app', 'M440 301H470Q480 301 480 291V120Q480 110 490 110H500'],
];

export function Architecture() {
  const [sel, setSel] = useState('term');
  const mod = MODULES.filter((m) => ({ shell: ['session'], pty: ['session'], term: ['session'], sess: ['session'], app: ['ui', 'keys', 'prompt'], rend: ['render'], gl: ['ui', 'render'], cfg: ['cfg'] }[sel] || []).includes(m.n));
  return (
    <Section id="arquitectura" num="04" kicker="Por dentro" title="Cómo viaja *cada tecla*." lead="De la pulsación al píxel: el flujo completo de Dusk. Los puntos animados son bytes viajando entre el shell y la pantalla. Haz clic en un bloque para ver qué hace y qué archivos lo implementan.">
      <div className="arch">
        <Reveal>
          <svg viewBox="0 0 700 350" role="img" aria-label="Diagrama de arquitectura de Dusk">
            {EDGES.map(([a, b, d], i) => (
              <g key={i}>
                <path className="edge" d={d} />
                <path className="flow" d={d} style={{ animationDuration: `${1 + (i % 3) * 0.35}s` }} />
                <circle className="pkt" r="3.4">
                  <animateMotion dur={`${2.2 + i * 0.35}s`} repeatCount="indefinite" path={d} begin={`${i * 0.3}s`} />
                </circle>
              </g>
            ))}
            {Object.entries(NODES).map(([id, n]) => (
              <g key={id} className={`node ${sel === id ? 'on' : ''}`} onClick={() => setSel(id)} onMouseEnter={() => setSel(id)} tabIndex={0} onKeyDown={(e) => e.key === 'Enter' && setSel(id)}>
                <rect x={n.x} y={n.y} width={n.w} height={n.h} rx="10" />
                <text x={n.x + 14} y={n.y + 27}>{n.t}</text>
                <text className="sm" x={n.x + 14} y={n.y + 46}>{n.s}</text>
              </g>
            ))}
          </svg>
          <p className="muted" style={{ marginTop: 18, minHeight: 96 }}><b style={{ color: 'var(--accent)' }}>{NODES[sel].t}.</b> {NODES[sel].d}</p>
        </Reveal>
        <Reveal d={100}>
          <div className="sub">Módulos de src/</div>
          <div className="mods">
            {MODULES.map((m) => (
              <div key={m.f} className={`mod ${mod.includes(m) ? 'on' : ''}`}>
                <code>{m.f}</code>
                <p>{m.p}</p>
              </div>
            ))}
          </div>
        </Reveal>
      </div>
    </Section>
  );
}

/* ---------------------------------------------------------------- Shells + Prompt (en PromptLab.jsx) */
export function ShellGrid() {
  return (
    <div className="shells">
      {SHELLS.map((s, i) => (
        <Reveal key={s.n} d={i * 70} className="card">
          <span className="pill">{s.m}</span>
          <h4>{s.n}</h4>
          <p>{s.p}</p>
        </Reveal>
      ))}
    </div>
  );
}

/* ---------------------------------------------------------------- Instalación */
export function Install() {
  const [os, setOs] = useState('linux');
  const d = INSTALL[os];
  return (
    <Section id="instalacion" num="08" kicker="Instalación y uso" title="De cero a *terminal* en un minuto." lead="Compila desde el código fuente en cualquier sistema. Cuando haya binarios publicados los encontrarás en Releases.">
      <div className="grid2" style={{ alignItems: 'start' }}>
        <div>
          <Tabs items={[{ id: 'linux', label: 'Linux' }, { id: 'windows', label: 'Windows' }, { id: 'macos', label: 'macOS' }]} value={os} onChange={setOs} />
          <div key={os} className="fadein">
            <p className="muted">{d.req}</p>
            <div className="steps">
              {d.steps.map(([t, c]) => (
                <div key={t}>
                  <p style={{ marginBottom: 8 }}>{t}</p>
                  <CodeBlock code={c} lang="shell" />
                </div>
              ))}
            </div>
          </div>
        </div>
        <div className="stack">
          <div>
            <div className="sub">Opciones de línea de comandos</div>
            <div className="tbl-wrap"><table className="tbl"><tbody>{CLI.map((c) => <tr key={c.o}><td>{c.o}</td><td>{c.p}</td></tr>)}</tbody></table></div>
          </div>
          <div>
            <div className="sub">Dónde se guarda todo</div>
            <div className="tbl-wrap"><table className="tbl"><tbody>{PATHS.map((c) => <tr key={c.os}><td>{c.os}</td><td><code>{c.v}</code></td></tr>)}</tbody></table></div>
            <p className="muted" style={{ marginTop: 14, fontSize: 15 }}>Dentro: <code>config.toml</code>, <code>themes/*.toml</code> y <code>prompts/*.toml</code>. La variable <code>DUSK_CONFIG_DIR</code> cambia la carpeta (útil para pruebas o instalaciones portátiles). Dusk anuncia <code>TERM=xterm-256color</code>, <code>COLORTERM=truecolor</code> y <code>TERM_PROGRAM=Dusk</code>.</p>
          </div>
        </div>
      </div>
    </Section>
  );
}

/* ---------------------------------------------------------------- Pruebas */
function Num({ to, label }) {
  const [ref, seen] = useInView();
  const v = useCountUp(to, seen, 1600);
  return (
    <div className="num" ref={ref}><b>{v}</b><span>{label}</span></div>
  );
}

export function Testing() {
  const items = TESTS.map((t) => ({ q: t.q, a: t.a }));
  return (
    <Section id="pruebas" num="09" kicker="Calidad" title="Probada *de verdad*, no solo compilada." lead="Cada afirmación de esta web está respaldada por pruebas automáticas o manuales. Y lo que no está verificado, se dice.">
      <div className="nums">
        <Num to={STATS.tests} label="tests automáticos" />
        <Num to={STATS.visual} label="comprobaciones visuales" />
        <Num to={3} label="shells reales en PTY" />
        <Num to={3} label="sistemas en CI" />
      </div>
      <Accordion items={items} />
    </Section>
  );
}

export function Faq() {
  return (
    <Section id="faq" num="11" kicker="Preguntas frecuentes" title="Lo que *todos* preguntan." lead="Respuestas cortas y sinceras.">
      <Accordion items={FAQ.map((f) => ({ q: f.q, a: f.a }))} />
    </Section>
  );
}

export { FIXED };
