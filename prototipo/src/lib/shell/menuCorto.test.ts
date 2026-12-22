import { expect, test } from 'bun:test';

const leer = (ruta: string) => Bun.file(new URL(ruta, import.meta.url)).text();

test('el menú corto no pierde ninguna sección: lo que sale queda en Más herramientas', async () => {
  const principal = await leer('./Principal.svelte');
  const corto = principal.slice(principal.indexOf('const fuentes ='), principal.indexOf('const herramientas ='));
  const mas = principal.slice(principal.indexOf('const herramientas ='), principal.indexOf('const activa ='));
  for (const id of ['hoy', 'fases-proyecto', 'bot-quimera', 'apps']) expect(corto).toContain(`id: '${id}'`);
  for (const id of ['coordinar', 'skills', 'automatizaciones', 'terminal', 'navegador', 'notas', 'complementos']) expect(mas).toContain(`id: '${id}'`);
  expect(mas).toContain("destino: 'agentes'");
  expect(mas).toContain("g.id === 'conocimiento' || g.id === 'reuniones'");
  expect(principal).toContain('{herramientas}');
});

test('una herramienta abierta por la paleta o un atajo se ve en el menú', async () => {
  const lista = await leer('./ListaFuentes.svelte');
  expect(lista).toContain('$effect(() => { if (herramientaActiva) abiertas = true; });');
  expect(lista).toContain('aria-expanded={abiertas}');
});
