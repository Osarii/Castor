import { expect, test } from 'bun:test';
import { filtrar, type Nota } from './modelo';
test('filtra por tipo, texto, tarea y archivo sin cambiar el orden guardado', () => {
  const notas: Nota[] = [
    { id: '1', tipo: 'avance', texto: 'Cambio local', tarea: 'tarea-uno', archivos: ['src/panel.ts'] },
    { id: '2', tipo: 'decision', texto: 'Decisión útil', tarea: 'tarea-dos', archivos: [] },
  ];
  expect(filtrar(notas, '', '').map(n => n.id)).toEqual(['2', '1']);
  expect(filtrar(notas, 'decision', ' ÚTIL ').map(n => n.id)).toEqual(['2']);
  expect(filtrar(notas, '', 'panel').map(n => n.id)).toEqual(['1']);
  expect(filtrar(notas, 'avance', 'tarea-dos')).toEqual([]);
  expect(notas[0].id).toBe('1');
});
