import { expect, test } from 'bun:test';
import { focoDeApps, type FilaApp } from './appsVistaModelo';

const app = (id: string, datos: Partial<FilaApp> = {}) => ({ id, claveEstado: 'verificada', requiereDecision: false, fechaReciente: 0, ...datos }) as FilaApp;

test('la portada muestra primero lo que te necesita, después lo que trabaja y la última usada', () => {
  const vieja = app('vieja', { fechaReciente: 1 }), nueva = app('nueva', { fechaReciente: 5 });
  const activa = app('activa', { claveEstado: 'trabajando' }), espera = app('espera', { requiereDecision: true });
  expect(focoDeApps([vieja, activa, espera], 'vieja', {})?.id).toBe('espera');
  expect(focoDeApps([vieja, activa], 'vieja', {})?.id).toBe('activa');
  expect(focoDeApps([vieja, nueva], 'vieja', {})?.id).toBe('vieja');
  expect(focoDeApps([vieja, nueva], '', {})?.id).toBe('nueva');
  expect(focoDeApps([vieja, nueva], 'borrada', { vieja: '2026-12-01T00:00:00Z' })?.id).toBe('vieja');
  expect(focoDeApps([], '', {})).toBeUndefined();
});
