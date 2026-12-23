import { expect, test } from 'bun:test';
import casos from '../../../../../automatas-rs/tests/datos/control.json';
import { validarPasos, normalizarPasos, contieneTextoInvisible } from './control';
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

test('detecta texto invisible sin modificar el contenido', () => {
  for (const codigo of [...Array.from({ length: 5 }, (_, i) => 0x200b + i),
    ...Array.from({ length: 5 }, (_, i) => 0x202a + i),
    ...Array.from({ length: 10 }, (_, i) => 0x2060 + i), 0xfeff]) {
    const contenido = 'a' + String.fromCodePoint(codigo) + 'b';
    expect(contieneTextoInvisible(contenido)).toBe(true);
    const paso = { tipo: 'archivo', id: 'a', carpeta: '/', nombre: 'salida.txt', contenido };
    expect(validarPasos([paso])).toBeNull();
    expect(validarPasos([{ ...paso, nombre: contenido + '.txt' }])).toBe('El nombre del archivo no es válido.');
  }
  expect(contieneTextoInvisible('Texto normal\ncon espacios')).toBe(false);
});
