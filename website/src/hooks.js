import { useEffect, useLayoutEffect, useRef, useState, useCallback } from 'react';

export const prefersReduced = () => typeof window !== 'undefined' && window.matchMedia('(prefers-reduced-motion: reduce)').matches;

/** true cuando el elemento entra en pantalla (una sola vez por defecto). */
export function useInView({ threshold = 0.18, once = true, margin = '0px 0px -8% 0px' } = {}) {
  const ref = useRef(null);
  const [seen, setSeen] = useState(false);
  useEffect(() => {
    const el = ref.current;
    if (!el) return undefined;
    if (typeof IntersectionObserver === 'undefined') {
      setSeen(true);
      return undefined;
    }
    const io = new IntersectionObserver(
      ([e]) => {
        if (e.isIntersecting) {
          setSeen(true);
          if (once) io.disconnect();
        } else if (!once) setSeen(false);
      },
      { threshold, rootMargin: margin },
    );
    io.observe(el);
    return () => io.disconnect();
  }, [threshold, once, margin]);
  return [ref, seen];
}

/** Cuenta de 0 a `to` con easing cuando `active`. */
export function useCountUp(to, active, ms = 1400, decimals = 0) {
  const [v, setV] = useState(0);
  useEffect(() => {
    if (!active) return undefined;
    if (prefersReduced()) {
      setV(to);
      return undefined;
    }
    let raf;
    const t0 = performance.now();
    const tick = (t) => {
      const k = Math.min(1, (t - t0) / ms);
      const e = 1 - (1 - k) ** 4;
      setV(to * e);
      if (k < 1) raf = requestAnimationFrame(tick);
    };
    raf = requestAnimationFrame(tick);
    return () => cancelAnimationFrame(raf);
  }, [to, active, ms]);
  return decimals ? v.toFixed(decimals) : Math.round(v);
}

const GLYPHS = '▓▒░█▌▐#$%&*+=<>/\\|{}[]';
/** Texto que se «descifra» carácter a carácter (para etiquetas mono). */
export function useScramble(text, active, speed = 1) {
  const [out, setOut] = useState(prefersReduced() ? text : '');
  useEffect(() => {
    if (!active) return undefined;
    if (prefersReduced()) {
      setOut(text);
      return undefined;
    }
    let frame = 0;
    const total = text.length * 2.2 / speed + 8;
    const id = setInterval(() => {
      frame += 1;
      const resolved = Math.floor((frame / total) * text.length * 1.4);
      setOut(
        [...text]
          .map((c, i) => (c === ' ' ? ' ' : i < resolved ? c : GLYPHS[Math.floor(Math.random() * GLYPHS.length)]))
          .join(''),
      );
      if (resolved >= text.length) {
        setOut(text);
        clearInterval(id);
      }
    }, 32);
    return () => clearInterval(id);
  }, [text, active, speed]);
  return out;
}

/** Progreso de scroll 0..1 de toda la página, publicado también como --p en <html>. */
export function useScrollProgress() {
  const [p, setP] = useState(0);
  useEffect(() => {
    let raf = 0;
    const update = () => {
      raf = 0;
      const max = document.documentElement.scrollHeight - window.innerHeight;
      const v = max > 0 ? Math.min(1, Math.max(0, window.scrollY / max)) : 0;
      document.documentElement.style.setProperty('--p', v.toFixed(4));
      setP(v);
    };
    const on = () => {
      if (!raf) raf = requestAnimationFrame(update);
    };
    update();
    window.addEventListener('scroll', on, { passive: true });
    window.addEventListener('resize', on);
    return () => {
      window.removeEventListener('scroll', on);
      window.removeEventListener('resize', on);
      cancelAnimationFrame(raf);
    };
  }, []);
  return p;
}

/** Sección activa (la que más ocupa la franja central de la pantalla). */
export function useActiveSection(ids) {
  const [active, setActive] = useState(ids[0]);
  useEffect(() => {
    const els = ids.map((id) => document.getElementById(id)).filter(Boolean);
    const io = new IntersectionObserver(
      (entries) => {
        entries.forEach((e) => {
          if (e.isIntersecting) setActive(e.target.id);
        });
      },
      { rootMargin: '-45% 0px -50% 0px' },
    );
    els.forEach((el) => io.observe(el));
    return () => io.disconnect();
  }, [ids]);
  return active;
}

/** Posición del ratón (--mx/--my en <html>) para el foco de luz del fondo. */
export function useMouseGlow() {
  useEffect(() => {
    if (prefersReduced()) return undefined;
    let raf = 0;
    let x = 0.5;
    let y = 0.3;
    const on = (e) => {
      x = e.clientX / window.innerWidth;
      y = e.clientY / window.innerHeight;
      if (!raf)
        raf = requestAnimationFrame(() => {
          raf = 0;
          document.documentElement.style.setProperty('--mx', (x * 100).toFixed(1) + '%');
          document.documentElement.style.setProperty('--my', (y * 100).toFixed(1) + '%');
        });
    };
    window.addEventListener('pointermove', on, { passive: true });
    return () => window.removeEventListener('pointermove', on);
  }, []);
}

/** Copia al portapapeles con estado temporal. */
export function useCopy() {
  const [done, setDone] = useState(null);
  const copy = useCallback(async (text, id = 'x') => {
    try {
      await navigator.clipboard.writeText(text);
    } catch {
      const ta = document.createElement('textarea');
      ta.value = text;
      document.body.appendChild(ta);
      ta.select();
      document.execCommand('copy');
      ta.remove();
    }
    setDone(id);
    setTimeout(() => setDone(null), 1500);
  }, []);
  return [done, copy];
}

/** Efecto de máquina de escribir; devuelve el texto visible. */
export function useTyped(text, active, cps = 38) {
  const [n, setN] = useState(prefersReduced() ? text.length : 0);
  useEffect(() => {
    if (!active) return undefined;
    if (prefersReduced()) {
      setN(text.length);
      return undefined;
    }
    setN(0);
    const id = setInterval(() => setN((v) => (v >= text.length ? (clearInterval(id), v) : v + 1)), 1000 / cps);
    return () => clearInterval(id);
  }, [text, active, cps]);
  return text.slice(0, n);
}

export { useLayoutEffect };
