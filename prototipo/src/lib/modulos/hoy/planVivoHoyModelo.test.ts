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
  vistaTarjetaPlanVivo,
} from './planVivoHoyModelo';
import { encabezadoSimpleHoy } from './hoySimpleModelo';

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

test('vistaTarjetaPlanVivo pinta pasos, evidencia, eventos, supuesto y vuelta a sin reporte desde la respuesta del comando', () => {
  const f7 = fase(7, 'en_curso', {
    plan_fase: {
      id: 'fase-7',
      titulo: 'Modo historia',
      area: 'frontend',
      detalle: 'Modo historia',
      archivos: ['src/mapa.ts'],
      pasos: [
        'Crear pantalla inicial de capítulos',
        'Agregar pruebas unitarias de guardado',
        'Conectar el mapa narrativo con el guardado',
        'Pulir transiciones finales',
      ],
    },
  });

  // Respuesta con reporte válido (misma estructura JSON devuelta por avance_fases_en_curso en Rust).
  const respuestaReporte: AvanceFaseActiva = {
    objetivo_id: 'obj-1',
    objetivo_titulo: 'La última vigilia',
    proyecto_id: 'p1',
    tarea_id: 'fase-7',
    fase_indice: 6,
    total_fases: 7,
    fase_titulo: 'Modo historia',
    mision_id: 'm-1',
    agente_constructor: 'codex',
    agente_revisor: 'claude',
    avance: {
      tiene_reporte: true,
      paso_actual: 2,
      pasos_hechos: 2,
      total_pasos: 4,
      pasos: [
        { indice: 0, texto: 'Crear pantalla inicial de capítulos', estado: 'hecho', evidencia: ['captura'] },
        { indice: 1, texto: 'Agregar pruebas unitarias de guardado', estado: 'hecho', evidencia: ['6 pruebas'] },
        { indice: 2, texto: 'Conectar el mapa narrativo con el guardado', estado: 'en_curso', evidencia: [] },
        { indice: 3, texto: 'Pulir transiciones finales', estado: 'pendiente', evidencia: [] },
      ],
      supuestos: ['Dejé 5 capítulos base con guardado automático al cambiar de escena.'],
      pruebas_pasadas: 6,
      tiene_captura: true,
    },
    ahora: {
      frase: 'Conectar el mapa narrativo con el guardado. Una prueba falló y la está corrigiendo.',
      estado: 'reintentando',
      ultimos_eventos: [
        { texto: 'Editó src/mapa.ts', cantidad: 1, fallo: false, ultimo_ts: 3000 },
        { texto: 'Falló 1 prueba', cantidad: 1, fallo: true, ultimo_ts: 4000 },
        { texto: 'Reintento de corrección', cantidad: 1, fallo: false, ultimo_ts: 5000 },
      ],
      resumen_repeticiones: '1 reintento',
    },
  };

  const vista = vistaTarjetaPlanVivo(f7, 6, respuestaReporte);
  expect(vista.tituloFase).toBe('Modo historia');
  expect(vista.constructorNombre).toBe('Codex');
  expect(vista.revisorNombre).toBe('Claude');
  expect(vista.tieneReporte).toBe(true);
  expect(vista.progreso).toEqual({ porcentaje: 50, etiqueta: '2 / 4', determinado: true });
  expect(vista.pasos.map(p => [p.estado, p.evidencia])).toEqual([
    ['hecho', ['captura']],
    ['hecho', ['6 pruebas']],
    ['en_curso', []],
    ['pendiente', []],
  ]);
  expect(vista.supuestos).toEqual(['Dejé 5 capítulos base con guardado automático al cambiar de escena.']);
  expect(vista.etiquetaSupuestos).toBe('1 supuesto tomado por el agente');
  expect(vista.fraseAhora).toBe('Conectar el mapa narrativo con el guardado. Una prueba falló y la está corrigiendo.');
  expect(vista.ultimosEventos).toHaveLength(3);
  expect(vista.repeticiones).toBe('1 reintento');

  // El encabezado de Hoy simple refleja el estado reintentando del comando.
  const t = tarea('obj-1', [
    fase(1, 'verificada'), fase(2, 'verificada'), fase(3, 'verificada'),
    fase(4, 'verificada'), fase(5, 'verificada'), fase(6, 'verificada'),
    f7,
  ]);
  expect(encabezadoSimpleHoy([t], new Map([['obj-1:fase-7', respuestaReporte]]), 0, true)).toEqual({
    orbe: 'reintentando',
    linea: 'Codex reintenta La última vigilia · fase 7',
    vivo: true,
  });

  // Cuando el archivo desaparece o trae JSON roto, Rust devuelve tiene_reporte: false y pasos pendientes.
  const sinReporte: AvanceFaseActiva = {
    ...respuestaReporte,
    avance: {
      tiene_reporte: false,
      paso_actual: null,
      pasos_hechos: 0,
      total_pasos: 4,
      pasos: respuestaReporte.avance.pasos.map(p => ({ ...p, estado: 'pendiente', evidencia: [] })),
      supuestos: [],
      pruebas_pasadas: 6,
      tiene_captura: true,
    },
    ahora: {
      frase: 'Las últimas 6 pruebas pasaron.',
      estado: 'construyendo',
      ultimos_eventos: [{ texto: 'Pasaron 6 pruebas', cantidad: 1, fallo: false, ultimo_ts: 6000 }],
      resumen_repeticiones: null,
    },
  };

  const vistaSinReporte = vistaTarjetaPlanVivo(f7, 6, sinReporte);
  expect(vistaSinReporte.tieneReporte).toBe(false);
  expect(vistaSinReporte.progreso).toEqual({ porcentaje: 0, etiqueta: '0 / 4', determinado: true });
  expect(vistaSinReporte.pasos.every(p => p.estado === 'pendiente')).toBe(true);
  expect(vistaSinReporte.supuestos).toEqual([]);
  expect(vistaSinReporte.fraseAhora).toBe('Las últimas 6 pruebas pasaron.');
});
