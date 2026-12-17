import { useEffect, useLayoutEffect, useMemo, useRef, useState } from 'react';
import { useApp } from '../ctx.js';
import { Section, Reveal, Win, CodeBlock } from './Common.jsx';
import { CONFIG_REF } from '../data/content.jsx';
import { parse, preview, defaultSample } from '../lib/prompt.js';
import { Spans } from './Common.jsx';

const DEF = { font_size: 15, line_height: 1.15, padding: 10, cursor_shape: 'block', cursor_blink: true, smooth_cursor: true, glow: true, glow_strength: 0.5, scrollback: 10000, bold_is_bright: false, copy_on_select: false, opacity: 1, transparent: false };

function MiniType({ cfg }) {
  const text = 'ssh admin@router.lan';
  const [n, setN] = useState(0);
  const markRef = useRef(null);
  const curRef = useRef(null);
  const bodyRef = useRef(null);
  useEffect(() => {
    const id = setInterval(() => setN((v) => (v >= text.length + 14 ? 0 : v + 1)), 140);
    return () => clearInterval(id);
  }, []);
  const shown = text.slice(0, Math.min(n, text.length));
  useLayoutEffect(() => {
    const b = bodyRef.current.getBoundingClientRect();
    const m = markRef.current.getBoundingClientRect();
    curRef.current.style.transform = `translate(${m.left - b.left}px, ${m.top - b.top}px)`;
  });
  return (
    <div ref={bodyRef} style={{ position: 'relative' }}>
      <span className="c-acc">$</span> {shown}<span ref={markRef} />
      <span ref={curRef} className={`cur ${cfg.cursor_shape === 'beam' ? 'beam' : cfg.cursor_shape === 'underline' ? 'under' : ''}`}
        style={{ top: 0, left: 0, transition: cfg.smooth_cursor ? undefined : 'none', animationPlayState: cfg.cursor_blink ? 'running' : 'paused', animation: cfg.cursor_blink ? undefined : 'none', height: `${cfg.line_height}em`, marginTop: `${(1.5 - cfg.line_height) * 0.4}em` }} />
    </div>
  );
}

function Slider({ label, k, min, max, step, cfg, set, hint }) {
  return (
    <div className="ctl">
      <label htmlFor={`c-${k}`}>{label}</label>
      <span className="val">{Number(cfg[k]).toFixed(step < 1 ? (step < 0.1 ? 2 : 1) : 0)}</span>
      <input id={`c-${k}`} type="range" min={min} max={max} step={step} value={cfg[k]} onChange={(e) => set({ ...cfg, [k]: Number(e.target.value) })} style={{ gridColumn: '1 / -1' }} />
      {hint && <small>{hint}</small>}
    </div>
  );
}
function Toggle({ label, k, cfg, set, hint }) {
  return (
    <div className="ctl">
      <label htmlFor={`c-${k}`}>{label}</label>
      <input id={`c-${k}`} type="checkbox" checked={cfg[k]} onChange={(e) => set({ ...cfg, [k]: e.target.checked })} />
      {hint && <small>{hint}</small>}
    </div>
  );
}

