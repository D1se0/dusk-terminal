import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { parse, preview, defaultSample } from '../src/lib/prompt.js';
import { contrast } from '../src/lib/color.js';
import { assign, initialKeymap, parseCombo, display, validate, toToml, defaultCombos, ACTIONS } from '../src/lib/keys.js';

const data = JSON.parse(readFileSync(new URL('../src/data/generated.json', import.meta.url)));
const th = data.themes[0];
const plain = (lines) => lines.map((l) => l.map((s) => s.text).join(''));

test('hay 9 paletas, 6 prompts y 30 acciones (datos generados del código Rust)', () => {
  assert.equal(data.themes.length, 9);
  assert.equal(data.presets.length, 6);
  assert.equal(data.actions.length, 30);
});

test('todos los prompts predefinidos se interpretan sin avisos', () => {
  for (const p of data.presets) {
    const { segs, warnings } = parse(p.template);
    assert.deepEqual(warnings, [], p.name);
    assert.ok(plain(preview(segs, th)).some((l) => l.length > 0));
  }
});

test('condicionales y colores del preview siguen la paleta', () => {
  const { segs } = parse('{accent}A{err}B{#102030}C{reset}D{?git} ({git}){/}{?status} !{status}{/}{?!vpn} sin-vpn{/}');
  const s = { ...defaultSample(), git: null, status: 2, vpn: null };
  const line = preview(segs, th, s)[0];
  assert.equal(line[0].color, th.accent);
  assert.equal(line[1].color, th.ansi[1]);
  assert.equal(line[2].color, '#102030');
  assert.equal(line[3].color, th.fg);
  assert.equal(plain(preview(segs, th, s))[0], 'ABCD !2 sin-vpn');
});

test('el parser avisa sin fallar', () => {
  assert.ok(parse('{nope}{#zzz}{?zzz}x{/}{/}{?git}abierto{cwd').warnings.length >= 5);
  assert.equal(parse('{{x}}').segs[0].v, '{x}');
});

test('contraste WCAG de todas las paletas es cómodo', () => {
  for (const t of data.themes) {
    assert.ok(contrast(t.fg, t.bg) >= 7, `${t.name} fg/bg`);
    for (const i of [1, 2, 3, 4, 5, 6, 9, 10, 11, 12, 13, 14]) assert.ok(contrast(t.ansi[i], t.bg) >= (t.light ? 3.4 : 4.5), `${t.name} ansi ${i}`);
  }
});

test('atajos: formato, validación y reasignación con conflicto', () => {
  assert.equal(display(parseCombo('Ctrl+Shift+T')), 'Ctrl+Shift+T');
  assert.ok(validate(parseCombo('Ctrl+C')));
  assert.ok(validate(parseCombo('A')));
  assert.equal(validate(parseCombo('F5')), null);
  let km = initialKeymap();
  const r = assign(km, 'close_tab', parseCombo('Ctrl+Shift+T'));
  assert.equal(r.displaced, 'new_tab');
  assert.deepEqual(r.km.new_tab, []);
  assert.match(toToml(r.km), /close_tab = "Ctrl\+Shift\+T"/);
  assert.equal(toToml(initialKeymap()).startsWith('#'), true);
  assert.equal(ACTIONS.length, 30);
  assert.equal(defaultCombos('goto_tab_3')[0].key, '3');
});
