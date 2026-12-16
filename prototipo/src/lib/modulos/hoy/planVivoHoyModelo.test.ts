import { expect, test } from 'bun:test';
import type { TareaVisible } from '$lib/estado';
import type { EventoObjetivo, TareaObjetivo } from '$lib/modulos/persistente/contrato';
import type { CierreProyecto } from '$lib/modulos/proyecto/cierre/recorridoModelo';
import type { AvanceFaseActiva } from '$lib/servicios/planVivo';
import { verificacionesDesdeBitacora } from '$lib/shell/actividadModelo';
import type { Proyecto } from '$lib/tipos';
import {
  cifrasEncabezadoHoy,
  estadoEncabezadoHoy,
  lineaHoyAgrupada,
  necesitaDeVosHoy,
  progresoPlanVivo,
  siguienteFaseHoy,
} from './planVivoHoyModelo';

const hoy = new Date(2026, 11, 16, 15, 0);
const proyecto = { id: 'p1', nombre: 'La última vigilia' } as Proyecto;

function fase(n: number, estado: TareaObjetivo['estado'], extra: Partial<TareaObjetivo> = {}): TareaObjetivo {
  return { id: `fase-${n}`, estado, motivo: '', agentes: ['codex'], ...extra } as TareaObjetivo;
}

function tarea(id: string, fases: TareaObjetivo[], estado: TareaVisible['estado'] = 'trabajando', extra = {}): TareaVisible {
  return {
    id,
    titulo: 'Objetivo principal',
    proyecto,
    estado,
    objetivo: { id, titulo: 'Objetivo principal', creado_en: hoy.toISOString(), tareas: fases, ...extra },
  } as TareaVisible;
}

function evento(tipo: string, fecha: Date, fases: TareaObjetivo[]): EventoObjetivo {
  return {
    tipo,
    fecha: fecha.toISOString(),
    documento: { tareas: fases.map(({ id, plan_fase, ...f }) => ({ ...f, entrada: { id, plan_fase } })) },
  };
}

test('encabezado devuelve orbe escribiendo, reintentando, esperando o reposo y línea clara', () => {
  const t = tarea('t1', [fase(1, 'verificada'), fase(2, 'en_curso')]);
  const avances = new Map<string, AvanceFaseActiva>([
    ['t1:fase-2', {
      objetivo_id: 't1', objetivo_titulo: 'Obj', proyecto_id: 'p1', tarea_id: 'fase-2',
      fase_indice: 1, total_fases: 2, fase_titulo: 'Mapa', agente_constructor: 'codex', agente_revisor: 'claude',
      avance: { tiene_reporte: true, paso_actual: 0, pasos_hechos: 0, total_pasos: 2, pasos: [], supuestos: [] },
      ahora: { frase: 'Conecta el mapa.', estado: 'construyendo' },
    }],
  ]);
  expect(estadoEncabezadoHoy([t], avances, 0, true)).toEqual({
    orbe: 'escribiendo',
    linea: 'Codex construye La última vigilia · fase 2',
    vivo: true,
  });

  avances.get('t1:fase-2')!.ahora.estado = 'reintentando';
  expect(estadoEncabezadoHoy([t], avances, 0, true)).toEqual({
    orbe: 'reintentando',
    linea: 'Codex reintenta La última vigilia · fase 2',
    vivo: true,
  });

  expect(estadoEncabezadoHoy([], new Map(), 2, true)).toEqual({
    orbe: 'esperando',
    linea: 'Hay 2 puntos que necesitan de vos',
    vivo: false,
  });

  expect(estadoEncabezadoHoy([], new Map(), 0, true)).toEqual({
    orbe: 'reposo',
    linea: 'Todo en calma. Listo para la próxima fase.',
    vivo: false,
  });
});

test('progresoPlanVivo usa pasos hechos sobre total y cae al respaldo sin plan', () => {
  expect(progresoPlanVivo({
    tiene_reporte: true, paso_actual: 2, pasos_hechos: 2, total_pasos: 4, pasos: [], supuestos: [],
  })).toEqual({ porcentaje: 50, etiqueta: '2 / 4', determinado: true });

  expect(progresoPlanVivo(undefined, 45)).toEqual({ porcentaje: 45, etiqueta: 'En curso', determinado: false });
});

