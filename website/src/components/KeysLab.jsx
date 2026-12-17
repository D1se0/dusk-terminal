import { useEffect, useState } from 'react';
import { useApp } from '../ctx.js';
import { Section, Reveal, CodeBlock } from './Common.jsx';
import { ACTIONS, MODIFIER_CODES, comboFromEvent, display, assign, isModified, initialKeymap, toToml, defaultCombos } from '../lib/keys.js';
import { FIXED } from '../data/content.jsx';

export function CheatSheet({ onClose }) {
  const { km } = useApp();
  const groups = [...new Set(ACTIONS.map((a) => a.group))];
  useEffect(() => {
    const k = (e) => { if (e.key === 'Escape') onClose(); };
    window.addEventListener('keydown', k);
    return () => window.removeEventListener('keydown', k);
  }, [onClose]);
  return (
    <div className="overlay" onClick={onClose} role="dialog" aria-label="Chuleta de atajos">
      <div className="sheet" onClick={(e) => e.stopPropagation()}>
        <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'baseline', marginBottom: 16 }}>
          <h3 className="h3" style={{ margin: 0 }}>Atajos de <em>teclado</em></h3>
          <button className="key sm" onClick={onClose}>Cerrar · Esc</button>
        </div>
        <p className="muted" style={{ fontSize: 14 }}>Es la chuleta que abre F1 en Dusk. Refleja tus cambios al instante.</p>
        <div className="cols">
          {groups.map((g) => (
            <div className="grp" key={g}>
              <div className="kgroup" style={{ marginTop: 8 }}>{g}</div>
              {ACTIONS.filter((a) => a.group === g && (!a.id.startsWith('goto_tab_') || a.id === 'goto_tab_1')).map((a) => (
                <div className="it" key={a.id}>
                  <span>{a.id === 'goto_tab_1' ? 'Ir a la pestaña 1…9' : a.label}</span>
                  <span style={{ display: 'flex', gap: 6 }}>
                    {km[a.id].length ? km[a.id].map((c, i) => <kbd key={i} className="hot">{a.id === 'goto_tab_1' ? display(c).replace('1', '1…9') : display(c)}</kbd>) : <span className="c-dim">—</span>}
                  </span>
                </div>
              ))}
            </div>
          ))}
          <div className="grp">
            <div className="kgroup" style={{ marginTop: 8 }}>Fijos</div>
            {FIXED.map(([k, d]) => (
              <div className="it" key={k}><kbd>{k}</kbd><span className="muted" style={{ fontSize: 13, textAlign: 'right' }}>{d.split('.')[0]}</span></div>
            ))}
          </div>
        </div>
      </div>
    </div>
  );
}

