import { expect, test } from 'bun:test';
import { compile } from 'svelte/compiler';
import { render } from 'svelte/server';
import { getContext } from 'svelte';
import { armarTablero, filtrarTablero } from './tableroModelo';

// Renderiza la vista real con lecturas locales, sin navegador ni servicios.
async function compilar(ruta: string) {
  const fuente = await Bun.file(new URL(ruta, import.meta.url)).text();
  return compile(fuente, { generate: 'server' }).js.code
    .replace(/^import\b[\s\S]*?;\n/gm, '')
    .replace('export default function', 'return function');
}
const runtime = await import(import.meta.resolve('svelte/internal/server'));

const codigo = await compilar('./Tablero.svelte');
const Tarjeta = new Function('$', await compilar('../../ui/pagina/Tarjeta.svelte'))(runtime);
const EstadoVacio = new Function('$', 'Icono', await compilar('../../ui/EstadoVacio.svelte'))(runtime, () => {});
const PaginaHerramienta = new Function('$', 'BarraHerramientas', 'getContext', await compilar('../../ui/pagina/PaginaHerramienta.svelte'))(runtime, () => {}, getContext);
const ComoFunciona = new Function('$', await compilar('../../ui/pagina/ComoFunciona.svelte'))(runtime);

function mostrar(cargado: boolean, error: object | null, cargando = false) {
  const Tablero = new Function(
    '$', 'proyectos', 'tareasUI', 'tareasVisibles', 'armarTablero', 'filtrarTablero', 'onMount', 'Icono',
    'PaginaHerramienta', 'Tarjeta', 'TarjetaMetrica', 'EstadoVacio', 'ComoFunciona',
    codigo,
  )(
    runtime, { lista: [], cargado, cargando, error }, { error: null, cargando: false },
    () => [], armarTablero, filtrarTablero, () => {}, () => {},
    PaginaHerramienta, Tarjeta, () => {}, EstadoVacio, ComoFunciona,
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
