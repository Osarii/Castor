import { expect, test } from 'bun:test';
import { identidadQuimera } from './firmaMacModelo';

const primera = 'A'.repeat(40);
const segunda = 'B'.repeat(40);

test('elige la huella de la identidad local Quimera por su nombre exacto', () => {
  expect(identidadQuimera(`  1) ${primera} "Quimera pruebas"\n  2) ${segunda} "Quimera"\n  2 valid identities found\n`)).toBe(segunda);
  expect(identidadQuimera('  0 valid identities found\n')).toBeUndefined();
});

test('las identidades Quimera con huellas distintas requieren selección explícita', () => {
  expect(() => identidadQuimera(`  1) ${primera} "Quimera"\n  2) ${segunda} "Quimera"\n`)).toThrow('APPLE_SIGNING_IDENTITY');
});
