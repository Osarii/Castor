import { expect, test } from 'bun:test';
import { limpiarErrorBiblioteca } from './catalogoServicio';
import { estadoTamanoInstalacion, MAX_ARCHIVOS_ELEMENTO, MAX_BYTES_ELEMENTO } from './instalacionLimitesModelo';

test('permite skills de 50 a 150 archivos y los límites inclusivos', () => {
  for (const archivosCantidad of [50, 100, 150, MAX_ARCHIVOS_ELEMENTO]) {
    expect(estadoTamanoInstalacion({ archivosCantidad, bytesTotales: MAX_BYTES_ELEMENTO }))
      .toEqual({ deshabilitado: false, etiqueta: '', motivo: '' });
  }
});

test('la tarjeta de 257 archivos avisa y deshabilita instalar con explicación', () => {
  const estado = estadoTamanoInstalacion({ archivosCantidad: 257 });
  expect(estado.deshabilitado).toBe(true);
  expect(estado.etiqueta).toBe('Demasiado grande para instalar (257 archivos)');
  expect(estado.motivo).toBe('Trae 257 archivos; el máximo es 256.');
});

test('bloquea más de 4 MiB conocidos aunque sean pocos archivos', () => {
  const estado = estadoTamanoInstalacion({ archivosCantidad: 20, bytesTotales: MAX_BYTES_ELEMENTO + 1 });
  expect(estado.deshabilitado).toBe(true);
  expect(estado.etiqueta).toContain('(20 archivos)');
  expect(estado.motivo).toContain('el máximo es 4 MiB');
});

test('permite revisar cuando el caché aún desconoce los bytes', () => {
  expect(estadoTamanoInstalacion({ archivosCantidad: 100, bytesTotales: null }).deshabilitado).toBe(false);
});

test('BIBLIOTECA_LIMITE llega a la tarjeta como texto llano', () => {
  const mensaje = 'Este elemento trae 300 archivos; el máximo es 256.';
  expect(limpiarErrorBiblioteca(new Error(`BIBLIOTECA_LIMITE: ${mensaje}`), 'Error')).toBe(mensaje);
  expect(limpiarErrorBiblioteca(`Error: BIBLIOTECA_LIMITE: ${mensaje}`, 'Error')).not.toContain('BIBLIOTECA_');
});

test('limpia códigos anidados y conserva el respaldo para errores vacíos', () => {
  expect(limpiarErrorBiblioteca('BIBLIOTECA_RED: BIBLIOTECA_ARCHIVO: No se pudo descargar.', 'Error'))
    .toBe('No se pudo descargar.');
  expect(limpiarErrorBiblioteca('BIBLIOTECA_LIMITE:', 'No se pudo instalar.')).toBe('No se pudo instalar.');
});
