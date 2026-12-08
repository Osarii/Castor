import { expect, test } from 'bun:test';
import { dirname, resolve } from 'node:path';
import { compile, parse } from 'svelte/compiler';
import ts from 'typescript';
import { estadosAntesDeInicializar } from './montajeVistaModelo';

test('detecta la regresión de Conversar en un callback de montaje y las lecturas directas', () => {
  expect(estadosAntesDeInicializar(`
usarCambioVista(() => detalle, () => coordinando ? 'coordinar' : seleccion);
const inicial = coordinando;
let coordinando = $state(false);`)).toEqual(['coordinando (línea 2)', 'coordinando (línea 3)']);
  expect(estadosAntesDeInicializar(`
let coordinando = $state(false);
usarCambioVista(() => detalle, () => coordinando ? 'coordinar' : seleccion);`)).toEqual([]);
  expect(estadosAntesDeInicializar(`
function alPulsar() { return coordinando; }
usarCambioVista((coordinando: boolean) => coordinando);
let coordinando = $state.raw(false);`)).toEqual([]);
  expect(estadosAntesDeInicializar(`
$effect.pre(() => { if (detalle) document.title = detalle; });
let detalle = $state.raw('');`)).toEqual(['detalle (línea 2)', 'detalle (línea 2)']);
});

test('las vistas registradas y sus componentes locales compilan sin leer $state antes de inicializarlo', async () => {
  const ruta = (relativa: string) => resolve(import.meta.dir, relativa);
  const pendientes = [
    ruta('cargadoresSecciones.ts'), ruta('../modulos/registro.ts'),
    ruta('../../App.svelte'), ruta('../modulos/chat/cargaVista.ts'),
  ];
  const revisados = new Set<string>();
  const fallos: string[] = [];
  for (const archivo of pendientes) {
    if (revisados.has(archivo)) continue;
    revisados.add(archivo);
    const fuente = await Bun.file(archivo).text();
    let importaciones = ts.preProcessFile(fuente, true, true).importedFiles.map(i => i.fileName);
    if (archivo.endsWith('.svelte')) {
      compile(fuente, { filename: archivo, generate: 'client' });
      const instancia = parse(fuente, { modern: true }).instance;
      if (instancia) {
        const inicio = fuente.indexOf('>', instancia.start) + 1;
        const fin = fuente.lastIndexOf('</script', instancia.end);
        for (const problema of estadosAntesDeInicializar(fuente.slice(inicio, fin))) fallos.push(`${archivo}: ${problema}`);
      }
      importaciones = [
        ...fuente.matchAll(/(?:\bfrom\s*|\bimport\s*(?:\(\s*)?)['"]([^'"]+\.svelte)['"]/g),
      ].map(m => m[1]);
    }
    for (const acceso of importaciones) {
      if (!acceso.endsWith('.svelte') || !(acceso.startsWith('$lib/') || acceso.startsWith('.'))) continue;
      const destino = acceso.startsWith('$lib/') ? ruta('../' + acceso.slice(5)) : resolve(dirname(archivo), acceso);
      if (!(await Bun.file(destino).exists()) && await Bun.file(destino + '.ts').exists()) continue;
      pendientes.push(destino);
    }
  }
  expect(revisados.size).toBeGreaterThan(20);
  expect(fallos).toEqual([]);
}, 30_000);