export default function KeysLab() {
  const { km, setKm, openHelp, toast } = useApp();
  const [listen, setListen] = useState(null);
  const [notice, setNotice] = useState({ t: 'Haz clic en un atajo y pulsa la nueva combinación. Esc cancela · Supr lo quita.', bad: false });
  const [filter, setFilter] = useState('');

  useEffect(() => {
    if (!listen) return undefined;
    const on = (e) => {
      if (MODIFIER_CODES.includes(e.code)) return;
      e.preventDefault();
      e.stopPropagation();
      if (e.key === 'Escape') { setListen(null); setNotice({ t: 'Cancelado.', bad: false }); return; }
      const label = ACTIONS.find((a) => a.id === listen).label;
      if ((e.key === 'Delete' || e.key === 'Backspace') && !(e.ctrlKey || e.altKey || e.shiftKey || e.metaKey)) {
        setKm({ ...km, [listen]: [] });
        setNotice({ t: `«${label}» ya no tiene atajo.`, bad: false });
        setListen(null);
        return;
      }
      const c = comboFromEvent(e);
      const r = assign(km, listen, c);
      if (r.error) { setNotice({ t: `No se puede usar ${display(c)}: ${r.error}`, bad: true }); return; }
      setKm(r.km);
      setNotice({ t: r.displaced ? `${display(c)} ahora es «${label}». Se ha quitado de «${ACTIONS.find((a) => a.id === r.displaced).label}».` : `${display(c)} asignado a «${label}».`, bad: false });
      setListen(null);
    };
    window.addEventListener('keydown', on, true);
    return () => window.removeEventListener('keydown', on, true);
  }, [listen, km, setKm]);

  const f = filter.trim().toLowerCase();
  const groups = [...new Set(ACTIONS.map((a) => a.group))];
  const changed = ACTIONS.filter((a) => isModified(km, a.id)).length;

  return (
    <Section id="laboratorio-atajos" num="06" kicker="Laboratorio · Atajos" title="Tu teclado, *tus reglas*." lead={<>Treinta acciones, todas reasignables. Prueba aquí el mismo flujo que Ajustes → Atajos: haz clic en un atajo, pulsa la combinación nueva y mira cómo la <b>chuleta (F1)</b>, la barra de estado del terminal de la portada y el archivo de configuración cambian al instante.</>}>
      <div className="lab" style={{ gridTemplateColumns: 'minmax(0,1.25fr) minmax(0,1fr)' }}>
        <Reveal>
          <div style={{ display: 'flex', gap: 10 }}>
            <input className="search" placeholder="Buscar acción o atajo…" value={filter} onChange={(e) => setFilter(e.target.value)} aria-label="Buscar acción" />
            <button className="key sm" onClick={() => { setKm(initialKeymap()); setListen(null); setNotice({ t: 'Atajos restablecidos.', bad: false }); }}>Restablecer todos</button>
          </div>
          <div className={`notice ${notice.bad ? 'bad' : ''}`} role="status" aria-live="polite">{notice.t}</div>
          <div className="klist">
            {groups.map((g) => {
              const acts = ACTIONS.filter((a) => a.group === g && (!f || a.label.toLowerCase().includes(f) || (km[a.id] || []).some((c) => display(c).toLowerCase().includes(f))));
              if (!acts.length) return null;
              return (
                <div key={g}>
                  <div className="kgroup">{g}</div>
                  {acts.map((a) => (
                    <div key={a.id} className={`krow ${isModified(km, a.id) ? 'mod' : ''}`}>
                      <span className="lbl">{a.label}{isModified(km, a.id) ? ' •' : ''}</span>
                      <span className="caps">
                        {isModified(km, a.id) && <button className="rst" title="Restablecer este atajo" aria-label={`Restablecer ${a.label}`} onClick={() => setKm({ ...km, [a.id]: defaultCombos(a.id) })}>↺</button>}
                        {listen === a.id ? <button className="cap listen">pulsa las teclas…</button>
                          : km[a.id].length ? km[a.id].map((c, i) => <button key={i} className="cap" onClick={() => setListen(a.id)} title="Clic para cambiar">{display(c)}</button>)
                          : <button className="cap none" onClick={() => setListen(a.id)}>sin atajo</button>}
                      </span>
                    </div>
                  ))}
                </div>
              );
            })}
          </div>
        </Reveal>
        <Reveal d={100}>
          <div style={{ position: 'sticky', top: 90 }}>
            <div className="sub">Se guarda así en config.toml</div>
            <CodeBlock title="config.toml" code={toToml(km)} />
            <p className="muted" style={{ fontSize: 15, marginTop: 14 }}>{changed ? `${changed} atajo${changed > 1 ? 's' : ''} personalizado${changed > 1 ? 's' : ''}.` : 'Todo por defecto.'} Solo se guarda lo que cambia, así las actualizaciones de Dusk pueden mejorar los valores por defecto sin pisar los tuyos.</p>
            <div style={{ display: 'flex', gap: 10, flexWrap: 'wrap', margin: '18px 0' }}>
              <button className="key primary" onClick={openHelp}>Abrir chuleta ({km.shortcuts_help[0] ? display(km.shortcuts_help[0]) : '—'})</button>
            </div>
            <div className="sub" style={{ marginTop: 28 }}>Reglas de validación</div>
            <ul className="muted" style={{ paddingLeft: '1.1em', fontSize: 15 }}>
              <li>Las teclas normales sin Ctrl/Alt/Cmd se escriben en el terminal: no se pueden usar solas.</li>
              <li>Ctrl+C, Ctrl+X y Ctrl+V están reservados (interrumpir, cortar, pegar).</li>
              <li>Si otra acción ya usa la combinación, se la quita y te lo dice.</li>
              <li>Los modificadores solos nunca son un atajo.</li>
            </ul>
            <p className="muted" style={{ fontSize: 13.5 }}>Nota: el navegador se reserva algunas combinaciones (Ctrl+T, Ctrl+W…); en la app no hay esa limitación.</p>
          </div>
        </Reveal>
      </div>
    </Section>
  );
}
