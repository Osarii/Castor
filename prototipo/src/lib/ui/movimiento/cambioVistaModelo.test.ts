import { expect, test } from 'bun:test';
import { cambiosVigentes, demoraEsqueleto, duracionVista, entradaCola, entradasPorSesion, entradaTarjetas, esperaEsqueleto, retrasoFila } from './cambioVistaModelo';

test('la última fila animada de Hoy termina dentro de los 150 ms', () => {
  const { duracion, intervalo, limite } = entradaCola;
  expect(duracion + (limite - 1) * intervalo).toBeLessThanOrEqual(.15);
});

test('el esqueleto respeta el tiempo ya transcurrido desde la solicitud', () => {
  expect(demoraEsqueleto(0)).toBe(80);
  expect(demoraEsqueleto(79)).toBe(1);
  expect(demoraEsqueleto(80)).toBe(0);
  expect(demoraEsqueleto(130)).toBe(0);
});

test('las primeras ocho filas entran en orden solo cuando se alcanza el umbral', () => {
  expect(duracionVista * 1000).toBeLessThanOrEqual(150);
  expect(duracionVista * 1000).toBeGreaterThanOrEqual(120);
  expect(retrasoFila(0, esperaEsqueleto - 1, false)).toBeUndefined();
  expect(Array.from({ length: 9 }, (_, i) => Math.round((retrasoFila(i, 80, false) ?? -1) * 1000)))
    .toEqual([0, 25, 50, 75, 100, 125, 150, 175, -1000]);
  expect(retrasoFila(0, 1000, true)).toBeUndefined();
});

test('una navegación nueva y el desmontaje invalidan el trabajo anterior', () => {
  const cambios = cambiosVigentes();
  const primera = cambios.iniciar();
  const segunda = cambios.iniciar();
  expect(primera.aborted).toBe(true);
  expect(segunda.aborted).toBe(false);
  cambios.cancelar();
  expect(segunda.aborted).toBe(true);
  expect(cambios.iniciar().aborted).toBe(false);
});

test('la entrada escalonada de tarjetas dura <= 300 ms con intervalos de 20 a 40 ms', () => {
  const { duracion, intervalo, limite } = entradaTarjetas;
  expect(intervalo * 1000).toBeGreaterThanOrEqual(20);
  expect(intervalo * 1000).toBeLessThanOrEqual(40);
  expect(duracion + (limite - 1) * intervalo).toBeLessThanOrEqual(.3);
});

test('la entrada escalonada solo ocurre la primera vez por pantalla y se omite al reducir movimiento', () => {
  const sesion = entradasPorSesion();
  // Si los datos aún no están listos, no anima ni consume la primera entrada.
  expect(sesion.iniciar('lista-proyectos', false, false)).toBe(false);
  // Primera apertura real: anima.
  expect(sesion.iniciar('lista-proyectos', true, false)).toBe(true);
  // Actualizaciones de datos o reaperturas en la misma sesión: no anima.
  expect(sesion.iniciar('lista-proyectos', true, false)).toBe(false);
  // Otra pantalla en la misma sesión sí anima la primera vez.
  expect(sesion.iniciar('agentes', true, false)).toBe(true);
  expect(sesion.iniciar('agentes', true, false)).toBe(false);
  // Con reducir movimiento activo, nunca anima.
  expect(sesion.iniciar('navegador', true, true)).toBe(false);
  expect(sesion.iniciar('navegador', true, false)).toBe(false);
});
