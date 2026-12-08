import { expect, test } from 'bun:test';
import { parse } from 'svelte/compiler';
import { pestanaRecordada } from '$lib/shell/navegacionModelo';
import { cargarSeccion } from '$lib/shell/cargadoresSecciones';

const leer = (nombre: string) => Bun.file(new URL(nombre, import.meta.url)).text();

test('el cargador resuelve los destinos anteriores y conserva el panel de las herramientas movidas', () => {
  expect(cargarSeccion('cerebro')).toBeDefined();
  expect(cargarSeccion('biblioteca')).toBeDefined();
  expect(cargarSeccion('casos-verificados')).toEqual(cargarSeccion('biblioteca'));
  for (const id of ['directorio', 'impacto', 'seguridad', 'integracion'] as const) {
    expect(cargarSeccion(id)).toEqual(cargarSeccion('cerebro'));
  }
  for (const id of ['cupos', 'presupuesto', 'cuotas', 'trabajos', 'llaves'] as const) {
    expect(cargarSeccion(id)).toBe(cargarSeccion('ajustes'));
  }
  expect(cargarSeccion('consumo')).not.toBe(cargarSeccion('ajustes'));
});

test('el panel abre en Memorias y carga bajo demanda las herramientas que cambiaron de grupo', async () => {
  const fuente = await leer('./Panel.svelte');
  const ast = parse(fuente, { modern: true });
  const imports = ast.instance?.content.body.filter(n => n.type === 'ImportDeclaration') ?? [];
  expect(imports.map(n => n.source.value).filter(n => String(n).startsWith('./') && /\.svelte$/.test(String(n)))).toEqual([]);
  expect(pestanaRecordada('conocimiento', {})).toBe('cerebro');
  expect(fuente).toContain("cerebro: { id: 'Memoria'");
  const herramientas = fuente.slice(fuente.indexOf('{#if ajustesEquipo}'));
  for (const vista of ['./Cupos.svelte', './SeleccionVeredicto.svelte']) {
    expect(herramientas).toContain(`{#await import('${vista}')}`);
  }
  expect(fuente).not.toMatch(/casos-verificados|directorio:|impacto:|seguridad:/);
  expect(fuente).not.toContain("import('./vistas')");
  expect(fuente).not.toMatch(/onMount|\$effect|setInterval|setTimeout/);
});

test('las colecciones cargan el proyecto y la vista solicitados', async () => {
  const fuente = await leer('./Panel.svelte');
  expect(fuente).toContain('{#key `${id}:${repo}:${claveProyecto}:${intentoColecciones}`}');
  expect(fuente).toContain("{#await import('./ColeccionesCerebro.svelte')}");
  expect(fuente).toContain('<CargaEscritorio');
  expect(fuente).toContain('<EstadoVacio tipo="error"');
  const colecciones = await leer('./ColeccionesCerebro.svelte');
  expect(colecciones).toContain('if (!montada) return false;');
  expect(colecciones).toContain('leerCasosVerificados(proyecto, commit)');
  const biblioteca = await leer('../quimera/Biblioteca.svelte');
  expect(biblioteca).toContain('leerCasosVerificados(p.trabajo_id || p.id, commit)');
  expect(biblioteca).toContain('aria-label="SHA del commit base"');
  expect(biblioteca).not.toContain('cargarReuniones');
});
