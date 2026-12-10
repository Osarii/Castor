// Regla del proyecto: ningún archivo de código pasa de 950 líneas.
// Uso: bun run lineas   (falla con código 1 si alguno se pasa)
import { Glob } from 'bun';
import { readdir } from 'node:fs/promises';
import { join } from 'node:path';

const MAXIMO = 950;

async function* archivosRust(raiz: string, carpeta: string): AsyncGenerator<string> {
  for (const entrada of await readdir(join(raiz, carpeta), { withFileTypes: true })) {
    if (entrada.name === 'target') continue;
    const ruta = join(carpeta, entrada.name);
    if (entrada.isDirectory()) yield* archivosRust(raiz, ruta);
    else if (entrada.isFile() && entrada.name.endsWith('.rs')) yield ruta;
  }
}

export async function* archivosCodigo(raiz = '.'): AsyncGenerator<string> {
  yield* new Glob('src/**/*.{ts,svelte,css,js}').scan(raiz);
  yield* new Glob('puente/**/*.ts').scan(raiz);
  for (const entrada of await readdir(raiz, { withFileTypes: true })) {
    if (entrada.isDirectory() && ['src-tauri', 'fiber-rs', 'servidor-rs', 'dependencias-rs'].includes(entrada.name)) {
      yield* archivosRust(raiz, entrada.name);
    }
  }
}

if (import.meta.main) {
  const filas: [string, number][] = [];

  for await (const ruta of archivosCodigo()) {
    const texto = await Bun.file(ruta).text();
    filas.push([ruta, texto.split('\n').length]);
  }

  filas.sort((a, b) => b[1] - a[1]);
  const pasados = filas.filter(([, n]) => n > MAXIMO);
  console.log(`Archivos revisados: ${filas.length}. Más largo: ${filas[0]?.[0]} (${filas[0]?.[1]} líneas). Límite: ${MAXIMO}.`);
  for (const [ruta, n] of pasados) console.error(`✗ ${ruta}: ${n} líneas`);
  if (pasados.length) process.exit(1);
  console.log('✓ Ninguno pasa del límite.');
}
