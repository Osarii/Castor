import { expect, test } from 'bun:test';
import { avisoDetencion, corridaDetenida, hayCorridaDetenida, motivoCorrida, respondioTrasDespertar } from './corridaDetenida';
import type { PasoActividadRust } from '$lib/servicios/vistaFases';
import { estadoTarea, resumenTarea } from '$lib/estado/tareasModelo';
import type { ObjetivoPersistente, TareaObjetivo } from '$lib/servicios/objetivos';

test('el aviso de despertar solo se resuelve con salida nueva, sin plazo de 90 segundos', () => {
  const despertar = 10_800_000;
  const paso = (tipo: string, ts: number, cuerpo = 'byte') => ({ tipo, ts, cuerpo } as PasoActividadRust);
  expect(respondioTrasDespertar([], despertar)).toBe(false);
  expect(respondioTrasDespertar([paso('salida', despertar - 1)], despertar)).toBe(false);
  expect(respondioTrasDespertar([paso('archivo', despertar + 90_000), paso('fin', despertar + 120_000)], despertar)).toBe(false);
  expect(respondioTrasDespertar([paso('salida', despertar + 180_000, '')], despertar)).toBe(false);
  expect(respondioTrasDespertar([paso('salida', despertar + 180_000)], despertar)).toBe(true);
});

test('solo un resultado de silencio confirmado se presenta como detenido', () => {
  for (const estado of ['en_curso', 'pendiente', 'verificada', 'descartada'] as const) {
    expect(corridaDetenida({ estado, motivo: 'SILENCIO: prueba' })).toBe(false);
  }
  expect(corridaDetenida({ estado: 'parcial', motivo: 'Error de pruebas' })).toBe(false);
  expect(corridaDetenida({ estado: 'parcial', motivo: 'SILENCIO: prueba' })).toBe(true);
  expect(corridaDetenida({ estado: 'esperando_aprobacion', motivo: 'SILENCIO: prueba' })).toBe(true);
});

test('el aviso usa la hora local registrada y tolera datos anteriores o inválidos', () => {
  const ts = new Date(2026, 11, 2, 3, 27).getTime();
  expect(avisoDetencion({ motivo: `SILENCIO: [desde_ms=${ts}]` })).toBe('Esta corrida parece detenida desde las 03:27');
  expect(avisoDetencion({ motivo: 'SILENCIO: sin fecha' })).toBe('Esta corrida parece detenida');
  expect(avisoDetencion({ motivo: `SILENCIO: [desde_ms=${'9'.repeat(40)}]` })).toBe('Esta corrida parece detenida');
});

test('el chip y resumen dejan de anunciar trabajo; cancelar elimina el aviso', () => {
  const tarea = { estado: 'parcial', motivo: 'SILENCIO: prueba' } as TareaObjetivo;
  const objetivo = { estado: 'en_curso', tareas: [tarea], cancelado: false } as ObjetivoPersistente;
  expect(hayCorridaDetenida(objetivo)).toBe(true);
  expect(estadoTarea(objetivo)).toBe('necesita');
  expect(resumenTarea(objetivo)).toBe('Corrida detenida · Reanudar o Cancelar');
  expect(hayCorridaDetenida({ ...objetivo, cancelado: true })).toBe(false);
  expect(hayCorridaDetenida({ ...objetivo, tareas: [{ ...tarea, estado: 'pendiente', motivo: 'Reanudada explícitamente' }] })).toBe(false);
});


test('el motivo visible omite los marcadores técnicos y conserva otros errores', () => {
  expect(motivoCorrida('SILENCIO: El agente dejó de responder hace 20 min [desde_ms=1234]; requiere Reanudar o Cancelar')).toBe('El agente dejó de responder hace 20 min; requiere Reanudar o Cancelar');
  expect(motivoCorrida('Error de pruebas')).toBe('Error de pruebas');
});
