import { expect, test } from 'bun:test';
import { leerColeccion, presentarNotas } from './coleccionNotasModelo';

test('recupera el apunte anterior sin asignarle una fecha inventada', () => {
  expect(leerColeccion(null, 'Apunte anterior')).toEqual([{ id: 'apuntes', texto: 'Apunte anterior', fecha: null }]);
  expect(leerColeccion('[]', 'Apunte anterior')).toEqual([]);
  expect(() => leerColeccion('[{"id":"incompleta"}]', 'Apunte anterior')).toThrow();
  expect(() => leerColeccion('[{"id":"a","texto":"","fecha":"inválida"}]', null)).toThrow();
});

test('busca por texto sin distinguir tildes, extrae el fragmento y ordena por fecha', () => {
  const notas = [
    { id: 'a', texto: '  \n Café \n\n Segunda línea ', fecha: null },
    { id: 'b', texto: 'Reunión\n Llevar café', fecha: '2026-12-04T12:00:00.000Z' },
  ];
  expect(presentarNotas(notas, 'CAFE').map(({ id, titulo, fragmento }) => [id, titulo, fragmento]))
    .toEqual([['b', 'Reunión', 'Llevar café'], ['a', 'Café', 'Segunda línea']]);
  expect(presentarNotas(notas, 'sin coincidencias')).toEqual([]);
  expect(presentarNotas([{ id: 'c', texto: '  ', fecha: null }], '')[0].titulo).toBe('Sin título');
});
