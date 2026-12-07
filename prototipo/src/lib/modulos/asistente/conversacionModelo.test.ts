import { expect, test } from 'bun:test';
import { agregarMensaje, leerConversaciones, recuperarConversaciones, tituloConversacion } from './conversacionModelo';

test('recupera solo la transcripción y descarta entradas corruptas o duplicadas', () => {
  const mensaje = { id: 'm', rol: 'usuario', texto: '  Ver\nproyectos ', fecha: 4 } as const;
  const datos = [{ id: 'c', mensajes: [{ ...mensaje, acciones: [{ tipo: 'organizar' }] }, mensaje, null] }, { id: 'c', mensajes: [mensaje] }];
  const chats = leerConversaciones(JSON.stringify(datos));
  expect(chats).toEqual([{ id: 'c', mensajes: [mensaje] }]);
  expect(tituloConversacion(chats[0])).toBe('Ver proyectos');
  expect(() => leerConversaciones('{}')).toThrow();
});

test('agrega al chat correcto y deja el más reciente de primero', () => {
  const mensaje = { id: 'm', rol: 'usuario', texto: 'Consulta', fecha: 4 } as const;
  const anterior = agregarMensaje(agregarMensaje([], 'a', mensaje), 'b', mensaje);
  const respuesta = { id: 'r', rol: 'asistente', texto: 'Respuesta', fecha: 5 } as const;
  expect(agregarMensaje(anterior, 'a', respuesta)).toEqual([
    { id: 'a', mensajes: [mensaje, respuesta] }, anterior[0],
  ]);
});

test('recuperar el historial conserva los mensajes nuevos sin duplicar los ya guardados', () => {
  const m = { id: 'm', rol: 'usuario', texto: 'Consulta', fecha: 4 } as const;
  const guardadas = [{ id: 'a', mensajes: [m] }];
  const respuesta = { id: 'r', rol: 'asistente', texto: 'Respuesta', fecha: 5 } as const;
  const nueva = [{ id: 'a', mensajes: [m, respuesta] }];
  expect(recuperarConversaciones(guardadas, nueva)).toEqual(nueva);
  expect(guardadas[0].mensajes).toEqual([m]);
});

test('el proyecto asociado se conserva en nuevas respuestas y al recargar', () => {
  const m = { id: 'm', rol: 'usuario', texto: 'Resume el proyecto', fecha: 4 } as const;
  const inicio = agregarMensaje([], 'a', m, 'p');
  const conversa = agregarMensaje(inicio, 'a', { ...m, id: 'r', rol: 'asistente' });
  expect(leerConversaciones(JSON.stringify(conversa))[0].proyecto).toBe('p');
});
