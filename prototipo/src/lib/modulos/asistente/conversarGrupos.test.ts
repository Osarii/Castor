import { expect, test } from 'bun:test';
import type { ConversacionBot } from './conversacionModelo';
import { agruparConversaciones, bloquesRespuesta } from './conversarPaginaModelo';

const chat = (id: string, fecha: number) => ({ id, mensajes: [{ id: `${id}-m`, rol: 'usuario', fecha, texto: id }] }) as ConversacionBot;

test('agrupa por día calendario, sin grupos vacíos y conservando el orden', () => {
  const ahora = new Date(2026, 11, 22, 0, 30).getTime();
  const min = 60_000;
  const grupos = agruparConversaciones([chat('b', ahora - 5 * min), chat('a', ahora), chat('ayer', ahora - 45 * min), chat('viejo', ahora - 3 * 24 * 60 * min)], ahora);
  expect(grupos.map(g => [g.etiqueta, g.chats.map(c => c.id)])).toEqual([['Hoy', ['b', 'a']], ['Ayer', ['ayer']], ['Antes', ['viejo']]]);
  expect(agruparConversaciones([], ahora)).toEqual([]);
});

test('los títulos de una respuesta no se quedan con los signos #', () => {
  const bloques = bloquesRespuesta('## Estado\nTodo bien\n#sin espacio');
  expect(bloques.map(b => b.tipo)).toEqual(['titulo', 'parrafo']);
  expect(bloques[0]).toMatchObject({ nivel: 2 });
});
