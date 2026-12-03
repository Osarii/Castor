import { expect, test } from 'bun:test';
import { gruposArbol } from './arbolModelo';

test('la ventana principal ya no monta árbol, riel ni barras: solo el escritorio de ventanas', async () => {
  // Decisión del equipo (commit 2b75ac90): la navegación lateral y las barras salen del shell principal.
  const fuente = await Bun.file(new URL('./Ventana.svelte', import.meta.url)).text();
  expect(fuente).not.toMatch(/mostrarArbol|barra-superior|barra-inferior|\{@render (titulo|riel|arbol|escritorioBarra)/);
  const app = await Bun.file(new URL('../../App.svelte', import.meta.url)).text();
  expect(app).toContain('<Ventana />');
  expect(app).not.toMatch(/<(BarraTitulo|Arbol|Riel|BarraEscritorio|EntradaAsistente)\b/);
});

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
