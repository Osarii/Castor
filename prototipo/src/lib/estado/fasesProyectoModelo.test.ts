import { expect, test } from 'bun:test';
import { resolverTareaFases, ultimaActividadFases, type TareaFases } from './fasesProyectoModelo';

export function tareaFases(id: string, estado: TareaFases['estado'] = 'dormida', fecha = '2026-12-01', proyecto = 'p'): TareaFases {
  return {
    id, estado, proyecto: { id: proyecto } as TareaFases['proyecto'],
    objetivo: { id, titulo: id, estado: 'pausado', tareas: [], avisos: [], revision_plan: 1,
      creado_en: fecha, politica: { modo: 'supervisado', intentos_por_agente: 1, intentos_totales: 1, sustituciones: 0, estancamiento: 1 },
      pausado: true, cancelado: false, vencido: false, invocaciones_reservadas: 0 },
  };
}

test('Fases resuelve la única tarea del proyecto y no toma las de otro proyecto', () => {
  expect(resolverTareaFases([tareaFases('otra', 'trabajando', '', 'otro'), tareaFases('unica')], 'p')).toBe('unica');
  expect(resolverTareaFases([], 'p')).toBeNull();
});

test('Fases prioriza en curso, atención y luego la actividad más reciente', () => {
  const reposo = tareaFases('reposo', 'dormida', '2026-12-10');
  const atencion = tareaFases('atencion', 'necesita', '2026-12-05');
  const curso = tareaFases('curso', 'trabajando');
  expect(resolverTareaFases([reposo, atencion, curso], 'p')).toBe('curso');
  expect(resolverTareaFases([reposo, atencion], 'p')).toBe('atencion');
  expect(resolverTareaFases([tareaFases('vieja'), reposo], 'p')).toBe('reposo');
  expect(resolverTareaFases([curso, tareaFases('curso-nueva', 'trabajando', '2026-12-03')], 'p')).toBe('curso-nueva');
});

test('una fase en curso prima aunque otra fase de la misma tarea requiera atención', () => {
  const mixta = tareaFases('mixta', 'necesita');
  mixta.objetivo.tareas = [{ estado: 'en_curso' }] as typeof mixta.objetivo.tareas;
  expect(resolverTareaFases([tareaFases('atencion', 'necesita', '2026-12-10'), mixta], 'p')).toBe('mixta');
  expect(resolverTareaFases([tareaFases('reposo'), tareaFases('fallo', 'error')], 'p')).toBe('fallo');
});

test('la elección válida prima sobre actividad y una elección eliminada tiene respaldo', () => {
  const tareas = [tareaFases('reposo'), tareaFases('curso', 'trabajando')];
  expect(resolverTareaFases(tareas, 'p', 'reposo')).toBe('reposo');
  expect(resolverTareaFases(tareas, 'p', 'eliminada')).toBe('curso');
});

test('la fecha incluye integración y mensajes editados, e ignora fechas inválidas', () => {
  const t = tareaFases('modificada');
  t.objetivo.tareas = [{ integrada_en: '2026-12-03' }] as typeof t.objetivo.tareas;
  t.objetivo.mensajes = [{ creado: 'inválida', editado: '2026-12-09' }] as typeof t.objetivo.mensajes;
  expect(ultimaActividadFases(t)).toBe(Date.parse('2026-12-09'));
  const tareas = [tareaFases('nueva', 'dormida', '2026-12-05'), t];
  expect(resolverTareaFases(tareas, 'p')).toBe('modificada');
  expect(resolverTareaFases(tareas, 'p', null, new Map([['nueva', Date.parse('2026-12-10')]]))).toBe('nueva');
});
