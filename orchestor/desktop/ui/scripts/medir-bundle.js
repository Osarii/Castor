import assert from 'node:assert/strict';
import { readdir, readFile } from 'node:fs/promises';
import { gzipSync } from 'node:zlib';

const carpeta = new URL('../dist/assets/', import.meta.url);
const archivos = (await readdir(carpeta)).filter(n => /\.(js|css)$/.test(n)).sort();
const chunks = await Promise.all(archivos.map(async archivo => {
  const contenido = await readFile(new URL(archivo, carpeta));
  assert(!contenido.includes('skill-ejemplo'), 'Los ejemplos no deben entrar en producción');
  return { archivo, bytes: contenido.length, gzip: gzipSync(contenido).length };
}));
const entrada = chunks.filter(c => c.archivo.startsWith('index-'));
assert(entrada.some(c => c.archivo.endsWith('.js')) && entrada.some(c => c.archivo.endsWith('.css')), 'Compilá la interfaz antes de medir');
const entradaGzip = entrada.reduce((n, c) => n + c.gzip, 0);
assert(entradaGzip < 150_000, `La entrada excede 150 kB gzip: ${entradaGzip}`);
console.log(JSON.stringify({ compresion: 'gzip, nivel 6', entradaGzip, chunks }, null, 2));