test('siguienteFaseHoy devuelve la próxima fase lista cuando no hay fases activas', () => {
  const t = tarea('t1', [
    fase(1, 'verificada'),
    fase(2, 'pendiente', { depende_de: ['fase-1'] }),
  ], 'dormida', { pausado: true });
  expect(siguienteFaseHoy([t])).toMatchObject({ indice: 1, total: 2, pausada: true });

  const bloqueada = tarea('t2', [
    fase(1, 'fallida'),
    fase(2, 'pendiente', { depende_de: ['fase-1'] }),
  ], 'necesita');
  expect(siguienteFaseHoy([bloqueada])).toBeNull();
});

test('necesitaDeVosHoy reúne auditorías incompletas, cierres fallidos, supuestos sin revisar y pausadas', () => {
  const conAuditoria = tarea('t-aud', [fase(1, 'auditoria_incompleta', { motivo: 'AUDIT_BUDGET_EXHAUSTED' })], 'necesita');
  const conCierre = tarea('t-cie', [fase(1, 'verificada', { integrada_en: 'abc' })], 'hecha', { estado: 'verificado' });
  const activa = tarea('t-act', [fase(1, 'en_curso')], 'trabajando');
  const pausada = tarea('t-pau', [fase(1, 'pendiente')], 'dormida', { pausado: true });

  const cierres: Record<string, CierreProyecto | null> = {
    't-cie': { estado: 'fallido', error: 'No arrancó el servidor', resumen: null, espera: null, paso: 0, total: 1, web: true, pasos: [] },
  };
  const avances = new Map<string, AvanceFaseActiva>([
    ['t-act:fase-1', {
      objetivo_id: 't-act', objetivo_titulo: 'Act', proyecto_id: 'p1', tarea_id: 'fase-1',
      fase_indice: 0, total_fases: 1, fase_titulo: 'Historia', agente_constructor: 'codex', agente_revisor: 'claude',
      avance: { tiene_reporte: true, paso_actual: 0, pasos_hechos: 0, total_pasos: 1, pasos: [], supuestos: ['Usé 5 capítulos.'] },
      ahora: { frase: 'Editando.', estado: 'construyendo' },
    }],
  ]);

  const lista = necesitaDeVosHoy([conAuditoria, conCierre, activa, pausada], cierres, avances, new Set());
  expect(lista.map(i => [i.tipo, i.accion])).toEqual([
    ['auditoria', 'Volver a auditar'],
    ['cierre_fallido', 'Ir a la fase'],
    ['supuestos', 'Revisar'],
    ['pausada', 'Reanudar'],
  ]);

  const revisada = necesitaDeVosHoy([conAuditoria, conCierre, activa, pausada], cierres, avances, new Set(['t-act:fase-1']));
  expect(revisada.some(i => i.tipo === 'supuestos')).toBe(false);
});

test('lineaHoyAgrupada colapsa arranques y esperas de cuota en una sola fila por fase', () => {
  const minuto = (m: number) => new Date(+hoy + m * 60_000);
  const f6 = fase(6, 'en_curso');
  const historia: EventoObjetivo[] = [];
  for (let i = 0; i < 18; i++) {
    historia.push(evento('intento_reservado', minuto(-40 + i), [{ ...f6, mision: `m-${i}` }]));
  }
  for (let i = 0; i < 4; i++) {
    historia.push(evento('resultado_intento', minuto(-20 + i), [
      fase(6, 'pendiente', { espera_cuota: { agente: 'codex', hasta_unix: 1000 + i * 60 }, motivo: 'Cuota agotada' }),
    ]));
  }
  historia.push(evento('integracion_fase', minuto(1), [fase(6, 'verificada', { integrada_en: 'deadbeef1234' })]));

  const t = tarea('t1', [fase(6, 'verificada', { integrada_en: 'deadbeef1234' })], 'hecha');
  const bitacora = { t1: verificacionesDesdeBitacora(historia) };
  const filas = lineaHoyAgrupada([t], bitacora, {}, hoy);
  expect(filas).toHaveLength(1);
  expect(filas[0].titulo).toBe('Fase 6 integrada');
  expect(filas[0].resumen).toBe('18 arranques · 4 esperas de cuota');
});

test('cifrasEncabezadoHoy resume verificadas, consumo y cuota más baja', () => {
  const cifras = cifrasEncabezadoHoy(3, undefined, new Map(), +hoy);
  expect(cifras).toEqual({
    verificadasHoy: 3,
    consumoLlamadas: 0,
    consumoDetalle: '0 llamadas',
    cuotaBaja: null,
  });
});
