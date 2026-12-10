import { expect, test } from 'bun:test';
import { estadoNotas, insertarDictadoNota, leerColeccion, presentarNotas } from './coleccionNotasModelo';
import { guardarVersion, leerVersiones } from './notasVersiones';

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

test('el compositor vacío aparece solo cuando se puede escribir la primera nota', () => {
  const base = { cargando: false, error: false, seleccionada: false, consulta: '' };
  expect(estadoNotas(base)).toBe('nota-rapida');
  expect(estadoNotas({ ...base, consulta: 'búsqueda' })).toBe('sin-coincidencias');
  expect(estadoNotas({ ...base, seleccionada: true })).toBe('editor');
  expect(estadoNotas({ ...base, cargando: true })).toBe('cargando');
  expect(estadoNotas({ ...base, error: true })).toBe('error');
});

test('inserta el dictado en el cursor y conserva el texto antes y después', () => {
  expect(insertarDictadoNota('Comprar pan leche', ' y ', 12)).toEqual({ texto: 'Comprar pan y leche', cursor: 13 });
  expect(insertarDictadoNota('acá.', 'Ven', 0)).toEqual({ texto: 'Ven acá.', cursor: 3 });
  expect(insertarDictadoNota('Hola, ¿cómo estás?', 'Ana', 4)).toEqual({ texto: 'Hola Ana, ¿cómo estás?', cursor: 8 });
});

test('ignora una transcripción vacía o compuesta solo por espacios', () => {
  expect(insertarDictadoNota('', '')).toBeUndefined();
  expect(insertarDictadoNota('Texto escrito', ' \n\t ', 5)).toBeUndefined();
});

test('cancelar el dictado de Nota rápida deja el borrador como estaba', () => {
  const borrador = 'Primer apunte';
  expect(insertarDictadoNota(borrador, null, 0)?.texto ?? borrador).toBe('Primer apunte');
});

test('una transcripción fallida conserva el texto y la nota existente', () => {
  const [nota] = leerColeccion(null, 'Texto que ya guardé');
  expect(insertarDictadoNota(nota.texto, null, 5)).toBeUndefined();
  expect(nota).toEqual({ id: 'apuntes', texto: 'Texto que ya guardé', fecha: null });
});

test('puede dictar en una nota nueva y agregar texto al final de una existente', () => {
  expect(insertarDictadoNota('', 'Nota desde cero')).toEqual({ texto: 'Nota desde cero', cursor: 15 });
  expect(insertarDictadoNota('Texto anterior', 'Texto dictado')).toEqual({ texto: 'Texto anterior Texto dictado', cursor: 28 });
});

test('una versión local captura el texto escrito y el dictado', () => {
  let guardado: string | null = null;
  const almacen = { getItem: () => guardado, setItem: (_: string, valor: string) => { guardado = valor; } };
  const resultado = insertarDictadoNota('Lista\n', 'Café')!;
  guardarVersion(leerVersiones(almacen), resultado.texto, almacen);
  expect(leerVersiones(almacen).versiones[0].texto).toBe('Lista\nCafé');
});
