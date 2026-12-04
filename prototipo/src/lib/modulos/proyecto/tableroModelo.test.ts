import { expect, test } from 'bun:test';
import type { EstadoTarjeta } from '$lib/estado/tareasModelo';
import type { TareaObjetivo } from '$lib/modulos/persistente/contrato';
import { contarTareas, faseViva, filtrarTareas } from './tableroModelo';

test('cuenta por estado y filtra sin perder las tareas con error al quitar el filtro', () => {
  const tareas: { id: string; estado: EstadoTarjeta }[] = [
    { id: 'a', estado: 'necesita' },
    { id: 'b', estado: 'trabajando' },
    { id: 'c', estado: 'necesita' },
    { id: 'd', estado: 'error' },
  ];
  expect(contarTareas(tareas)).toEqual({ necesita: 2, trabajando: 1, hecha: 0, error: 1, dormida: 0 });
  expect(filtrarTareas(tareas, 'necesita').map(t => t.id)).toEqual(['a', 'c']);
  expect(filtrarTareas(tareas, 'hecha')).toEqual([]);
  expect(filtrarTareas(tareas, null)).toEqual(tareas);
});

const fase = (estado: TareaObjetivo['estado'], revision_manual = false, intentos = 0) => ({ estado, revision_manual, intentos });

test('destaca la fase activa, la que requiere revisión o la que falló', () => {
  const fases = [fase('verificada'), fase('en_curso'), fase('esperando_aprobacion'), fase('fallida')];
  expect(faseViva(fases, 'trabajando')).toBe(1);
  expect(faseViva(fases, 'necesita')).toBe(2);
  expect(faseViva(fases, 'error')).toBe(3);
  expect(faseViva(fases, 'dormida')).toBe(-1);
  expect(faseViva([], 'necesita')).toBe(-1);
});

test('una fase pendiente solo se destaca para revisión manual antes del primer intento', () => {
  const fases = [fase('pendiente'), fase('pendiente', true, 1), fase('pendiente', true)];
  expect(faseViva(fases, 'necesita')).toBe(2);
});
