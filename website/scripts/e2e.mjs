import { chromium } from 'playwright-core';
const url = process.argv[2] || 'http://127.0.0.1:4173/';
const shot = process.argv[3] || '/tmp';
const b = await chromium.launch({ executablePath: '/usr/bin/chromium', args: ['--no-sandbox'] });
let fails = 0;
const ok = (c, m) => { console.log((c ? 'OK   ' : 'FAIL ') + m); if (!c) fails++; };
const errs = [];
const p = await b.newPage({ viewport: { width: 1440, height: 900 } });
p.on('pageerror', (e) => errs.push(e.message));
p.on('console', (m) => m.type() === 'error' && errs.push(m.text()));
await p.goto(url, { waitUntil: 'networkidle' });

// 1. paleta: cambia variables CSS
const bg0 = await p.evaluate(() => getComputedStyle(document.documentElement).getPropertyValue('--bg').trim());
await p.click('button[aria-label="Paleta Parchment"]');
await p.waitForTimeout(1200);
const bg1 = await p.evaluate(() => getComputedStyle(document.documentElement).getPropertyValue('--bg').trim());
ok(bg0 !== bg1, `paleta cambia --bg ${bg0} → ${bg1}`);
ok(await p.evaluate(() => localStorage.getItem('dusk-theme')) === '"Parchment"', 'tema persistido');
await p.click('button[aria-label="Paleta Claude Ash"]');
await p.waitForTimeout(900);

// 2. prompt lab
await p.evaluate(() => document.getElementById('laboratorio-prompt').scrollIntoView());
await p.waitForTimeout(800);
await p.click('.preset:has-text("Minimal")');
const tpl = await p.inputValue('textarea.editor');
ok(tpl.length > 0 && !tpl.includes('{nl}'), 'preset Minimal cargado');
await p.fill('textarea.editor', '{accent}{user}{reset} {bogus}');
await p.waitForTimeout(300);
ok(await p.locator('.warn').count() > 0, 'token desconocido genera aviso');
await p.click('.preset:has-text("Dusk")');

// 3. atajos: reasignar Nueva pestaña
await p.evaluate(() => document.getElementById('laboratorio-atajos').scrollIntoView());
await p.waitForTimeout(800);
await p.click('.krow:has-text("Nueva pestaña") .cap');
await p.keyboard.press('Control+Alt+n');
await p.waitForTimeout(300);
ok((await p.textContent('.krow:has-text("Nueva pestaña") .caps')).includes('Ctrl+Alt+N'), 'reasignación Ctrl+Alt+N');
ok((await p.textContent('.codeblock, pre')).length > 0 && (await p.locator('pre:has-text("new_tab")').count()) > 0, 'TOML [keys] refleja el cambio');
await p.click('.krow:has-text("Cerrar pestaña") .cap');
await p.keyboard.press('Control+Alt+n');
ok((await p.textContent('.notice')).includes('Se ha quitado'), 'conflicto detectado');
await p.click('.krow:has-text("Pestaña siguiente") .cap');
await p.keyboard.press('a');
ok((await p.textContent('.notice')).includes('No se puede'), 'tecla sola rechazada');
await p.keyboard.press('Escape');
await p.click('text=Restablecer todos');
ok((await p.textContent('.krow:has-text("Nueva pestaña") .caps')).includes('Ctrl+Shift+T'), 'restablecer');

// 4. chuleta F1
await p.keyboard.press('F1');
await p.waitForSelector('.sheet');
await p.screenshot({ path: `${shot}/sheet.png` });
ok(true, 'F1 abre la chuleta');
await p.keyboard.press('Escape');
await p.waitForTimeout(200);
ok(await p.locator('.sheet').count() === 0, 'Esc cierra la chuleta');

// 5. config lab
await p.evaluate(() => document.getElementById('configuracion').scrollIntoView());
await p.waitForTimeout(600);
await p.click('.seg button:has-text("barra")');
await p.waitForTimeout(200);
ok((await p.locator('pre:has-text("cursor_shape")').count()) > 0, 'config.toml muestra cursor_shape');
await p.fill('input[aria-label="Filtrar claves de configuración"]', 'scrollback');
ok(await p.locator('table.tbl tbody tr').count() >= 1, 'filtro de referencia');

// 6. roadmap filtro + accordion
await p.evaluate(() => document.getElementById('roadmap').scrollIntoView());
await p.click('.chip:has-text("Propuesto")');
await p.waitForTimeout(500);
ok(await p.locator('.milestone').count() >= 1, 'filtro roadmap');

// 7. enlaces ancla válidos
const bad = await p.evaluate(() => [...document.querySelectorAll('a[href^="#"]')].filter((a) => a.getAttribute('href').length > 1 && !document.querySelector(a.getAttribute('href'))).map((a) => a.href));
ok(bad.length === 0, 'anclas válidas ' + bad.join());

// 8. móvil
const m = await b.newPage({ viewport: { width: 390, height: 844 }, isMobile: true });
m.on('pageerror', (e) => errs.push('mobile: ' + e.message));
await m.goto(url, { waitUntil: 'networkidle' });
await m.waitForTimeout(3000);
const ov = await m.evaluate(() => document.documentElement.scrollWidth - window.innerWidth);
ok(ov <= 1, `sin desbordamiento horizontal en móvil (${ov}px)`);
await m.screenshot({ path: `${shot}/mobile.png` });
for (const id of ['anatomia', 'laboratorio-atajos', 'arquitectura']) {
  await m.evaluate((i) => document.getElementById(i).scrollIntoView(), id);
  await m.waitForTimeout(1200);
  await m.screenshot({ path: `${shot}/mobile-${id}.png` });
}
// 9. reduced motion
const r = await b.newContext({ reducedMotion: 'reduce', viewport: { width: 1200, height: 800 } });
const rp = await r.newPage();
await rp.goto(url, { waitUntil: 'networkidle' });
await rp.waitForTimeout(800);
ok(await rp.locator('h1').isVisible(), 'prefers-reduced-motion: contenido visible');

ok(errs.length === 0, 'sin errores JS ' + errs.join(' | '));
await b.close();
process.exit(fails ? 1 : 0);
