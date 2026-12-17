import { chromium } from 'playwright-core';
const out = process.argv[2] || '/tmp/shots';
const url = process.argv[3] || 'http://127.0.0.1:4173/';
const b = await chromium.launch({ executablePath: '/usr/bin/chromium', args: ['--no-sandbox', '--use-gl=swiftshader', '--enable-unsafe-swiftshader'] });
const p = await b.newPage({ viewport: { width: 1440, height: 900 } });
const errs = [];
p.on('console', (m) => { if (['error', 'warning'].includes(m.type())) errs.push(m.type() + ': ' + m.text()); });
p.on('pageerror', (e) => errs.push('pageerror: ' + e.message));
await p.goto(url, { waitUntil: 'networkidle' });
await p.waitForTimeout(6000);
await p.screenshot({ path: `${out}/hero.png` });
const ids = ['que-es', 'anatomia', 'paletas', 'arquitectura', 'laboratorio-prompt', 'laboratorio-atajos', 'configuracion', 'instalacion', 'pruebas', 'roadmap', 'faq'];
for (const id of ids) {
  await p.evaluate((i) => document.getElementById(i).scrollIntoView({ behavior: 'instant' }), id);
  await p.waitForTimeout(1800);
  await p.screenshot({ path: `${out}/${id}.png` });
}
await p.evaluate(() => window.scrollTo(0, document.body.scrollHeight));
await p.waitForTimeout(1500);
await p.screenshot({ path: `${out}/footer.png` });
console.log(errs.length ? errs.join('\n') : 'sin errores de consola');
await b.close();
