import { expect, test } from 'bun:test';

test('ninguna pantalla en uso fuera del Lienzo usa border glow (HazBorde, bordeBrillo ni glow-arcs)', async () => {
  const raiz = new URL('../../', import.meta.url);
  const faltas: string[] = [];
  const permitidos = new Set([
    'lib/ui/HazBorde.svelte',
    'lib/modulos/lienzo/Lienzo.svelte',
  ]);

  for await (const ruta of new Bun.Glob('**/*.svelte').scan(raiz.pathname)) {
    if (permitidos.has(ruta)) continue;
    const fuente = await Bun.file(new URL(ruta, raiz)).text();
    if (/\b(?:HazBorde|bordeBrillo|activarBrilloBotonesPrimarios)\b|--glow-arcs|mix-blend-mode:\s*plus-lighter/.test(fuente)) {
      faltas.push(ruta);
    }
  }

  expect(faltas).toEqual([]);
});
