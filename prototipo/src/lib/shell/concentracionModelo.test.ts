import { expect, test } from 'bun:test';
import { actualizarSesion, iniciarSesion, leerHistorialConcentracion, prepararSesion, relojSesion } from './concentracionModelo';

test('pausa y reanuda conservando milisegundos, y registra el vencimiento una vez', () => {
  const inicial = iniciarSesion(prepararSesion(5), 1_000);
  const pausa = actualizarSesion(inicial, 2_250, true);
  expect(relojSesion(pausa.sesion.restante)).toBe('04:59');
  expect(pausa.sesion).toMatchObject({ estado: 'pausada', vence: null, restante: 298_750 });
  const activa = iniciarSesion(pausa.sesion, 5_000);
  const cierre = actualizarSesion(activa, 400_000, true);
  expect(cierre.registro).toEqual({ fin: 303_750, minutos: 5 });
  expect(relojSesion(cierre.sesion.restante)).toBe('00:00');
  expect(actualizarSesion(cierre.sesion, 500_000).registro).toBeUndefined();
  expect(iniciarSesion(cierre.sesion, 500_000).restante).toBe(300_000);
});

test('valida el historial local y ordena del cierre más reciente al más antiguo', () => {
  expect(leerHistorialConcentracion('[{"fin":12,"minutos":5},{"fin":15,"minutos":25}]').map(s => s.fin)).toEqual([15, 12]);
  expect(() => leerHistorialConcentracion('[{"fin":12,"minutos":0}]')).toThrow();
  expect(() => leerHistorialConcentracion('{}')).toThrow();
});
