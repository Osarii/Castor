import { expect, test } from 'bun:test';
import { bloquesRespuesta, contarMensajes, fechaRelativa, partesRespuesta, sugerenciasConversar } from './conversarPaginaModelo';

test('formatea negritas, listas, código y enlaces web en bloques de texto', () => {
  expect(bloquesRespuesta('**Revisa** el archivo\n\n- Usa `bun`\n- [Consulta el manual](https://example.org/manual)\n\n3. Verifica')).toEqual([
    { tipo: 'parrafo', tramos: [{ tipo: 'negrita', texto: 'Revisa' }, { tipo: 'texto', texto: ' el archivo' }] },
    { tipo: 'lista', inicio: 1, elementos: [
      [{ tipo: 'texto', texto: 'Usa ' }, { tipo: 'codigo', texto: 'bun' }],
      [{ tipo: 'enlace', texto: 'Consulta el manual', url: 'https://example.org/manual' }],
    ] },
    { tipo: 'ordenada', inicio: 3, elementos: [[{ tipo: 'texto', texto: 'Verifica' }]] },
  ]);
  expect(bloquesRespuesta('```html\n<b>x</b>\n```')).toEqual([{ tipo: 'codigo', texto: '<b>x</b>\n' }]);
});

test('muestra etiquetas y destinos no permitidos como texto', () => {
  for (const texto of ['<b>Hola</b>', '[archivo](file:///etc/passwd)', '[enlace](javascript:alert)', '[credencial](https://usuario@ejemplo.org)', '[inválido](https://)']) {
    expect(bloquesRespuesta(texto)).toEqual([{ tipo: 'parrafo', tramos: [{ tipo: 'texto', texto }] }]);
  }
});

test('cuenta mensajes del historial completo de conversaciones', () => {
  expect(contarMensajes([])).toBe(0);
  expect(contarMensajes([
    { id: 'a', mensajes: [{ id: '1', rol: 'usuario', fecha: 1, texto: 'Consulta' }] },
    { id: 'b', mensajes: [{ id: '2', rol: 'asistente', fecha: 2, texto: 'Respuesta' }] },
  ])).toBe(2);
});

test('las sugerencias reflejan proyectos y estados reales sin rellenar el vacío', () => {
  expect(sugerenciasConversar([], [])).toEqual([]);
  expect(sugerenciasConversar([{ id: 'a', nombre: 'Archivo' }, { id: 'b', nombre: 'Biblioteca' }],
    [{ estado: 'necesita' }, { estado: 'trabajando' }], 'b')).toEqual([
    { texto: '¿Qué tareas me necesitan?' }, { texto: 'Resume el proyecto «Biblioteca»', proyecto: 'b' },
    { texto: 'Resume el proyecto «Archivo»', proyecto: 'a' }, { texto: '¿Qué tareas están en curso?' },
  ]);
  expect(sugerenciasConversar([], [{ estado: 'verificada' }])).toEqual([{ texto: 'Resume el estado de mis tareas' }]);
});

test('formato relativo para el historial y código tratado como texto', () => {
  expect(fechaRelativa(500, 1_000)).toBe('Ahora');
  expect(fechaRelativa(0, 86_400_000)).toBe('ayer');
  expect(partesRespuesta('Usa `x`\n```ts\n<x>\n```\nFin').map(p => [p.bloque, p.texto])).toEqual([
    [false, 'Usa `x`\n'], [true, '<x>\n'], [false, 'Fin'],
  ]);
});
