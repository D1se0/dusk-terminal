import { useMemo, useState } from 'react';
import { useApp } from '../ctx.js';
import { Section, Reveal, Win, Spans, CodeBlock } from './Common.jsx';
import { ShellGrid } from './Sections.jsx';
import { parse, preview, defaultSample } from '../lib/prompt.js';
import generated from '../data/generated.json';

const CHIPS = [
  ['usuario', '{user}'], ['equipo', '{host}'], ['carpeta', '{cwd}'], ['carpeta (nombre)', '{cwd_base}'], ['git', '{git}'], ['código salida', '{status}'],
  ['hora', '{time}'], ['fecha', '{date}'], ['símbolo', '{symbol}'], ['IP', '{ip}'], ['VPN', '{vpn}'], ['línea nueva', '{nl}'],
  ['acento', '{accent}'], ['acento 2', '{accent2}'], ['verde', '{ok}'], ['rojo', '{err}'], ['ámbar', '{warn}'], ['tenue', '{dim}'],
  ['negrita', '{bold}'], ['reset', '{reset}'], ['{?git}…{/}', '{?git} ({git}){/}'],
];

const tomlStr = (s) => `"${s.replace(/\\/g, '\\\\').replace(/"/g, '\\"').replace(/\n/g, '\\n')}"`;

export default function PromptLab() {
  const { theme, promptTpl, setPromptTpl } = useApp();
  const [name, setName] = useState('Mi prompt');
  const [sm, setSm] = useState({ git: true, status: false, vpn: true, root: false });
  const { segs, warnings } = useMemo(() => parse(promptTpl), [promptTpl]);
  const sample = { ...defaultSample(), git: sm.git ? 'main' : null, status: sm.status ? 127 : null, vpn: sm.vpn ? '10.10.14.7' : null, root: sm.root, user: sm.root ? 'root' : 'operador' };
  const lines = preview(segs, theme, sample);
  const activePreset = generated.presets.find((p) => p.template === promptTpl)?.name;
  const toggle = (k) => setSm((s) => ({ ...s, [k]: !s[k] }));

  return (
    <Section id="laboratorio-prompt" num="05" kicker="Laboratorio · Prompt" title="Diseña tu *prompt* en directo." lead={<>Dusk inyecta el prompt al abrir cada pestaña, sin tocar tus archivos. Aquí tienes el mismo motor de plantillas que usa la app: elige un preset, edita la plantilla o pulsa las fichas. <b>El terminal de la portada también usa este prompt.</b></>}>
      <div className="lab">
        <Reveal>
          <div className="sub">Presets integrados</div>
          <div className="presets">
            {generated.presets.map((p) => {
              const pv = preview(parse(p.template).segs, theme, defaultSample())[0];
              return (
                <button key={p.name} className={`preset ${activePreset === p.name ? 'on' : ''}`} onClick={() => { setPromptTpl(p.template); setName(p.name + ' (copia)'); }}>
                  <b>{p.name}</b>
                  <div className="pv"><Spans spans={pv} /></div>
                </button>
              );
            })}
          </div>
        </Reveal>
        <Reveal d={100}>
          <div className="sub">Vista previa en vivo</div>
          <Win tabs={[{ t: sample.user + '@' + sample.host + ': ' + sample.cwd, on: true }]} bodyStyle={{ minHeight: 150 }} status={`${theme.name} · prompt: ${activePreset || 'personalizado'}`}>
            {lines.map((l, i) => (
              <div className="tl" key={i}>
                <Spans spans={l} />
                {i === lines.length - 1 && <span className="cur" style={{ position: 'relative', display: 'inline-block', verticalAlign: 'text-bottom', width: '.62em', height: '1.25em' }} />}
              </div>
            ))}
            {sm.status && <div className="tl c-dim">(el último comando devolvió el código 127)</div>}
          </Win>
          <div className="toggles" style={{ margin: '14px 0 18px' }}>
            {[['git', 'repo git'], ['status', 'comando fallido'], ['vpn', 'VPN activa'], ['root', 'usuario root']].map(([k, l]) => (
              <label key={k}><input type="checkbox" checked={sm[k]} onChange={() => toggle(k)} />{l}</label>
            ))}
          </div>
          <div className="sub">Plantilla</div>
          <textarea className="editor" spellCheck="false" value={promptTpl} onChange={(e) => setPromptTpl(e.target.value)} aria-label="Plantilla del prompt" rows={5} />
          {warnings.map((w) => <div key={w} className="warn">⚠ {w}</div>)}
          <div style={{ height: 12 }} />
          <div className="chips">
            {CHIPS.map(([l, t]) => <button key={t} className="chip" title={t} onClick={() => setPromptTpl(promptTpl + t)}>{l}</button>)}
          </div>
        </Reveal>
      </div>

      <div className="grid2" style={{ marginTop: 70, alignItems: 'start' }}>
        <div>
          <h3 className="h3">Guárdalo como <em>archivo</em></h3>
          <p className="muted">Los prompts propios son TOML en <code>prompts/</code>. El nombre no puede coincidir con un preset integrado (no se sobrescriben).</p>
          <input type="text" value={name} onChange={(e) => setName(e.target.value)} aria-label="Nombre del prompt" style={{ marginBottom: 12 }} />
          <CodeBlock title={`prompts/${name.toLowerCase().replace(/[^a-z0-9]+/g, '-').replace(/^-|-$/g, '') || 'prompt'}.toml`} code={`name = ${tomlStr(name)}\ntemplate = ${tomlStr(promptTpl)}`} />
          <p className="muted" style={{ marginTop: 14, fontSize: 15 }}>Actívalo con <code>prompt = {tomlStr(name)}</code> en <code>config.toml</code> o desde Ajustes → Prompt. «Predeterminado» desactiva la inyección.</p>
        </div>
        <div>
          <h3 className="h3">Referencia de <em>tokens</em></h3>
          <div className="tbl-wrap">
            <table className="tbl"><tbody>
              {generated.tokens.map(([t, d]) => <tr key={t}><td>{t}</td><td>{d}</td></tr>)}
            </tbody></table>
          </div>
        </div>
      </div>

      <div style={{ marginTop: 70 }}>
        <h3 className="h3">Cómo lo hace <em>en cada shell</em></h3>
        <p className="muted" style={{ maxWidth: '46em' }}>Cada shell recibe su propio arranque temporal, guardado en la carpeta de caché del usuario (no en /tmp). Tu configuración se carga siempre primero.</p>
        <ShellGrid />
        <div className="grid2" style={{ marginTop: 40, alignItems: 'start' }}>
          <div>
            <h3 className="h3">Colores que <em>siguen al tema</em></h3>
            <p className="muted">Los colores con nombre no se escriben como RGB fijo: el prompt usa la paleta ANSI y dos índices reservados para los acentos, y es Dusk quien los resuelve al dibujar. Por eso, al cambiar de paleta, <b style={{ color: 'var(--fg)' }}>el prompt se recolorea al instante</b>, incluso en las pestañas abiertas y en el historial. Solo <code>{'{#rrggbb}'}</code> es un color fijo.</p>
          </div>
          <CodeBlock title="Equivalencias SGR" code={`{accent}   → ESC[38;5;252m   (acento de la paleta)\n{accent2}  → ESC[38;5;253m   (segundo acento)\n{ok} {err} → ESC[32m  ESC[31m   (verde / rojo ANSI)\n{dim}      → ESC[90m         (negro brillante)\n{#d97757}  → ESC[38;2;217;119;87m  (RGB fijo)`} />
        </div>
      </div>
    </Section>
  );
}
