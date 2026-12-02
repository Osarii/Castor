import { expect, test } from 'bun:test';
import { filtrar, repositorioProyecto, type Nota } from './modelo';
test('no analiza un contexto de chat sin proyecto vigente y conserva la carpeta del proyecto', () => {
  expect(repositorioProyecto(undefined, '/proyecto-eliminado')).toBe('');
  expect(repositorioProyecto({ repo: '/actual' }, '/anterior')).toBe('/actual');
  expect(repositorioProyecto({}, '/local')).toBe('/local');
  expect(repositorioProyecto({})).toBe('');
});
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
test('oculta lecciones caducadas sin ocultar notas anteriores ni mutarlas', () => {
  const notas: Nota[] = [
    { id: '1', tipo: 'leccion', texto: 'Fallo de pruebas', tarea: 'uno', archivos: [], caduca: 100 },
    { id: '2', tipo: 'leccion', texto: 'Fallo de auditoría', tarea: 'dos', archivos: [], caduca: 101 },
    { id: '3', tipo: 'decision', texto: 'Nota anterior', tarea: 'tres', archivos: [] },
  ];
  expect(filtrar(notas, '', '', 100).map(n => n.id)).toEqual(['3', '2']);
  expect(filtrar(notas, 'leccion', 'auditoría', 100).map(n => n.id)).toEqual(['2']);
  expect(notas).toHaveLength(3);
});
