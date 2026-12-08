import { describe, expect, test } from 'bun:test';
import { presentarVentana } from './modelo';

const ahora = Date.UTC(2026, 10, 29, 12);

describe('ventanas de suscripción', () => {
  test.each([0, 100, 37.5])('conserva %s usado y calcula su restante', (usado) => {
    const vista = presentarVentana({ usedPercent: usado }, ahora);
    expect(vista.usado).toBe(usado);
    expect(vista.restante).toBe(100 - usado);
  });

  test.each([undefined, null, -1, 101, NaN, Infinity, -Infinity])('no fabrica saldo con %s', (usado) => {
    const vista = presentarVentana({ usedPercent: usado }, ahora);
    expect(vista.usado).toBeNull();
    expect(vista.restante).toBeNull();
  });

  test('ventana y duración ausentes no inventan sesión ni semana', () => {
    expect(presentarVentana(null, ahora).restante).toBeNull();
    expect(presentarVentana(undefined, ahora).duracion).toBe('Sin dato');
    expect(presentarVentana({ windowDurationMins: 300 }, ahora).duracion).toBe('300 min');
    expect(presentarVentana({ windowDurationMins: 10080 }, ahora).duracion).toBe('10.080 min');
    for (const duracion of [null, 0, -1, NaN, Infinity]) {
      expect(presentarVentana({ windowDurationMins: duracion }, ahora).duracion).toBe('Sin dato');
    }
  });

  test('convierte segundos a fecha local sin tratarlos como milisegundos', () => {
    const segundos = ahora / 1000 + 3600;
    const vista = presentarVentana({ resetsAt: segundos }, ahora);
    expect(vista.reinicio).toBe(new Date(segundos * 1000).toLocaleString('es-CR'));
    expect(vista.reinicio).not.toBe(new Date(segundos).toLocaleString('es-CR'));
    expect(vista.reinicioPasado).toBe(false);
  });

  test('un reinicio pasado o justo ahora no modifica el saldo', () => {
    for (const segundos of [ahora / 1000 - 1, ahora / 1000, 0]) {
      const vista = presentarVentana({ usedPercent: 100, resetsAt: segundos }, ahora);
      expect(vista.reinicioPasado).toBe(true);
      expect(vista.restante).toBe(0);
    }
  });

  test.each([undefined, null, NaN, Infinity, -1, 8.64e12 + 1, Number.MAX_VALUE])('rechaza fecha ausente o inválida: %s', (segundos) => {
    const vista = presentarVentana({ resetsAt: segundos }, ahora);
    expect(vista.reinicio).toBe('Sin dato');
    expect(vista.reinicioPasado).toBe(false);
  });
});
