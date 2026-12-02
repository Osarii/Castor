import { expect, test } from 'bun:test';
import { compararVersiones, validarManifiesto } from './actualizacionesModelo';

test('compara versiones SemVer, incluidos preestrenos y metadatos', () => {
  expect(compararVersiones('0.2.0', '0.1.9')).toBe(1);
  expect(compararVersiones('1.0.0-alpha.2', '1.0.0-alpha.10')).toBe(-1);
  expect(compararVersiones('1.0.0-alpha-beta', '1.0.0-alpha-gamma')).toBe(-1);
  expect(compararVersiones('1.0.0', '1.0.0-rc.1')).toBe(1);
  expect(compararVersiones('1.0.0+dos', '1.0.0+uno')).toBe(0);
});

test('rechaza versiones y archivos no confiables', () => {
  expect(validarManifiesto({ version: '0.2.0', archivo: 'quimera-0.2.0.apk', notas: 'Cambios', sha256: 'a'.repeat(64), firma: 'firma' })).toEqual({
    version: '0.2.0', archivo: 'quimera-0.2.0.apk', notas: 'Cambios', sha256: 'a'.repeat(64), firma: 'firma'
  });
  for (const archivo of ['../quimera-0.2.0.apk', 'https://otro.test/a.apk', 'carpeta/a.apk', 'a.apk?x=1', 'a.zip', 'castor-0.2.0.apk', 'quimera-0.2.1.apk']) {
    expect(validarManifiesto({ version: '0.2.0', archivo, notas: '', sha256: 'a'.repeat(64), firma: 'firma' })).toBeNull();
  }
  for (const version of ['1.0', '01.0.0', '1.0.0-01', '1.0.0+']) {
    expect(validarManifiesto({ version, archivo: 'quimera-0.2.0.apk', notas: '', sha256: 'a'.repeat(64), firma: 'firma' })).toBeNull();
  }
  expect(validarManifiesto({ version: '0.2.0', archivo: 'quimera-0.2.0.apk', notas: {}, sha256: 'a'.repeat(64), firma: 'firma' })).toBeNull();
});

test('rechaza manifiestos sin firma o digest válido', () => {
  const base = { version: '0.2.0', archivo: 'quimera-0.2.0.apk', notas: '' };
  expect(validarManifiesto(base)).toBeNull();
  expect(validarManifiesto({ ...base, sha256: 'a'.repeat(64) })).toBeNull();
  for (const sha256 of ['', 'a'.repeat(63), 'g'.repeat(64)]) {
    expect(validarManifiesto({ ...base, sha256, firma: 'firma' })).toBeNull();
  }
});
