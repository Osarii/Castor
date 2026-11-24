import { expect, test } from 'bun:test';
import { lineasDiff } from './diffModelo';

test('ancla comentarios a líneas viejas y nuevas incluso con varios bloques', () => {
  const lineas = lineasDiff('@@ -4,2 +8,2 @@\n-a\n+b\n c\n@@ -20 +30 @@\n-d\n+e');
  expect(lineas.map((l) => l.ancla)).toEqual(['h0', 'a4', 'n8', 'n9', 'h4', 'a20', 'n30']);
});
