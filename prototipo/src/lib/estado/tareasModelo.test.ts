import { describe, expect, test } from 'bun:test';
import { contarNoLeidas, estadoTarea, firmaTarea, ordenarSalto, siguienteQueNecesita, pasoSiguiente, resumenTarea, type EstadoTarjeta } from './tareasModelo';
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

describe('siguienteQueNecesita', () => {
  const t = (id: string, estado: EstadoTarjeta) => ({ id, estado });
  test('da la vuelta en ciclo y salta las que no necesitan', () => {
    const lista = [t('a', 'necesita'), t('b', 'trabajando'), t('c', 'necesita')];
    expect(siguienteQueNecesita(lista, 'a')?.id).toBe('c');
    expect(siguienteQueNecesita(lista, 'c')?.id).toBe('a');
    expect(siguienteQueNecesita(lista, 'b')?.id).toBe('c');
    expect(siguienteQueNecesita(lista, null)?.id).toBe('a');
  });
  test('devuelve null si ninguna necesita', () => {
    expect(siguienteQueNecesita([t('a', 'hecha')], 'a')).toBeNull();
    expect(siguienteQueNecesita([], null)).toBeNull();
  });
});
describe('pasoSiguiente', () => {
  test('una tarea que necesita fuera de Fases ofrece abrir Fases', () => {
    const p = pasoSiguiente('necesita', 'chat');
    expect(p.accion).toBe('fases');
    expect(p.texto).toContain('cuota');
  });
  test('dentro de Fases no repite el botón, la decisión vive en la fase', () => {
    expect(pasoSiguiente('necesita', 'fases').accion).toBeNull();
  });
  test('trabajando no pide nada y hecha lleva al diff', () => {
    expect(pasoSiguiente('trabajando', 'chat').accion).toBeNull();
    expect(pasoSiguiente('hecha', 'chat').accion).toBe('diff');
  });
});

describe('resumenTarea', () => {
  const fase = (estado: string, extra = {}) => ({ id: 'x', criterio: 'Formulario de pago', estado, intentos: 0, intentos_agente: 0, intentos_totales: 0, depende_de: [], revision_manual: false, archivos_aceptacion: [], agentes: ['codex'], motivo: '', ...extra });
  test('nombra la fase que espera aprobación sin mostrar ids', () => {
    const o = { ...base, estado: 'esperando_operador', tareas: [fase('verificada'), fase('esperando_aprobacion')] } as unknown as ObjetivoPersistente;
    expect(resumenTarea(o)).toBe('Aprobar fase 2 de 2 · Formulario de pago');
  });
  test('explica el fallo con el motivo real', () => {
    const o = { ...base, estado: 'pausado', tareas: [fase('fallida', { motivo: '2 pruebas en rojo' })] } as unknown as ObjetivoPersistente;
    expect(resumenTarea(o)).toBe('Falló la fase: 2 pruebas en rojo');
  });
  test('dice qué agente trabaja', () => {
    const o = { ...base, estado: 'en_curso', tareas: [fase('en_curso')] } as unknown as ObjetivoPersistente;
    expect(resumenTarea(o)).toBe('codex trabaja en la fase · Formulario de pago');
  });
});
