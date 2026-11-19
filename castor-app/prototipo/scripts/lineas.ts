// Regla del proyecto: ningún archivo de código pasa de 950 líneas.
// Uso: bun run lineas   (falla con código 1 si alguno se pasa)
import { Glob } from 'bun';

const MAXIMO = 950;
const glob = new Glob('src/**/*.{ts,svelte,css,js}');
const filas: [string, number][] = [];

for await (const ruta of glob.scan('.')) {
  const texto = await Bun.file(ruta).text();
  filas.push([ruta, texto.split('\n').length]);
}

filas.sort((a, b) => b[1] - a[1]);
const pasados = filas.filter(([, n]) => n > MAXIMO);
console.log(`Archivos revisados: ${filas.length}. Más largo: ${filas[0]?.[0]} (${filas[0]?.[1]} líneas). Límite: ${MAXIMO}.`);
for (const [ruta, n] of pasados) console.error(`✗ ${ruta}: ${n} líneas`);
if (pasados.length) process.exit(1);
console.log('✓ Ninguno pasa del límite.');
