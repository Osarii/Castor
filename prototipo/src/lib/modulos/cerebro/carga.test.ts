import { expect, test } from 'bun:test';
import { parse } from 'svelte/compiler';

const leer = (nombre: string) => Bun.file(new URL(nombre, import.meta.url)).text();

test('Cerebro mantiene las vistas diferidas hasta que se solicita una sección', async () => {
  const fuente = await leer('./Panel.svelte');
  const ast = parse(fuente, { modern: true });
  const imports = ast.instance?.content.body.filter(n => n.type === 'ImportDeclaration') ?? [];
  expect(imports.map(n => n.source.value).filter(n => String(n).startsWith('./') && /\.svelte$/.test(String(n)))).toEqual([]);
  const seleccion = fuente.slice(fuente.indexOf('{#if activa}'), fuente.indexOf('{:else}\n        <EstadoVacio icono="nodo"'));
  for (const vista of ['./Cupos.svelte', './vistas', './SeleccionVeredicto.svelte']) {
    expect(seleccion).toContain(`{#await import('${vista}')}`);
  }
  expect(fuente).toContain('let activa = $state.raw<Seccion>()');
  expect(fuente).not.toMatch(/onMount|\$effect|setInterval|setTimeout/);
});

test('las vistas se montan solo en el panel elegido y se reinician si cambia el repositorio', async () => {
  const fuente = await leer('./Panel.svelte');
  expect(fuente).toContain('{#if ajustesEquipo}');
  expect(fuente).toContain('<modulo.default vista={activa.id');
  expect(fuente).toContain('{#key `${repo}:${vistaProyecto}`}');
  expect(fuente).toContain('<Vista {repo} />');
  expect(fuente).toContain('<EstadoVacio tipo="cargando"');
  expect(fuente).toContain('<EstadoVacio tipo="error"');
});
