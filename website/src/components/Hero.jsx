import { useEffect, useLayoutEffect, useRef, useState } from 'react';
import { useApp } from '../ctx.js';
import { parse, preview, defaultSample } from '../lib/prompt.js';
import { Win, Spans, SplitTitle } from './Common.jsx';
import { useCountUp, useInView, prefersReduced } from '../hooks.js';
import { STATS, REPO, RELEASES } from '../data/content.jsx';
import generated from '../data/generated.json';

const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

const S = (over) => ({ ...defaultSample(), user: 'kali', host: 'lab', cwd: '~', cwd_base: '~', git: null, vpn: null, ip: '192.168.1.24', status: null, root: false, ...over });

const SCRIPT = [
  { s: S({}), cmd: 'dusk --list-themes', out: () => generated.themes.map((t) => [{ text: '● ', style: { color: t.accent } }, { text: t.name }]) },
  { s: S({}), cmd: 'cd ~/proyectos/auditoria', out: () => [], next: { cwd: '~/proyectos/auditoria', cwd_base: 'auditoria', git: 'main' } },
  { s: S({ cwd: '~/proyectos/auditoria', cwd_base: 'auditoria', git: 'main' }), cmd: 'nmap -sn 192.168.1.0/24', out: () => [
    [{ text: 'Starting Nmap 7.95 ( https://nmap.org )', cls: 'c-dim' }],
    [{ text: 'Nmap scan report for ' }, { text: 'router.lan', cls: 'c-acc' }, { text: ' (192.168.1.1)' }],
    [{ text: 'Host is up (0.0021s latency).', cls: 'c-ok' }],
    [{ text: 'Nmap scan report for ' }, { text: 'nas.lan', cls: 'c-acc' }, { text: ' (192.168.1.20)' }],
    [{ text: 'Host is up (0.0034s latency).', cls: 'c-ok' }],
    [{ text: 'Nmap done: 256 IP addresses (2 hosts up) in 2.41 seconds', cls: 'c-dim' }],
  ] },
  { s: S({ cwd: '~/proyectos/auditoria', cwd_base: 'auditoria', git: 'main' }), cmd: 'ls informe.pdf', out: () => [[{ text: "ls: no se puede acceder a 'informe.pdf': No existe el archivo", cls: 'c-err' }]], next: { status: 2 } },
  { s: S({ cwd: '~/proyectos/auditoria', cwd_base: 'auditoria', git: 'main', status: 2 }), cmd: 'sudo -i', out: () => [], next: { root: true, user: 'root', cwd: '/root', cwd_base: 'root', git: null, status: null } },
  { s: S({ root: true, user: 'root', cwd: '/root', cwd_base: 'root' }), cmd: 'whoami', out: () => [[{ text: 'root', cls: 'c-err' }]] },
  { s: S({ root: true, user: 'root', cwd: '/root', cwd_base: 'root' }), cmd: 'exit', out: () => [], next: { root: false } },
];

