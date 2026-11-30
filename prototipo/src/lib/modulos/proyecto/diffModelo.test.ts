import { expect, test } from 'bun:test';
import { lineasDiff, paginaDiff, indexarComentarios, borradorComentarios, TANDA_DIFF, type ComentarioDiff } from './diffModelo';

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
