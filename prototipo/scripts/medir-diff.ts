// Medición SSR del marcado real: sin navegador ni servicios. El argumento es la vista anterior.
import { compile } from 'svelte/compiler';
import { render } from 'svelte/server';
import { mkdtemp, rm } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { pathToFileURL } from 'node:url';
import { paginaDiff, TANDA_DIFF } from '../src/lib/modulos/proyecto/diffModelo';

const raiz = resolve(import.meta.dir, '../src/lib/modulos/proyecto');
const temporal = await mkdtemp(join(tmpdir(), 'quimera-diff-'));
const modelo = pathToFileURL(join(raiz, 'diffModelo.ts')).href;
const parche = `@@ -1 +1,999 @@\n${Array.from({ length: 999 }, (_, i) => `+línea ${i}`).join('\n')}`;
const diffs = Array.from({ length: 10 }, (_, i) => ({
  corrida: `corrida-${i}`,
  archivos: Array.from({ length: 20 }, (_, j) => ({ path: `archivo-${j}.ts`, patch: parche, added_lines: 999, removed_lines: 0, truncated: false })),
}));

async function componente(nombre: string, fuente: string) {
  const salida = compile(fuente, { generate: 'server', filename: nombre }).js.code
    .replace(/(['"])(svelte(?:\/[^'"]*)?)\1/g, (_, _comilla, modulo) => JSON.stringify(import.meta.resolve(modulo)));
  const ruta = join(temporal, `${nombre}.mjs`);
  await Bun.write(ruta, salida);
  return { ruta: pathToFileURL(ruta).href, vista: (await import(ruta)).default };
}

function preparar(fuente: string, script: string) {
  return fuente.replace(/<script[^>]*>[\s\S]*?<\/script>/, `<script lang="ts">${script}</script>`);
}

function contar(html: string) {
  const articulos = html.match(/<article\b[\s\S]*?<\/article>/g) ?? [];
  return {
    archivos: articulos.length,
    lineas: (html.match(/class="linea /g) ?? []).length,
    elementos: articulos.reduce((n, a) => n + (a.match(/<[a-z][^>]*>/g) ?? []).length, 0),
  };
}

try {
  const archivo = await Bun.file(join(raiz, 'ArchivoDiff.svelte')).text();
  const padre = await Bun.file(join(raiz, 'DiffTarea.svelte')).text();
  for (const abierto of [false, true]) {
    const hijo = await componente(`Archivo-${abierto}`, preparar(archivo, `
      import { paginaDiff } from ${JSON.stringify(modelo)};
      let { archivo, ruta, comentarios, leer, abierto, texto, comentar, resolver } = $props();
      let expandido = ${abierto} && ruta === 'corrida-0:archivo-0.ts';
      const { lineas, total } = expandido ? paginaDiff(archivo.patch, ${TANDA_DIFF}) : { lineas: [], total: 0 };
      let limite = ${TANDA_DIFF}, cargando = false, error = '';
    `));
    const vista = await componente(`Diff-${abierto}`, preparar(padre, `
      import ArchivoDiff from ${JSON.stringify(hijo.ruta)};
      let { diffs } = $props();
      const objetivo = { id: 'medicion' }, idsPendientes = Array(10 - diffs.length);
      const totalArchivos = diffs.reduce((n, d) => n + d.archivos.length, 0);
      const comentarios = [], pendientes = [], indiceComentarios = new Map();
      const lector = { leer: () => {} };
      let abierto = '', texto = '', cargando = false, error = '', sinEvidencia = false, mostrarEntrega = false;
      function comentar() {} function resolver() {} function enviar() {} function cargarSiguiente() {} function Icono() {}
    `));
    for (const cantidad of [1, 10]) {
      const inicio = performance.now();
      const html = render(vista.vista, { props: { diffs: diffs.slice(0, cantidad) } }).body;
      if (contar(html).lineas !== (abierto ? TANDA_DIFF : 0)) throw new Error('Se pintaron líneas de archivos plegados o fuera del tope');
      console.log(JSON.stringify({ caso: `después: ${cantidad} corridas, ${abierto ? 'un archivo abierto' : 'plegados'}`, ...contar(html), msSSR: +(performance.now() - inicio).toFixed(2) }));
    }
  }
  if (Bun.argv[2]) {
    const anterior = await Bun.file(resolve(Bun.argv[2])).text();
    const vista = await componente('Diff-antes', preparar(anterior, `
      import { lineasDiff } from ${JSON.stringify(modelo)};
      let { diffs, comentarios } = $props();
      const objetivo = {}, pendientes = [], totalArchivos = 200;
      let abierto = '', texto = '', cargando = false, error = '', sinEvidencia = false;
      function comentar() {} function resolver() {} function enviar() {} function Icono() {} function EntregaPR() {}
    `));
    let filtros = 0;
    let comparaciones = 0;
    const comentarios = Array.from({ length: 200 }, (_, i) => ({ id: String(i), archivo: 'otra:ruta', ancla: 'n1', texto: 'Comentario de prueba', resuelto: false }));
    const contarFiltros = new Proxy(comentarios, { get(lista, clave, receptor) {
      if (clave !== 'filter') return Reflect.get(lista, clave, receptor);
      return (predicado: (c: typeof comentarios[number]) => boolean) => {
        filtros++;
        return lista.filter((c) => { comparaciones++; return predicado(c); });
      };
    } });
    const inicio = performance.now();
    const html = render(vista.vista, { props: { diffs, comentarios: contarFiltros } }).body;
    if (filtros !== 200_000 || comparaciones !== 40_000_000) throw new Error('El costo de comentarios cambió respecto de la vista anterior');
    console.log(JSON.stringify({ caso: 'antes: 10 corridas', ...contar(html), filtros, comparaciones, msSSR: +(performance.now() - inicio).toFixed(2) }));
  }
  const pagina = paginaDiff(parche, TANDA_DIFF);
  if (pagina.lineas.length !== 200 || pagina.total !== 1000) throw new Error('La medición no coincide con la tanda real');
} finally {
  await rm(temporal, { recursive: true, force: true });
}
