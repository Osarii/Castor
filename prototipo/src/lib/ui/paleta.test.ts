import { expect, test } from 'bun:test';
import { contrastRatio, evaluarPares, parseHex, tokensClaro, tokensOscuro } from '../../../scripts/contraste';

test('WCAG usa la luminancia sRGB y la paleta grafito, caliza y cobre', () => {
  expect(contrastRatio('#000000', '#ffffff')).toBe(21);
  expect(contrastRatio('#121315', '#121315')).toBe(1);
  expect(tokensClaro).toMatchObject({ bg: '#f4f2ee', panel: '#ffffff', txt: '#222521', sel: '#f0dcd5', pri: '#e56b3f', 'sobre-pri': '#100b09' });
  expect(tokensOscuro).toMatchObject({ bg: '#191a1b', panel: '#232426', txt: '#f1eeea', sel: '#352622', pri: '#e56b3f', 'sobre-pri': '#141516' });
});

for (const [tema, tokens] of [['claro', tokensClaro], ['oscuro', tokensOscuro]] as const) {
  test(`texto, estados, controles y foco cumplen AA en ${tema}`, () => {
    const pares = evaluarPares(tema, tokens);
    expect(pares.length).toBeGreaterThan(40);
    expect(pares.filter(p => !p.pasa)).toEqual([]);
  });

  test(`estados y acciones sobre superficies suaves cumplen AA en ${tema}`, () => {
    for (const fondo of ['panel', 'bg', 'sel']) {
      for (const [texto, tinta, alpha] of [['ok', 'ok', .16], ['rojo', 'rojo', .14], ['pri-t', 'pri', .16]] as const) {
        const base = parseHex(tokens[fondo]), color = parseHex(tokens[tinta]);
        const mezcla = '#' + (['r', 'g', 'b'] as const).map(k => Math.round(color[k] * alpha + base[k] * (1 - alpha)).toString(16).padStart(2, '0')).join('');
        expect(contrastRatio(tokens[texto], mezcla), `${texto} sobre ${fondo} teñido`).toBeGreaterThanOrEqual(4.5);
      }
    }
  });
}

test('arranque respeta el tema guardado y el color de la barra móvil', async () => {
  for (const pagina of ['index', 'publico', 'movil']) {
    const html = await Bun.file(new URL(`../../../${pagina}.html`, import.meta.url)).text();
    const script = html.match(/<script>([\s\S]*?)<\/script>/)?.[1];
    expect(script).toBeDefined();
    for (const guardado of ['light', 'dark', null, 'incorrecto']) {
      const meta = { content: '' };
      const document = { documentElement: { dataset: { theme: 'dark' }, classList: { add() {} } }, querySelectorAll: () => [meta] };
      new Function('document', 'localStorage', script!)(document, { getItem: () => guardado });
      expect(document.documentElement.dataset.theme).toBe(guardado === 'light' || pagina === 'index' && guardado !== 'dark' ? 'light' : 'dark');
      if (pagina === 'movil') expect(meta.content).toBe(guardado === 'light' ? '#F1F1EF' : '#080808');
    }
  }
});

test('los modos daltónicos conservan contraste AA de estados', async () => {
  const css = await Bun.file(new URL('./accesibilidad.css', import.meta.url)).text();
  for (const regla of css.split('\n').filter(l => l.includes('--ok:#'))) {
    const tokens = { ...(regla.includes("data-theme='dark'") ? tokensOscuro : tokensClaro) };
    for (const m of regla.matchAll(/--(\w+):(#[\da-f]{6})/gi)) tokens[m[1]] = m[2];
    for (const fondo of ['panel', 'bg', 'sel']) {
      for (const estado of ['ok', 'atn', 'rojo']) {
        expect(contrastRatio(tokens[estado], tokens[fondo]), `${estado}: ${regla}`).toBeGreaterThanOrEqual(4.5);
      }
    }
  }
});

test('cobre y azul grisáceo alcanzan 4,5:1 sobre la superficie y el lateral claros', () => {
  for (const fondo of ['panel', 'lado', 'panel-2', 'sel']) {
    for (const color of ['pri-t', 'ok']) {
      expect(contrastRatio(tokensClaro[color], tokensClaro[fondo])).toBeGreaterThanOrEqual(4.5);
    }
  }
});
