import { expect, test } from 'bun:test';
import { contrastRatio, parseHex, tokensClaro, tokensOscuro } from '../../../scripts/contraste';

const css = await Bun.file(new URL('./glass.css', import.meta.url)).text();
const app = await Bun.file(new URL('../../app.css', import.meta.url)).text();
const bloques = [...css.matchAll(/([^{}]+)\{([^{}]+)\}/g)].slice(0, 2);
const tokens = bloques.map(b => Object.fromEntries(
  [...b[2].matchAll(/--([\w-]+):\s*(#[\da-f]{6}(?:[\da-f]{2})?|transparent);/gi)].map(m => [m[1], m[2]])
));

// Componer primero en sRGB: la luminancia del RGB sin alfa no describe el cristal.
function componer(color: string, fondo: string): string {
  if (color === 'transparent') return fondo;
  const alfa = color.length === 9 ? parseInt(color.slice(7), 16) / 255 : 1;
  const tinta = parseHex(color.slice(0, 7)), base = parseHex(fondo);
  return '#' + (['r', 'g', 'b'] as const).map(k =>
    Math.round(tinta[k] * alfa + base[k] * (1 - alfa)).toString(16).padStart(2, '0')
  ).join('');
}

test('la composición del cristal respeta alfa y extremos', () => {
  expect(componer('#00000080', '#ffffff')).toBe('#7f7f7f');
  expect(componer('#ffffff80', '#000000')).toBe('#808080');
  expect(componer('transparent', '#121315')).toBe('#121315');
});

for (const [i, tema, base] of [[0, 'oscuro', tokensOscuro], [1, 'claro', tokensClaro]] as const) {
  const cristal = tokens[i];
  test(`cristal ${tema} reserva transparencia para el marco y deja opacas las superficies de lectura`, () => {
    const alfas = i === 0 ? {
      riel: '94', lado: 'f5', centro: 'ee', panel: '', 'panel-2': '1c', campo: '',
      'workspace-nav': 'a6', 'lane-surface': '08', 'lane-border': '1a',
      'ticket-surface': '', 'ticket-line': '26', linea: '1c', linea2: '4d', resalte: '1c',
    } : { riel: '94', lado: 'f5', centro: 'ee', panel: '', 'workspace-nav': 'a6', 'ticket-surface': '' };
    for (const [nombre, alfa] of Object.entries(alfas)) {
      expect(cristal[nombre], nombre).toMatch(new RegExp(`^#[\\da-f]{6}${alfa}$`, 'i'));
      if (['riel', 'lado', 'centro', 'panel', 'campo', 'workspace-nav', 'ticket-surface'].includes(nombre)) {
        expect(base[nombre], `alternativa sólida ${nombre}`).toMatch(/^#[\da-f]{6}$/i);
      }
    }
    if (i === 0) expect(cristal.workspace).toBe('transparent');
    expect(bloques[i][1]).toContain(':not([data-solido]):not(.solido)');
  });

  test(`texto sobre cristal ${tema}: fondos incorporados y fotos claras/oscuras atenuadas`, () => {
    const t = { ...base, ...cristal };
    const fondos = [...app.matchAll(new RegExp(`--fondo-${tema}-[\\w-]+:(#[\\da-f]{6})`, 'gi'))].map(m => m[1]);
    expect(fondos).toHaveLength(5);
    // La atenuación ya existente es configurable hasta 80%; sin ella una foto arbitraria no garantiza AA.
    fondos.push(componer(base.bg + 'cc', '#ffffff'), componer(base.bg + 'cc', '#000000'));
    for (const fondo of fondos) {
      const centro = componer(t.centro, fondo);
      for (const superficie of ['riel', 'lado', 'centro', 'workspace-nav', 'panel', 'panel-2', 'campo', 'lane-surface', 'ticket-surface']) {
        const debajo = ['riel', 'lado', 'centro'].includes(superficie) ? fondo
          : superficie === 'ticket-surface' ? componer(t['lane-surface'], centro) : centro;
        const color = componer(t[superficie], debajo);
        for (const texto of ['txt', 'txt2', 'txt3', 'pri-t']) {
          expect(contrastRatio(t[texto], color), `${texto} / ${superficie} sobre ${fondo}`).toBeGreaterThanOrEqual(4.5);
        }
        const control = componer(base.secundario + 'cc', color);
        expect(contrastRatio(t['sobre-secundario'], control), `control suave / ${superficie}`).toBeGreaterThanOrEqual(4.5);
      }
    }
  });
}

test('ambos temas reciben tinte y el marco móvil no necesita desenfoque', async () => {
  expect(bloques[1][1]).toContain(":root[data-theme='light']:not([data-solido]):not(.solido)");
  expect(bloques[1][1]).toContain(":root[data-tema='claro']:not([data-solido]):not(.solido)");
  expect(css.match(/--glass-filter:none/g)).toHaveLength(2);
  expect(css).not.toMatch(/backdrop-filter:\s*(?:var|blur)\([^;{}]+\);/);
  const ventana = await Bun.file(new URL('../shell/VentanaEscritorio.svelte', import.meta.url)).text();
  const marco = ventana.match(/\.cristal \{([^}]+)\}/)?.[1] ?? '';
  expect(marco).toContain('background:var(--centro)');
  expect(marco).not.toContain('backdrop-filter:');
  expect(ventana).not.toContain('.activa .cristal { border-color:var(--focus-line)');
  expect(ventana).not.toContain('.animate(');
  expect(ventana).toContain('.en-gesto,.sin-movimiento { transition:none; }');
});
