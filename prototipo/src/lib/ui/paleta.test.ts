import { expect, test } from 'bun:test';
import { contrastRatio, evaluarPares, parseHex, tokensClaro, tokensOscuro } from '../../../scripts/contraste';
import { leerFondo, PARES } from '../shell/fondos';

test('WCAG usa la luminancia sRGB y la paleta C publicada', () => {
  expect(contrastRatio('#000000', '#ffffff')).toBe(21);
  expect(contrastRatio('#121315', '#121315')).toBe(1);
  expect(tokensClaro).toMatchObject({ bg: '#f5f5f6', panel: '#ffffff', txt: '#17181a', sel: '#e3e4e8', pri: '#b4232a', 'sobre-pri': '#ffffff' });
  expect(tokensOscuro).toMatchObject({ bg: '#121315', panel: '#1d1f22', txt: '#ececee', sel: '#3a3d43', pri: '#e5484d', 'sobre-pri': '#121315' });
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

test('los fondos guardados conservan identificador, ajuste, imagen y ASCII', () => {
  for (const par of PARES) {
    for (const tipo of ['color', 'imagen', 'ascii'] as const) {
      const datos = { tipo, color: par.anterior, ajuste: 'contener' as const, atenuacion: 37, ascii: '*\n---\n+' };
      expect(leerFondo(JSON.stringify(datos))).toEqual({ ...datos, color: par.id });
      expect(leerFondo(JSON.stringify({ ...datos, color: par.id }))).toEqual({ ...datos, color: par.id });
    }
  }
});

test('arranque respeta el tema guardado y el color de la barra móvil', async () => {
  for (const pagina of ['index', 'publico', 'movil']) {
    const html = await Bun.file(new URL(`../../../${pagina}.html`, import.meta.url)).text();
    const script = html.match(/<script>([\s\S]*?)<\/script>/)?.[1];
    expect(script).toBeDefined();
    for (const guardado of ['light', 'dark', null, 'incorrecto']) {
      const meta = { content: '' };
      const document = { documentElement: { dataset: { theme: 'dark' }, classList: { add() {} } }, querySelectorAll: () => [meta] };
      new Function('document', 'localStorage', script!)(document, { getItem: () => guardado });
      expect(document.documentElement.dataset.theme).toBe(guardado === 'light' ? 'light' : 'dark');
      if (pagina === 'movil') expect(meta.content).toBe(guardado === 'light' ? '#f5f5f6' : '#121315');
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
