import { expect, test } from 'bun:test';
import type { ObjetivoPersistente } from '$lib/servicios/objetivos';
import { ayudaCambios, ayudaProyecto, pedirChat, senalTarea, tomarChatPedido } from './cabeceraProyectoModelo';

type Estado = ObjetivoPersistente['tareas'][number]['estado'];
const objetivo = (estados: Estado[], extra: Partial<ObjetivoPersistente> = {}) => ({
  id: 'o', titulo: 'Tarea', estado: estados.every(e => e === 'verificada') ? 'verificado' : 'en_curso',
  politica: { modo: 'supervisado' }, pausado: false, cancelado: false, vencido: false, avisos: [],
  tareas: estados.map((estado, i) => ({ id: `f${i}`, criterio: `Fase ${i}`, estado, intentos: 1, motivo: '', depende_de: [], revision_manual: false, agentes: [] })),
  ...extra,
}) as unknown as ObjetivoPersistente;

test('la cabecera dice en qué fase está la tarea y si te necesita', () => {
  expect(senalTarea(objetivo(['verificada', 'en_curso', 'pendiente']))).toEqual({ texto: 'Trabaja en la fase 2 de 3', tono: 'curso' });
  expect(senalTarea(objetivo(['verificada', 'auditoria_incompleta']))).toEqual({ texto: 'Fase 2 te necesita', tono: 'atencion' });
  expect(senalTarea(objetivo(['verificada', 'verificada']))).toEqual({ texto: 'Terminado' });
  expect(senalTarea(objetivo(['verificada', 'pendiente'], { pausado: true }))).toEqual({ texto: 'En pausa' });
  expect(senalTarea(objetivo(['pendiente'], { cancelado: true }))).toEqual({ texto: 'Cancelado' });
  expect(senalTarea(objetivo([]))).toBeUndefined();
});

test('rama, base y cambios quedan en la ayuda', () => {
  expect(ayudaProyecto({ rama: 'main', cambios: 0, adelante: 0, atras: 0 }, 'abc')).toBe('Rama main · Base abc');
  expect(ayudaProyecto(null)).toBeUndefined();
  expect(ayudaCambios({ rama: 'main', cambios: 1, adelante: 2, atras: 0 })).toBe('1 cambio sin guardar · 2 por subir · 0 por bajar');
});

test('el pedido de chat se usa una sola vez y solo para su tarea', () => {
  pedirChat('a');
  expect(tomarChatPedido('b')).toBe(false);
  expect(tomarChatPedido('a')).toBe(false);
  pedirChat('a');
  expect(tomarChatPedido('a')).toBe(true);
  expect(tomarChatPedido('a')).toBe(false);
});