/** Terminal de demostración: escribe comandos, el prompt y los colores siguen la paleta y el prompt elegidos. */
export function LiveTerminal() {
  const { theme, promptTpl, fontSize, cursorShape } = useApp();
  const [entries, setEntries] = useState([]);
  const [typing, setTyping] = useState(null);
  const [promptS, setPromptS] = useState(SCRIPT[0].s);
  const bodyRef = useRef(null);
  const markRef = useRef(null);
  const curRef = useRef(null);
  const [inViewRef, visible] = useInView({ once: false, threshold: 0.1 });
  const vis = useRef(false);
  vis.current = visible;

  useEffect(() => {
    let dead = false;
    const run = async () => {
      if (prefersReduced()) {
        setEntries(SCRIPT.slice(0, 4).map((st, i) => ({ id: i, s: st.s, cmd: st.cmd, out: st.out() })));
        return;
      }
      let id = 0;
      while (!dead) {
        setEntries([]);
        setPromptS(SCRIPT[0].s);
        for (const [idx, st] of SCRIPT.entries()) {
          while (!vis.current && !dead) await sleep(400);
          if (dead) return;
          const s = st.s;
          setTyping({ s, cmd: '', n: 0 });
          await sleep(650);
          for (let i = 1; i <= st.cmd.length && !dead; i++) {
            setTyping({ s, cmd: st.cmd, n: i });
            await sleep(34 + Math.random() * 46);
          }
          await sleep(380);
          setTyping(null);
          const out = st.out();
          setEntries((e) => [...e, { id: id++, s, cmd: st.cmd, out }].slice(-4));
          setPromptS((SCRIPT[idx + 1] ?? SCRIPT[0]).s);
          await sleep(900 + out.length * 130);
        }
        await sleep(2600);
      }
    };
    run();
    return () => { dead = true; };
  }, []);

  const segs = parse(promptTpl).segs;
  const render = (s) => preview(segs, theme, s);

  // El cursor se desliza hasta el final de lo escrito.
  useLayoutEffect(() => {
    const body = bodyRef.current;
    const mark = markRef.current;
    const cur = curRef.current;
    if (!body || !mark || !cur) return;
    const b = body.getBoundingClientRect();
    const m = mark.getBoundingClientRect();
    cur.style.transform = `translate(${m.left - b.left}px, ${m.top - b.top + 1}px)`;
  });

  const lines = render(typing ? typing.s : promptS);
  const cmdShown = typing ? typing.cmd.slice(0, typing.n) : '';

  return (
    <div ref={inViewRef}>
      <Win tabs={[{ t: 'kali@lab: ~', on: true }]} fontSize={fontSize} bodyRef={bodyRef} bodyStyle={{ height: 340, display: 'flex', flexDirection: 'column', justifyContent: 'flex-end' }}>
        {entries.map((e) => {
          const pl = render(e.s);
          return (
            <div key={e.id}>
              {pl.map((l, i) => (
                <div className="tl" key={i}>
                  <Spans spans={l} />
                  {i === pl.length - 1 && e.cmd}
                </div>
              ))}
              {e.out.map((l, i) => (
                <div className="tl" key={'o' + i}>
                  {l.map((sp, k) => (
                    <span key={k} className={sp.cls} style={sp.style}>{sp.text}</span>
                  ))}
                </div>
              ))}
            </div>
          );
        })}
        <div>
          {lines.map((l, i) => (
            <div className="tl" key={i}>
              <Spans spans={l} />
              {i === lines.length - 1 && (
                <>
                  <span>{cmdShown}</span>
                  <span ref={markRef} />
                </>
              )}
            </div>
          ))}
        </div>
        <span ref={curRef} className={`cur ${cursorShape === 'beam' ? 'beam' : cursorShape === 'underline' ? 'under' : ''} ${typing ? 'still' : ''}`} aria-hidden="true" />
      </Win>
    </div>
  );
}

function Stat({ to, label, dec = 0 }) {
  const [ref, seen] = useInView();
  const v = useCountUp(to, seen, 1500, dec);
  return (
    <div className="stat" ref={ref}>
      <b>{v}</b>
      <span>{label}</span>
    </div>
  );
}

export default function Hero() {
  const stageRef = useRef(null);
  const tiltRef = useRef(null);
  useEffect(() => {
    if (prefersReduced()) return undefined;
    const el = stageRef.current;
    const on = (e) => {
      const r = el.getBoundingClientRect();
      const x = (e.clientX - r.left) / r.width - 0.5;
      const y = (e.clientY - r.top) / r.height - 0.5;
      tiltRef.current.style.transform = `rotateY(${(-7 + x * 8).toFixed(2)}deg) rotateX(${(3 - y * 7).toFixed(2)}deg)`;
    };
    tiltRef.current.style.transform = 'rotateY(-7deg) rotateX(3deg)';
    window.addEventListener('pointermove', on, { passive: true });
    return () => window.removeEventListener('pointermove', on);
  }, []);
  return (
    <header className="hero" id="inicio">
      <div className="wrap">
        <div>
          <div className="eyebrow rv in"><i /> Terminal en Rust · Linux · Windows · macOS</div>
          <SplitTitle as="h1" className="" text="La terminal que *no cansa* la vista." />
          <p className="sub-h rv in" style={{ '--d': '500ms' }}>
            <b>Dusk</b> combina un gris ceniza cálido, un único acento y contraste medido con prompts propios, atajos editables y animaciones fluidas.
            Pensada para quien pasa el día en la consola: desarrollo, administración de redes y auditorías.
          </p>
          <div className="cta rv in" style={{ '--d': '650ms' }}>
            <a className="key primary" href={RELEASES}>↓ Descargar</a>
            <a className="key" href="#laboratorio-prompt">Probar el prompt lab</a>
            <a className="key" href={REPO}>★ GitHub</a>
          </div>
          <div className="stats rv in" style={{ '--d': '800ms' }}>
            <Stat to={STATS.palettes} label="paletas" />
            <Stat to={STATS.actions} label="atajos editables" />
            <Stat to={STATS.tests} label="tests" />
            <Stat to={STATS.presets} label="prompts" />
          </div>
        </div>
        <div className="stage" ref={stageRef}>
          <div className="tilt" ref={tiltRef}>
            <LiveTerminal />
          </div>
          <div className="float f1">paleta + prompt<br /><span className="c-acc">se actualizan en vivo ↻</span></div>
          <div className="float f2"><span className="c-dim">pruébalo →</span> cambia la paleta abajo a la derecha</div>
        </div>
      </div>
      <div className="scrollcue"><span>scroll</span><i /></div>
    </header>
  );
}
