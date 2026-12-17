import { useEffect, useRef } from 'react';
import { prefersReduced } from '../hooks.js';

/** Estrellas que aparecen a medida que «anochece» al hacer scroll. */
export default function Sky() {
  const ref = useRef(null);
  useEffect(() => {
    const cv = ref.current;
    const ctx = cv.getContext('2d');
    let w = 0;
    let h = 0;
    let stars = [];
    const resize = () => {
      const dpr = Math.min(2, window.devicePixelRatio || 1);
      w = cv.clientWidth; h = cv.clientHeight;
      cv.width = w * dpr; cv.height = h * dpr;
      ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
      stars = Array.from({ length: Math.round((w * h) / 9000) }, () => ({ x: Math.random() * w, y: Math.random() * h * 0.85, r: Math.random() * 1.2 + 0.25, f: Math.random() * 2 + 0.6, o: Math.random() * 6.28 }));
      draw(0);
    };
    const draw = (t) => {
      ctx.clearRect(0, 0, w, h);
      const col = getComputedStyle(document.documentElement).getPropertyValue('--fg').trim() || '#fff';
      ctx.fillStyle = col;
      for (const s of stars) {
        ctx.globalAlpha = 0.25 + 0.55 * (0.5 + 0.5 * Math.sin(t / 1000 * s.f + s.o));
        ctx.beginPath(); ctx.arc(s.x, s.y, s.r, 0, 6.283); ctx.fill();
      }
    };
    let raf; let last = 0;
    const loop = (t) => {
      raf = requestAnimationFrame(loop);
      if (t - last < 60 || document.hidden) return; // ~16 fps: suficiente para un parpadeo lento
      last = t; draw(t);
    };
    resize();
    window.addEventListener('resize', resize);
    if (!prefersReduced()) raf = requestAnimationFrame(loop);
    return () => { window.removeEventListener('resize', resize); cancelAnimationFrame(raf); };
  }, []);
  return <canvas ref={ref} aria-hidden="true" />;
}
