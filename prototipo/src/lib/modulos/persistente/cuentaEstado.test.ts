import { expect, test } from 'bun:test';
import { etiquetaSesion } from './cuentaEstado';

test('no confunde sesión ausente con comprobación imposible o CLI ausente', () => {
  const base = { sesion_iniciada: false, detalle: 'Gravity no ofrece estado de sesión' };
  expect(etiquetaSesion({ ...base, estado_sesion: 'no_comprobable' })).toBe('No se puede comprobar');
  expect(etiquetaSesion({ ...base, estado_sesion: 'error_de_ejecucion' })).toBe('No se puede comprobar');
  expect(etiquetaSesion({ ...base, estado_sesion: 'no_instalado' })).toBe('No está instalado');
  expect(etiquetaSesion({ ...base, estado_sesion: 'sin_sesion' })).toBe('Sin sesión iniciada');
  expect(etiquetaSesion({ ...base, sesion_iniciada: true, estado_sesion: 'sesion_activa' })).toBe('Sesión iniciada');
  expect(etiquetaSesion(base)).toBe('No se puede comprobar');
});
