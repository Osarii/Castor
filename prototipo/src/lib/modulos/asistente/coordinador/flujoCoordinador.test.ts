import { expect, test } from 'bun:test';
import type { ObjetivoPersistente, TareaObjetivo } from '$lib/modulos/persistente/contrato';
import {
  accionSeguimiento, faseActual, motivoFase, operacionCoordinador, pedidoDictado, ultimaPreparacion,
} from './coordinadorVistaModelo';

const fase = (estado: TareaObjetivo['estado']): TareaObjetivo => ({
  id: estado, estado, criterio: 'Senderos visibles', agentes: ['codex'], motivo: `Motivo de ${estado}`,
  intentos: 1, intentos_agente: 1, intentos_totales: 1, depende_de: [], revision_manual: false, archivos_aceptacion: [],
});
const plan = (cambios: Partial<ObjetivoPersistente> = {}): ObjetivoPersistente => ({
  id: 'mapa', titulo: 'Mapa', estado: 'en_curso', creado_en: '2026-12-22', avisos: [],
  pausado: false, cancelado: false, vencido: false, tareas: [],
  politica: { modo: 'supervisado', intentos_por_agente: 1, intentos_totales: 1, sustituciones: 0, estancamiento: 1 },
  invocaciones_reservadas: 1, revision_plan: 1, ...cambios,
});

test('una preparación nueva invalida respuestas y errores de la anterior, aun al volver al mismo proyecto', async () => {
  const turnos = ultimaPreparacion();
  const eventos: string[] = [];
  const a = Promise.withResolvers<string>();
  const b = Promise.withResolvers<string>();
  function preparar(respuesta: Promise<string>) {
    const vigente = turnos.iniciar();
    return respuesta.then(
      valor => { if (vigente()) eventos.push(valor); },
      error => { if (vigente()) eventos.push(String(error)); },
    );
  }
  const inicial = preparar(a.promise), otro = preparar(b.promise);
  await preparar(Promise.resolve('Preparación vigente de A'));
  a.resolve('Primera preparación de A');
  b.reject('Error tardío de B');
  await Promise.all([inicial, otro]);
  expect(eventos).toEqual(['Preparación vigente de A']);
  const sinPantalla = turnos.iniciar();
  turnos.invalidar();
  expect(sinPantalla()).toBe(false);
});

test('detener y continuar comparten un bloqueo y los reintentos limpian el error anterior', async () => {
  const ejecutar = operacionCoordinador();
  const pendiente = Promise.withResolvers<void>();
  const informar: string[] = [];
  const enviar = (fn: () => Promise<void>) => ejecutar(fn, error => informar.push(error));
  const primero = enviar(() => pendiente.promise);
  await enviar(async () => { throw new Error('Envío duplicado'); });
  expect(informar).toEqual(['']);
  pendiente.reject(new Error('No se pudo detener'));
  await primero;
  expect(informar).toEqual(['', 'No se pudo detener']);
  await enviar(async () => {});
  expect(informar).toEqual(['', 'No se pudo detener', '']);
});

test('las acciones se ajustan a planes activos, pausados, terminados, cancelados y vencidos', () => {
  const detenida = fase('esperando_aprobacion');
  expect(accionSeguimiento(plan())).toBe('detener');
  expect(accionSeguimiento(plan(), detenida)).toBe('continuar');
  expect(accionSeguimiento(plan(), fase('verificada'))).toBeUndefined();
  expect(accionSeguimiento(plan({ pausado: true }))).toBe('reanudar');
  expect(accionSeguimiento(plan({ pausado: true }), detenida)).toBeUndefined();
  for (const cerrado of [plan({ estado: 'verificado', pausado: true }), plan({ cancelado: true }),
    plan({ estado: 'cancelado' }), plan({ vencido: true })]) {
    expect(accionSeguimiento(cerrado)).toBeUndefined();
    expect(accionSeguimiento(cerrado, detenida)).toBeUndefined();
  }
});

test('el motivo desaparece cuando una fase sigue, termina o su plan se cierra', () => {
  const lista = fase('verificada'), curso = fase('en_curso'), pendiente = fase('pendiente'), requiere = fase('auditoria_incompleta');
  const actual = plan({ tareas: [lista, curso, pendiente, requiere] });
  expect(faseActual(actual)).toBe(curso);
  for (const sinMotivo of [lista, curso, pendiente, fase('descartada')]) expect(motivoFase(sinMotivo, actual)).toBe('');
  expect(motivoFase(requiere, actual)).toBe(requiere.motivo);
  expect(motivoFase(curso, { ...actual, pausado: true })).toBe(curso.motivo);
  expect(motivoFase(requiere, { ...actual, cancelado: true })).toBe('');
  const bloqueada = { ...pendiente, intentos: 0, revision_manual: true, depende_de: [curso.id] };
  expect(motivoFase(bloqueada, actual)).toBe('');
  expect(accionSeguimiento(actual, bloqueada)).toBeUndefined();
  expect(accionSeguimiento(actual, fase('bloqueada'))).toBeUndefined();
  expect(motivoFase({ ...bloqueada, depende_de: [lista.id] }, actual)).toBe(bloqueada.motivo);
});

test('un dictado que excede el límite conserva el pedido completo para corregirlo', () => {
  const existente = 'a'.repeat(1998);
  expect(pedidoDictado(existente, 'sí')).toBe(existente + ' sí');
  expect(pedidoDictado('Mapa ', ' sin conexión. ')).toBe('Mapa sin conexión.');
});
