import { readFile } from 'node:fs/promises';

export function resumir(filas) {
  const media = (xs) => (xs.reduce((a, b) => a + b, 0) / xs.length).toFixed(1);
  const celda = (xs) => `${media(xs)} (${Math.min(...xs)}–${Math.max(...xs)})`;
  const lineas = ['| Condición | Corridas | Entrada | Caché | Salida | Total | Intentos | Segundos | Cumplimiento | Raw |', '|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|'];
  for (const condicion of ['A', 'B', 'C']) {
    const f = filas.filter(x => x.condicion === condicion);
    if (!f.length) continue;
    lineas.push(`| ${condicion} | ${f.length} | ${celda(f.map(x => x.entrada))} | ${celda(f.map(x => x.cache))} | ${celda(f.map(x => x.salida))} | ${celda(f.map(x => x.entrada + x.salida))} | ${celda(f.map(x => typeof x.intentos === 'number' ? x.intentos : 3))} | ${celda(f.map(x => x.segundos))} | ${f.filter(x => x.cumple).length}/${f.length} | ${f.reduce((n, x) => n + x.raw, 0)} |`);
  }
  return lineas.join('\n');
}

if (import.meta.main) {
  const ruta = process.argv[2] || process.env.SP_PRUEBA_RESULTADOS;
  if (!ruta) throw new Error('Indica la ruta del JSONL');
  console.log(resumir((await readFile(ruta, 'utf8')).trim().split('\n').map(JSON.parse)));
}