export default function ConfigLab() {
  const { theme, promptTpl } = useApp();
  const [cfg, set] = useState(DEF);
  const [q, setQ] = useState('');
  const out = useMemo(() => {
    const lines = Object.keys(DEF).filter((k) => cfg[k] !== DEF[k]).map((k) => `${k} = ${typeof cfg[k] === 'string' ? `"${cfg[k]}"` : cfg[k]}`);
    return [`theme = "${theme.name}"`, ...lines].join('\n');
  }, [cfg, theme]);
  const lines = preview(parse(promptTpl).segs, theme, { ...defaultSample(), cwd: '~', git: null, vpn: null });
  const rows = CONFIG_REF.filter((r) => !q || (r.k + r.p + r.r).toLowerCase().includes(q.toLowerCase()));

  return (
    <Section id="configuracion" num="07" kicker="Configuración" title="Todo en *un archivo* legible." lead={<>Dusk guarda su configuración en <code>config.toml</code>. Se actualiza sola desde Ajustes y puedes editarla a mano: lo inválido se ignora clave a clave y los números se limitan a rangos seguros. Mueve los controles para ver el efecto y el TOML resultante.</>}>
      <div className="cfg">
        <Reveal>
          <Slider label="Tamaño de fuente" k="font_size" min={8} max={40} step={0.5} cfg={cfg} set={set} hint="font_size · 8 – 40" />
          <Slider label="Interlineado" k="line_height" min={1} max={1.8} step={0.05} cfg={cfg} set={set} hint="line_height · 1.0 – 2.0" />
          <Slider label="Margen interior" k="padding" min={0} max={40} step={1} cfg={cfg} set={set} hint="padding · 0 – 48" />
          <Slider label="Luz ambiental" k="glow_strength" min={0} max={1} step={0.05} cfg={cfg} set={set} hint="glow_strength · 0 – 1" />
          <div className="ctl">
            <span>Forma del cursor</span>
            <span className="seg">
              {[['block', 'bloque'], ['beam', 'barra'], ['underline', 'subrayado']].map(([v, l]) => <button key={v} className={cfg.cursor_shape === v ? 'on' : ''} onClick={() => set({ ...cfg, cursor_shape: v })}>{l}</button>)}
            </span>
            <small>cursor_shape</small>
          </div>
          <Toggle label="Parpadeo del cursor" k="cursor_blink" cfg={cfg} set={set} hint="cursor_blink" />
          <Toggle label="Animación suave del cursor" k="smooth_cursor" cfg={cfg} set={set} hint="smooth_cursor · observa cómo se desliza (o salta)" />
          <Toggle label="Luz ambiental" k="glow" cfg={cfg} set={set} hint="glow" />
          <Toggle label="Negrita con colores brillantes" k="bold_is_bright" cfg={cfg} set={set} hint="bold_is_bright" />
          <Toggle label="Copiar al seleccionar" k="copy_on_select" cfg={cfg} set={set} hint="copy_on_select" />
        </Reveal>
        <Reveal d={100}>
          <div style={{ position: 'sticky', top: 90 }}>
            <Win className="preview-win" tabs={[{ t: 'vista previa', on: true }]} fontSize={`${cfg.font_size * 0.86}px`} bodyStyle={{ padding: cfg.padding, lineHeight: cfg.line_height, minHeight: 190, '--gl': cfg.glow ? cfg.glow_strength : 0 }} status={`${theme.name} · ${cfg.font_size}pt`}>
              {lines.map((l, i) => <div className="tl" key={i} style={{ lineHeight: cfg.line_height }}><Spans spans={l} /></div>)}
              <MiniType cfg={cfg} />
            </Win>
            <div style={{ height: 16 }} />
            <CodeBlock title="config.toml" code={out} />
          </div>
        </Reveal>
      </div>

      <div style={{ marginTop: 80 }}>
        <h3 className="h3">Referencia <em>completa</em></h3>
        <input className="search" placeholder="Filtrar claves…  (p. ej. cursor, shell, prompt)" value={q} onChange={(e) => setQ(e.target.value)} aria-label="Filtrar claves de configuración" style={{ margin: '14px 0 20px' }} />
        <div className="tbl-wrap">
          <table className="tbl">
            <thead><tr><th>Clave</th><th>Tipo</th><th>Por defecto</th><th>Rango / valores</th><th>Qué hace</th></tr></thead>
            <tbody>
              {rows.map((r) => <tr key={r.k}><td>{r.k}</td><td>{r.ty}</td><td><code>{r.d}</code></td><td>{r.r}</td><td>{r.p}</td></tr>)}
              {!rows.length && <tr><td colSpan="5" className="muted">Sin resultados.</td></tr>}
            </tbody>
          </table>
        </div>
      </div>
    </Section>
  );
}
