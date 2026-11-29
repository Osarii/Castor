import { describe, expect, test } from 'bun:test';
import { fechaUtc, leerDatos, siguiente, vencer, type Automatizacion } from './modelo';

const primera = Date.parse('2026-11-29T12:30:00Z');
const base = (): Automatizacion => ({ id: 'a', titulo: 'Revisión', objetivo: 'o', primera, proxima: primera, frecuencia: 'diaria', pausada: false, historial: [] });

describe('calendario de automatizaciones', () => {
  test('UTC fijo, valida horas y fechas sin normalizar fechas imposibles', () => {
    expect(fechaUtc('2026-11-29', '12:30')).toBe(primera);
    for (const [f, h] of [['2026-02-30', '12:30'], ['2026-11-29', '25:00'], ['', '']]) expect(() => fechaUtc(f, h)).toThrow();
  });
  test('una vez, diaria y semanal siempre avanzan al futuro, sin bucles de recuperación', () => {
    const a = base();
    expect(siguiente(a, primera - 1)).toBe(primera);
    expect(siguiente(a, primera)).toBe(primera + 86400000);
    a.frecuencia = 'semanal';
    expect(siguiente(a, primera + 30 * 86400000)).toBe(primera + 35 * 86400000);
    a.frecuencia = 'una'; expect(siguiente(a, primera)).toBeNull();
  });
  test('cierre o suspensión de meses produce una solicitud, nunca una ráfaga', () => {
    const a = base(), ahora = primera + 100 * 86400000;
    expect(vencer(a, ahora)?.estado).toBe('pendiente');
    expect(a.historial).toHaveLength(1);
    expect(a.proxima).toBe(ahora + 86400000);
    expect(vencer(a, ahora)).toBeNull();
    expect(vencer(a, ahora + 86400000)).toBeNull();
    expect(a.historial).toHaveLength(1);
  });
  test('pausa no genera vencimientos y manual no altera la recurrencia', () => {
    const a = base(); a.pausada = true; expect(vencer(a, primera)).toBeNull();
    expect(vencer(a, primera, true)?.estado).toBe('pendiente');
    expect(a.proxima).toBe(primera);
  });
  test('recordatorio no crea aprobación, historial acotado, idempotencia al releer', () => {
    const a = base(); a.objetivo = null;
    for (let dia = 0; dia < 50; dia++) expect(vencer(a, primera + dia * 86400000)?.estado).toBe('avisada');
    expect(a.historial).toHaveLength(30);
    const copia = leerDatos(JSON.stringify([a]))[0];
    expect(vencer(copia, primera + 49 * 86400000)).toBeNull();
  });
  test('horario UTC no se desplaza durante el cambio de horario de verano', () => {
    const a = { primera: fechaUtc('2026-03-07', '09:00'), frecuencia: 'diaria' as const };
    expect(new Date(siguiente(a, fechaUtc('2026-03-08', '10:00'))!).toISOString()).toBe('2026-03-09T09:00:00.000Z');
  });
  test('almacén corrupto, duplicados y estados desconocidos fallan sin sobrescribir', () => {
    expect(leerDatos(null)).toEqual([]);
    for (const raw of ['{', '{}', JSON.stringify([base(), base()]), JSON.stringify([{ ...base(), frecuencia: 'otra' }]), JSON.stringify([{ ...base(), proxima: 'mañana' }])]) expect(() => leerDatos(raw)).toThrow();
  });
});
