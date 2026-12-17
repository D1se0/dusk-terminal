import { useEffect, useRef, useState } from 'react';
import { useInView, useScramble, useCopy } from '../hooks.js';
import { useApp } from '../ctx.js';
import { display } from '../lib/keys.js';

/** Revela un bloque al entrar en pantalla. */
export function Reveal({ children, d = 0, as: Tag = 'div', className = '', ...rest }) {
  const [ref, seen] = useInView();
  return (
    <Tag ref={ref} className={`rv ${seen ? 'in' : ''} ${className}`} style={{ '--d': `${d}ms` }} {...rest}>
      {children}
    </Tag>
  );
}

/** Título que entra letra a letra. Admite <em> con marcado *énfasis*. */
export function SplitTitle({ text, className = 'sec-title', as: Tag = 'h2' }) {
  const [ref, seen] = useInView({ threshold: 0.3 });
  let i = 0;
  const parts = text.split(/(\*[^*]+\*)/g).filter(Boolean);
  return (
    <Tag ref={ref} className={`${className} ${seen ? 'in' : ''}`} aria-label={text.replace(/\*/g, '')}>
      {parts.map((p, k) => {
        const em = p.startsWith('*');
        const t = em ? p.slice(1, -1) : p;
        const words = t.split(/(\s+)/);
        const inner = words.map((w, wi) =>
          /^\s+$/.test(w) ? (
            ' '
          ) : (
            <span key={wi} style={{ display: 'inline-block', whiteSpace: 'nowrap' }} aria-hidden="true">
              {[...w].map((c) => (
                <span key={i} className="ch" style={{ '--i': i++ }}>
                  {c}
                </span>
              ))}
            </span>
          ),
        );
        return em ? <em key={k}>{inner}</em> : <span key={k}>{inner}</span>;
      })}
    </Tag>
  );
}

export function Kicker({ children }) {
  const [ref, seen] = useInView();
  const t = useScramble(String(children), seen);
  return (
    <div ref={ref} className="kicker" aria-label={String(children)}>
      <span aria-hidden="true">{t || '\u00a0'}</span>
    </div>
  );
}

/** Contenedor de sección con número gigante, kicker, título y lead. */
export function Section({ id, num, kicker, title, lead, children, wide }) {
  const [ref, seen] = useInView({ threshold: 0.05, once: true });
  return (
    <section id={id} className="sec" data-num={num} ref={ref}>
      <div className="wrap">
        <header className={`sec-head ${seen ? 'in' : ''}`}>
          <div className="sec-num" aria-hidden="true">{num}</div>
          <Kicker>{kicker}</Kicker>
          <SplitTitle text={title} />
          {lead && <p className="sec-lead">{lead}</p>}
        </header>
        <div className={wide ? '' : ''}>{children}</div>
      </div>
    </section>
  );
}

export function CodeBlock({ code, title = '', lang = '' }) {
  const [done, copy] = useCopy();
  const id = title + code.length;
  return (
    <div className="code">
      <div className="hd">
        <span>{title || lang}</span>
        <button className={`copy ${done === id ? 'done' : ''}`} onClick={() => copy(code, id)}>
          {done === id ? '✓ copiado' : 'copiar'}
        </button>
      </div>
      <pre>
        <code>{code}</code>
      </pre>
    </div>
  );
}

/** Marco de ventana Dusk (pestañas + barra de estado). */
export function Win({ tabs = [{ t: 'kali@lab: ~', on: true }], children, status, className = '', fontSize, style, bodyStyle, bodyRef, overlay }) {
  const { theme, km } = useApp();
  return (
    <div className={`win ${className}`} style={style}>
      <div className="bar">
        {tabs.map((t, i) => (
          <div key={i} className={`tab ${t.on ? 'on' : ''}`}>
            {t.t}
            {t.on && <span className="x">✕</span>}
          </div>
        ))}
        <div className="tab" style={{ padding: '8px 10px' }}>+</div>
        <div className="tools">
          <span>&gt;_</span>
          <span>⚙</span>
        </div>
      </div>
      <div className="body" ref={bodyRef} style={{ ...(fontSize ? { fontSize } : {}), ...bodyStyle }}>
        {children}
      </div>
      <div className="status">
        <span className="brand">
          <i /> Dusk
        </span>
        <span>120×26</span>
        <span className="r">{status ?? `${theme.name} · 15pt · ${km.palette[0] ? display(km.palette[0]) : '—'}`}</span>
      </div>
      {overlay}
    </div>
  );
}

/** Pinta tramos coloreados del preview de prompt. */
export function Spans({ spans }) {
  return spans.map((s, i) => (
    <span key={i} className={`${s.bold ? 'b' : ''} ${s.italic ? 'it' : ''}`} style={{ color: s.color }}>
      {s.text}
    </span>
  ));
}

export function Tabs({ items, value, onChange }) {
  const ref = useRef(null);
  const [ink, setInk] = useState({ left: 0, width: 0 });
  useEffect(() => {
    const el = ref.current?.querySelector('button.on');
    if (el) setInk({ left: el.offsetLeft, width: el.offsetWidth });
  }, [value, items]);
  return (
    <div className="tabs" ref={ref} role="tablist">
      {items.map((it) => (
        <button key={it.id} role="tab" aria-selected={value === it.id} className={value === it.id ? 'on' : ''} onClick={() => onChange(it.id)}>
          {it.label}
        </button>
      ))}
      <i className="ink" style={ink} />
    </div>
  );
}

export function Accordion({ items }) {
  const [open, setOpen] = useState(0);
  return (
    <div>
      {items.map((it, i) => (
        <Reveal key={i} d={i * 40} className={`acc ${open === i ? 'open' : ''}`}>
          <button onClick={() => setOpen(open === i ? -1 : i)} aria-expanded={open === i}>
            <span>{it.q}</span>
            <span className="pm" />
          </button>
          <div className="ans">
            <div>
              <div>{it.a}</div>
            </div>
          </div>
        </Reveal>
      ))}
    </div>
  );
}
