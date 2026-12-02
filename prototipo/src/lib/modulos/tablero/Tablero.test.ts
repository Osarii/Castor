import { expect, test } from 'bun:test';
import { compile } from 'svelte/compiler';
import { render } from 'svelte/server';
import { armarTablero, filtrarTablero } from './tableroModelo';

// Renderiza la vista real con lecturas locales, sin navegador ni servicios.
const fuente = await Bun.file(new URL('./Tablero.svelte', import.meta.url)).text();
const codigo = compile(fuente, { generate: 'server' }).js.code
  .replace(/^import\b[\s\S]*?;\n/gm, '')
  .replace('export default function', 'return function');
const runtime = await import(import.meta.resolve('svelte/internal/server'));

function mostrar(cargado: boolean, error: object | null, cargando = false) {
  const Tablero = new Function(
    '$', 'proyectos', 'tareasUI', 'tareasVisibles', 'armarTablero', 'filtrarTablero', 'onMount', 'Icono',
    codigo,
  )(
    runtime, { lista: [], cargado, cargando, error }, { error: null, cargando: false },
    () => [], armarTablero, filtrarTablero, () => {}, () => {},
  );
  return render(Tablero).body;
}

test('el tablero distingue carga fallida, proyectos vacíos y carga aún pendiente', () => {
  const fallido = mostrar(true, { tipo: 'sin_conexion' });
  expect(fallido).toContain('No se pudo confirmar si hay proyectos.');
  expect(fallido).toContain('Reintenta la carga desde Proyectos.');
  expect(fallido).not.toContain('Todavía no hay proyectos.');
  expect(fallido).not.toContain('Se muestran los últimos datos disponibles.');
  expect(mostrar(true, null)).toContain('Todavía no hay proyectos.');
  expect(mostrar(false, null)).toContain('Los proyectos aún no se han cargado.');
  const reintentando = mostrar(true, null, true);
  expect(reintentando).toContain('Actualizando proyectos y tareas…');
  expect(reintentando).not.toContain('Todavía no hay proyectos.');
});
