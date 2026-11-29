import { expect, test } from 'bun:test';
import { gruposArbol } from './arbolModelo';

const proyectos = [{ id: 'a', nombre: 'Diseño' }, { id: 'b', nombre: 'Vacío' }];
const tareas = [
  { proyecto: { id: 'a' }, titulo: 'Portada', estado: 'trabajando' as const },
  { proyecto: { id: 'a' }, titulo: 'Revisar', estado: 'necesita' as const },
  { proyecto: { id: 'a' }, titulo: 'Terminada', estado: 'hecha' as const },
];
test('incluye proyectos vacíos y conserva los conteos reales al filtrar', () => {
  expect(gruposArbol(proyectos, tareas, 'todas')).toHaveLength(2);
  const [grupo] = gruposArbol(proyectos, tareas, 'necesita');
  expect(grupo.tareas.map(t => t.titulo)).toEqual(['Revisar']);
  expect([grupo.total, grupo.trabajando, grupo.necesitan]).toEqual([3, 1, 1]);
  expect(gruposArbol(proyectos, tareas, 'trabajando')[0].tareas.map(t => t.titulo)).toEqual(['Portada']);
});
test('respeta el orden y no inventa tareas en proyectos vacíos', () => {
  expect(gruposArbol(proyectos, tareas, 'todas')[0].tareas).toEqual(tareas);
  expect(gruposArbol(proyectos, [], 'necesita')).toEqual([]);
});
