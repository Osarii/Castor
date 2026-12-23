import { expect, test } from 'bun:test';
import casos from '../../../../../automatas-rs/tests/datos/control.json';
import { validarPasos, normalizarPasos } from './control';
import type { Paso } from './modelo';

for (const caso of casos) {
  test(`Control del recorrido: ${caso.nombre}`, () => {
    expect(validarPasos(caso.pasos as Paso[])).toBe(caso.error);
  });
}

test('conserva un paso futuro interno sin compartir los datos del borrador', () => {
  const pasos = casos.at(-1)!.pasos as Paso[];
  const copia = normalizarPasos(pasos);
  expect(copia).toEqual(pasos);
  copia[0].si!.pop();
  expect(pasos[0].si).toHaveLength(1);
});
