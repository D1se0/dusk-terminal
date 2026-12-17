import { useEffect, useRef, useState } from 'react';
import { Section, Reveal } from './Common.jsx';
import { useInView } from '../hooks.js';
import { MILESTONES, CHANGELOG, REPO } from '../data/content.jsx';

const LABEL = { done: 'Entregado', next: 'Propuesto', idea: 'Idea' };

function Milestone({ m }) {
  const [ref, seen] = useInView({ threshold: 0.12 });
  return (
    <div ref={ref} className={`milestone ${seen ? 'in' : ''} ${m.status === 'done' ? '' : 'future'}`}>
      <span className="dot" />
      <div><span className="when">{m.when}</span><span className={`pill ${m.status === 'done' ? 'ok' : m.status === 'next' ? 'next' : ''}`}>{LABEL[m.status]}</span></div>
      <h3>{m.t}</h3>
      <p className="muted" style={{ margin: 0 }}>{m.d}</p>
      <div className="items">
        {m.items.map(([t, s], i) => (
          <div key={t} className={`item ${m.status === 'done' ? '' : 'todo'}`} style={{ '--i': i }}>
            <i>{m.status === 'done' ? '✓' : '○'}</i>
            <span>{t}{s && <small>{s}</small>}</span>
          </div>
        ))}
      </div>
    </div>
  );
}

export default function Roadmap() {
  const wrapRef = useRef(null);
  const [rp, setRp] = useState(0);
  const [flt, setFlt] = useState('all');
  useEffect(() => {
    const on = () => {
      const el = wrapRef.current;
      if (!el) return;
      const r = el.getBoundingClientRect();
      setRp(Math.min(1, Math.max(0, (window.innerHeight * 0.65 - r.top) / r.height)));
    };
    on();
    window.addEventListener('scroll', on, { passive: true });
    window.addEventListener('resize', on);
    return () => { window.removeEventListener('scroll', on); window.removeEventListener('resize', on); };
  }, []);
  const list = MILESTONES.filter((m) => flt === 'all' || m.status === flt);
  return (
    <Section id="roadmap" num="10" kicker="Roadmap y cambios" title="Lo que hay, y lo *que viene*." lead={<>Aquí puedes seguir cómo evoluciona Dusk. Lo marcado como <b>propuesto</b> o <b>idea</b> son planes, no compromisos: el orden puede cambiar según el uso real. Cada entrega nueva se refleja en esta página.</>}>
      <div className="filters">
        {[['all', 'Todo'], ['done', 'Entregado'], ['next', 'Propuesto'], ['idea', 'Ideas']].map(([k, l]) => <button key={k} className={`chip`} style={flt === k ? { borderColor: 'var(--accent)', color: 'var(--accent)' } : undefined} onClick={() => setFlt(k)}>{l}</button>)}
      </div>
      <div className="road" ref={wrapRef} style={{ '--rp': rp }}>
        <div className="spine"><i /></div>
        {list.map((m) => <Milestone key={m.id + flt} m={m} />)}
      </div>
      <div style={{ marginTop: 60 }}>
        <h3 className="h3">Registro de <em>cambios</em></h3>
        <div className="grid2" style={{ marginTop: 22 }}>
          {CHANGELOG.map((c, i) => (
            <Reveal key={c.v} d={i * 90} className="card">
              <span className="tag">{c.v}</span>
              <h4 style={{ marginTop: 0 }}>{c.t}</h4>
              <ul style={{ margin: '10px 0 0', paddingLeft: '1.1em', color: 'var(--muted)', fontSize: 15 }}>{c.l.map((x) => <li key={x} style={{ margin: '5px 0' }}>{x}</li>)}</ul>
            </Reveal>
          ))}
        </div>
        <p className="muted" style={{ marginTop: 26 }}>¿Echas algo en falta? <a href={`${REPO}/issues`} style={{ color: 'var(--accent)' }}>Abre una issue</a> y se añade al roadmap.</p>
      </div>
    </Section>
  );
}
