import { expect, test } from 'bun:test';
import { contarNoLeidas, estadoTarea, firmaTarea, ordenarSalto } from './tareasModelo';
import type { ObjetivoPersistente } from '$lib/servicios/objetivos';

const base = { id: 'a', titulo: 'Tarea', estado: 'pausado', revision_plan: 1, avisos: [], tareas: [], politica: {}, creado_en: '', pausado: true, cancelado: false, vencido: false, invocaciones_reservadas: 0 } as unknown as ObjetivoPersistente;

test('distingue trabajo, atención, cierre e inactividad usando el estado real', () => {
  expect(estadoTarea(base)).toBe('dormida');
  expect(estadoTarea({ ...base, estado: 'en_curso' })).toBe('trabajando');
  expect(estadoTarea({ ...base, estado: 'esperando_operador' })).toBe('necesita');
  expect(estadoTarea({ ...base, estado: 'verificado' })).toBe('hecha');
  expect(estadoTarea({ ...base, estado: 'cancelado' })).toBe('error');
});

test('la paleta prioriza atención, hechas e inactivas sin alterar el orden por pin', () => {
  const tareas = ['dormida', 'hecha', 'necesita', 'trabajando'].map((estado) => ({ estado: estado as ReturnType<typeof estadoTarea>, titulo: estado }));
  expect(ordenarSalto(tareas).map((t) => t.estado)).toEqual(['necesita', 'hecha', 'trabajando', 'dormida']);
  expect(ordenarSalto([...tareas, { estado: 'dormida' as const, titulo: 'Fijada', fijada: true }])[0].titulo).toBe('necesita');
});

test('cuenta solo firmas no vistas y detecta nueva actividad', () => {
  const firma = firmaTarea(base);
  expect(contarNoLeidas([{ id: 'a', firma }, { id: 'b', firma: 'nueva' }], { a: firma })).toBe(1);
  expect(contarNoLeidas([{ id: 'a', firma: firmaTarea({ ...base, estado: 'verificado' }) }], { a: firma })).toBe(1);
});
