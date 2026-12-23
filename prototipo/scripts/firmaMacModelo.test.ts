import { expect, test } from 'bun:test';
import { identidadQuimera, variableRunner } from './firmaMacModelo';

const primera = 'A'.repeat(40);
const segunda = 'B'.repeat(40);

test('elige la huella de la identidad local Quimera por su nombre exacto', () => {
  expect(identidadQuimera(`  1) ${primera} "Quimera pruebas"\n  2) ${segunda} "Quimera"\n  2 valid identities found\n`)).toBe(segunda);
  expect(identidadQuimera('  0 valid identities found\n')).toBeUndefined();
});

test('las identidades Quimera con huellas distintas requieren selección explícita', () => {
  expect(() => identidadQuimera(`  1) ${primera} "Quimera"\n  2) ${segunda} "Quimera"\n`)).toThrow('APPLE_SIGNING_IDENTITY');
});

test('sin identidad Quimera usa el certificado de desarrollo de Apple', () => {
  const apple = `  1) ${primera} "Apple Development: alguien@example.com (ABCDE12345)"\n`;
  expect(identidadQuimera(apple)).toBe(primera);
  expect(identidadQuimera(`${apple}  2) ${segunda} "Quimera"\n`)).toBe(segunda);
  expect(identidadQuimera(`  1) ${primera} "Apple Distribution: Alguien (ABCDE12345)"\n`)).toBeUndefined();
  expect(() => identidadQuimera(`${apple}  2) ${segunda} "Apple Development: otro@example.com (ZZZZZ12345)"\n`))
    .toThrow('APPLE_SIGNING_IDENTITY');
});

test('Cargo firma con el ejecutor de la arquitectura de la Mac', () => {
  expect(variableRunner('arm64')).toBe('CARGO_TARGET_AARCH64_APPLE_DARWIN_RUNNER');
  expect(variableRunner('x64')).toBe('CARGO_TARGET_X86_64_APPLE_DARWIN_RUNNER');
});
