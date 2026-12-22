import { expect, test } from 'bun:test';
import {
  agregarMensaje,
  formatearConversacion,
  leerConversaciones,
  mensajesPrevios,
  recuperarConversaciones,
  renombrarConversacion,
  tituloConversacion,
} from './conversacionModelo';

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

test('renombrar guarda título normalizado de hasta 70 caracteres y vacío vuelve al automático', () => {
  const m = { id: 'm', rol: 'usuario', texto: 'Resumen inicial del trimestre', fecha: 4 } as const;
  const lista = agregarMensaje([], 'a', m);
  const largo = `  ${'A'.repeat(80)}  `;
  const renombrada = renombrarConversacion(lista, 'a', largo);
  expect(renombrada[0].titulo).toBe('A'.repeat(70));
  expect(tituloConversacion(renombrada[0])).toBe('A'.repeat(70));

  const conRespuesta = agregarMensaje(renombrada, 'a', { id: 'r', rol: 'asistente', texto: 'Listo', fecha: 5 });
  expect(conRespuesta[0].titulo).toBe('A'.repeat(70));

  const recargada = leerConversaciones(JSON.stringify(conRespuesta));
  expect(recargada[0].titulo).toBe('A'.repeat(70));

  const restaurada = renombrarConversacion(recargada, 'a', '   ');
  expect(restaurada[0].titulo).toBeUndefined();
  expect(tituloConversacion(restaurada[0])).toBe('Resumen inicial del trimestre');
});

test('conversaciones viejas sin título o con título inválido siguen abriendo con el automático', () => {
  const m = { id: 'm', rol: 'usuario', texto: 'Revisar pruebas', fecha: 4 } as const;
  const viejas = leerConversaciones(JSON.stringify([
    { id: 'sin-titulo', mensajes: [m] },
    { id: 'vacio', titulo: '   ', mensajes: [m] },
    { id: 'invalido', titulo: 123, mensajes: [m] },
  ]));
  expect(viejas.map(c => c.titulo)).toEqual([undefined, undefined, undefined]);
  expect(viejas.map(tituloConversacion)).toEqual(['Revisar pruebas', 'Revisar pruebas', 'Revisar pruebas']);
});

test('formatea la conversación completa para copiar con Tú y Quimera', () => {
  const chat = {
    id: 'a',
    mensajes: [
      { id: '1', rol: 'usuario' as const, texto: '  ¿Qué falta hoy?  ', fecha: 1 },
      { id: '2', rol: 'asistente' as const, texto: 'Quedan dos fases pendientes.', fecha: 2 },
    ],
  };
  expect(formatearConversacion(chat)).toBe('Tú: ¿Qué falta hoy?\n\nQuimera: Quedan dos fases pendientes.');
});

test('los mensajes previos excluyen el actual y quedan acotados', () => {
  const mensajes = Array.from({ length: 7 }, (_, i) => ({ id: `${i}`, rol: i % 2 ? 'asistente' as const : 'usuario' as const, texto: `${i}`.repeat(700), fecha: i }));
  const previos = mensajesPrevios(mensajes);
  expect(previos.map(p => p.texto[0])).toEqual(['2', '3', '4', '5']);
  expect(previos.every(p => p.texto.length === 600)).toBe(true);
  expect(mensajesPrevios(mensajes.slice(0, 1))).toEqual([]);
});
