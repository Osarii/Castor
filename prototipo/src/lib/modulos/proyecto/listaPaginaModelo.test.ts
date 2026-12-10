import { expect, test } from 'bun:test';
import { contarTareasPendientes, estadoProyecto, ordenarProyectos, segmentosProyecto } from './listaPaginaModelo';

test('cuenta las tareas que necesitan atención y las que tienen error', () => {
  expect(contarTareasPendientes([])).toBe(0);
  expect(contarTareasPendientes([{ estado: 'necesita' }, { estado: 'error' }, { estado: 'lista' }])).toBe(2);
});

test('ordena proyectos por urgencia y mantiene el orden previo dentro del mismo grupo', () => {
  const proyectos = [
    { nombre: 'Vacío', tareas: [], integrado: false },
    { nombre: 'Terminado', tareas: [{ estado: 'hecha' }], integrado: true },
    { nombre: 'En curso', tareas: [{ estado: 'trabajando' }], integrado: false },
    { nombre: 'Error', tareas: [{ estado: 'error' }], integrado: true },
    { nombre: 'Aprobación', tareas: [{ estado: 'necesita' }], integrado: false },
  ];
  expect(ordenarProyectos(proyectos, p => estadoProyecto(p.tareas, p.integrado)).map(p => p.nombre))
    .toEqual(['Error', 'Aprobación', 'En curso', 'Terminado', 'Vacío']);
  expect(estadoProyecto(proyectos[3].tareas, true).texto).toBe('Te necesita');
  expect(estadoProyecto([], false).texto).toBe('Sin tareas');
});

test('cada fase conserva su identidad al verificarse y se distingue de las activas y bloqueadas', () => {
  const fases = [
    { id: 'primera', estado: 'en_curso' },
    { id: 'segunda', estado: 'bloqueada' },
    { id: 'tercera', estado: 'pendiente' },
  ] as const;
  const tarea = { id: 't', titulo: 'Entrega', objetivo: { tareas: fases } };
  const antes = segmentosProyecto([tarea]);
  expect(antes.map(f => f.tono)).toEqual(['activa', 'atencion', 'pendiente']);
  const despues = segmentosProyecto([{ ...tarea, objetivo: { tareas: [{ ...fases[0], estado: 'verificada' }, ...fases.slice(1)] } }]);
  expect(despues.map(f => f.id)).toEqual(antes.map(f => f.id));
  expect(despues.map(f => f.tono)).toEqual(['verificada', 'atencion', 'pendiente']);
  expect(segmentosProyecto([])).toEqual([]);
});
