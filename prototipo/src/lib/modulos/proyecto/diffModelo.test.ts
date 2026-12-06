import { expect, test } from 'bun:test';
import { agruparArchivos, esBinario, esGenerado, lineasDiff, miniaturaSvg, paginaDiff, indexarComentarios, borradorComentarios, TANDA_DIFF, type ComentarioDiff } from './diffModelo';

function archivo(path: string, patch = '', added_lines = 0, removed_lines = 0) {
  return { path, patch, added_lines, removed_lines };
}

test('agrupa por carpeta completa y conserva archivos de distintas corridas', () => {
  const origen = archivo('src/ui/Barra.svelte');
  const otraCorrida = { ...origen, corrida: 'otra' };
  const readme = archivo('README.md');
  const imagen = archivo('public/logo.svg');
  const binario = archivo('datos.unknown', 'GIT binary patch');
  const generado = archivo('app/dist/logo.png');
  expect(agruparArchivos([origen, imagen, readme, otraCorrida, generado, binario])).toEqual({
    carpetas: [['', [readme]], ['src/ui', [origen, otraCorrida]]],
    imagenes: [imagen, binario],
    generados: [generado],
  });
});

test('distingue resúmenes binarios del motor, parches antiguos y cambios de metadatos', () => {
  expect(esBinario(archivo('fuente.otf', 'fuente.otf | +? / −? | 24 bytes | blob Git abc'))).toBe(true);
  expect(esBinario(archivo('datos.xyz', 'Binary files a/datos.xyz and b/datos.xyz differ'))).toBe(true);
  expect(esBinario(archivo('logo.PNG'))).toBe(true);
  expect(esBinario(archivo('logo.svg', '@@ -1 +1 @@', 1, 1))).toBe(false);
  expect(esBinario(archivo('script.sh', 'old mode 100644\nnew mode 100755'))).toBe(false);
  expect(esBinario(archivo('src.ts', '@@ -0 +1 @@\n+GIT binary patch', 1))).toBe(false);
  expect(['web/dist/app.js', 'sub/bun.lock', 'package-lock.json', 'yarn.lock'].every(esGenerado)).toBe(true);
  expect(['src/distrito/app.js', 'docs/yarn.lock.md', 'public/logo.png'].some(esGenerado)).toBe(false);
});

test('la miniatura SVG requiere un archivo nuevo con su parche completo', () => {
  const svg = '<svg xmlns="http://www.w3.org/2000/svg"></svg>';
  const imagen = { ...archivo('logo.svg', `new file mode 100644\n@@ -0,0 +1 @@\n+${svg}`, 1), truncated: false };
  expect(miniaturaSvg(imagen)).toBe(`data:image/svg+xml;charset=utf-8,${encodeURIComponent(svg)}`);
  expect(miniaturaSvg({ ...imagen, truncated: true })).toBe('');
  expect(miniaturaSvg({ ...imagen, added_lines: 3 })).toBe('');
});

test('ancla comentarios a líneas viejas y nuevas incluso con varios bloques', () => {
  const lineas = lineasDiff('@@ -4,2 +8,2 @@\n-a\n+b\n c\n@@ -20 +30 @@\n-d\n+e');
  expect(lineas.map((l) => l.ancla)).toEqual(['h0', 'a4', 'n8', 'n9', 'h4', 'a20', 'n30']);
});

test('mostrar más conserva todas las anclas, incluidos encabezados y líneas quitadas', () => {
  const patch = `@@ -4 +8 @@\n-a\n+b\n${' c\n'.repeat(450)}@@ -90 +600 @@\n-fin\n+final`;
  const todas = lineasDiff(patch);
  for (const limite of [TANDA_DIFF, TANDA_DIFF * 2, TANDA_DIFF * 3]) {
    const pagina = paginaDiff(patch, limite);
    expect(pagina.lineas).toEqual(todas.slice(0, limite));
    expect(pagina.total).toBe(todas.length);
  }
  expect(paginaDiff('', TANDA_DIFF).lineas).toEqual(lineasDiff(''));
});

test('indexa una vez sin mezclar corridas, archivos, anclas ni comentarios resueltos', () => {
  const comentarios: ComentarioDiff[] = [
    { id: '1', archivo: 'run:a.ts', ancla: 'n8', texto: 'Revisar', resuelto: false },
    { id: '2', archivo: 'run:a.ts', ancla: 'n8', texto: 'Resuelto', resuelto: true },
    { id: '3', archivo: 'otra:a.ts', ancla: 'n8', texto: 'Otra corrida', resuelto: false },
    { id: '4', archivo: 'run:a.ts', ancla: 'a8', texto: 'Quitada', resuelto: false },
  ];
  const indice = indexarComentarios(comentarios);
  expect(indice.get('run:a.ts')?.get('n8')).toEqual(comentarios.slice(0, 2));
  expect(indice.get('otra:a.ts')?.get('n8')).toEqual([comentarios[2]]);
  expect(indice.get('run:a.ts')?.get('a8')).toEqual([comentarios[3]]);
  expect(indice.get('ausente')).toBeUndefined();
  expect(borradorComentarios('Tarea', comentarios)).toBe('Revisa estos comentarios del diff de «Tarea»:\n\n- run:a.ts:n8: Revisar\n- otra:a.ts:n8: Otra corrida\n- run:a.ts:a8: Quitada');
  expect(indexarComentarios([]).size).toBe(0);
});
