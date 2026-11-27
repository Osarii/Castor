import { expect, test } from 'bun:test';
import { compararVersiones, validarManifiesto } from './actualizaciones.svelte';

test('compara versiones SemVer, incluidos preestrenos y metadatos', () => {
  expect(compararVersiones('0.2.0', '0.1.9')).toBe(1);
  expect(compararVersiones('1.0.0-alpha.2', '1.0.0-alpha.10')).toBe(-1);
  expect(compararVersiones('1.0.0-alpha-beta', '1.0.0-alpha-gamma')).toBe(-1);
  expect(compararVersiones('1.0.0', '1.0.0-rc.1')).toBe(1);
  expect(compararVersiones('1.0.0+dos', '1.0.0+uno')).toBe(0);
});

test('rechaza versiones y archivos no confiables', () => {
  expect(validarManifiesto({ version: '0.2.0', archivo: 'quimera-0.2.0.apk', notas: 'Cambios' })).toEqual({
    version: '0.2.0', archivo: 'quimera-0.2.0.apk', notas: 'Cambios'
  });
  for (const archivo of ['../quimera-0.2.0.apk', 'https://otro.test/a.apk', 'carpeta/a.apk', 'a.apk?x=1', 'a.zip', 'castor-0.2.0.apk', 'quimera-0.2.1.apk']) {
    expect(validarManifiesto({ version: '0.2.0', archivo, notas: '' })).toBeNull();
  }
  for (const version of ['1.0', '01.0.0', '1.0.0-01', '1.0.0+']) {
    expect(validarManifiesto({ version, archivo: 'quimera-0.2.0.apk', notas: '' })).toBeNull();
  }
  expect(validarManifiesto({ version: '0.2.0', archivo: 'quimera-0.2.0.apk', notas: {} })).toBeNull();
});
