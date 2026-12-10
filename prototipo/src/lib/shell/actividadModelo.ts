import type { EventoObjetivo } from '$lib/servicios/objetivos';
import type { TareaObjetivo } from '$lib/modulos/persistente/contrato';

export const filtrosActividad = [
  { id: 'todos', nombre: 'Todos' },
  { id: 'trabajo', nombre: 'Trabajo' },
  { id: 'decisiones', nombre: 'Decisiones' },
  { id: 'resultados', nombre: 'Resultados' },
  { id: 'otros', nombre: 'Otros' },
] as const;
export type FiltroActividad = (typeof filtrosActividad)[number]['id'];

const tipos = {
  creado: ['trabajo', 'Tarea creada'],
  intento_reservado: ['trabajo', 'Intento reservado'],
  reejecutar_fase: ['trabajo', 'Fase reprogramada'],
  reintentar_fase: ['trabajo', 'Reintento solicitado por el usuario'],
  intento_concedido_usuario: ['decisiones', 'Intento adicional concedido por el usuario'],
  continuar: ['trabajo', 'Tarea reanudada'],
  reanudacion_solicitada: ['trabajo', 'Reanudación solicitada'],
  aprobar_tarea: ['decisiones', 'Fase aprobada'],
  descartar_tarea: ['decisiones', 'Fase descartada'],
  cancelar: ['decisiones', 'Tarea cancelada'],
  pausar: ['decisiones', 'Tarea pausada'],
  confirmar_integracion: ['decisiones', 'Integración confirmada'],
  cambiar_permisos: ['decisiones', 'Permisos actualizados'],
  resultado_intento: ['resultados', 'Resultado de intento'],
  resultado_recuperado: ['resultados', 'Resultado recuperado'],
  integracion_fase: ['resultados', 'Fase integrada'],
  conflicto_integracion: ['resultados', 'Conflicto de integración'],
  pr_abierto: ['resultados', 'Solicitud de cambios abierta'],
  plazo_vencido: ['resultados', 'Plazo vencido'],
} satisfies Record<string, readonly [Exclude<FiltroActividad, 'todos'>, string]>;

type Historial = Readonly<Record<string, readonly EventoObjetivo[]>>;
type TareaActividad = { id: string; titulo: string; proyecto: { id: string; nombre: string } };
const rotuloDia = new Intl.DateTimeFormat('es-CR', { dateStyle: 'full' });

export function extraerEventosActividad(eventos: readonly EventoObjetivo[]): EventoObjetivo[] {
  return eventos.map(({ tipo, at, fecha, detalle, secuencia }) => ({ tipo, at, fecha, detalle, secuencia }));
}

export function agruparActividad<T extends TareaActividad>(tareas: readonly T[], historiales: Historial, filtro: FiltroActividad) {
  const filas = tareas.flatMap(tarea => (historiales[tarea.id] ?? []).flatMap((evento, i) => {
    const [categoria, titulo] = Object.hasOwn(tipos, evento.tipo)
      ? tipos[evento.tipo as keyof typeof tipos]
      : ['otros', evento.tipo.replaceAll('_', ' ')];
    if (filtro !== 'todos' && filtro !== categoria) return [];
    const marca = Date.parse(evento.at || evento.fecha || '');
    return [{ id: `${tarea.id}:${evento.secuencia ?? i}`, marca, titulo, tarea, detalle: typeof evento.detalle === 'string' ? evento.detalle : '' }];
  })).sort((a, b) => (Number.isFinite(b.marca) ? b.marca : -Infinity) - (Number.isFinite(a.marca) ? a.marca : -Infinity));
  const grupos = new Map<string, typeof filas>();
  for (const fila of filas) {
    const dia = Number.isFinite(fila.marca) ? rotuloDia.format(fila.marca) : 'Fecha sin registrar';
    const existentes = grupos.get(dia);
    if (existentes) existentes.push(fila);
    else grupos.set(dia, [fila]);
  }
  return [...grupos].map(([dia, eventos]) => ({ dia, eventos }));
}

function verificado(documento: unknown) {
  if (!documento || typeof documento !== 'object' || !('tareas' in documento) || !Array.isArray(documento.tareas)) return null;
  return !('cancelado' in documento && documento.cancelado)
    && documento.tareas.some(fase => fase?.estado === 'verificada')
    && documento.tareas.every(fase => (fase?.estado === 'verificada' || fase?.estado === 'descartada')
      && (!fase.rama_fase || fase.integrada_en));
}

/** Fecha de la última entrada verificable al estado de cierre, tomada de la bitácora de Fiber. */
export function ultimaVerificacion(eventos: readonly EventoObjetivo[]) {
  let cerrado = false;
  let fecha = NaN;
  for (const evento of eventos) {
    const actual = verificado(evento.documento);
    if (actual === null) continue;
    if (actual && !cerrado) fecha = fechaEvento(evento);
    cerrado = actual;
  }
  return cerrado ? fecha : NaN;
}

/** Registra cada entrada a VERIFIED, incluidas verificaciones parciales del objetivo. */
export function verificacionesDesdeBitacora(eventos: readonly EventoObjetivo[]) {
  const fases: Record<string, number> = Object.create(null);
  const hitos: HitoObjetivo[] = [];
  let ultimaActividad: number | undefined;
  let previas = new Map<string, TareaObjetivo>();
  for (const [indice, evento] of eventos.entries()) {
    const fecha = fechaEvento(evento);
    if (Number.isFinite(fecha)) ultimaActividad = Math.max(ultimaActividad ?? fecha, fecha);
    const documento = evento.documento;
    if (!documento || typeof documento !== 'object' || !('tareas' in documento) || !Array.isArray(documento.tareas)) continue;
    const actuales = new Map<string, TareaObjetivo>();
    for (const fase of documento.tareas) {
      // Fiber archiva la tarea interna con la identidad y el plan dentro de «entrada».
      const id = fase?.entrada?.id ?? fase?.id;
      if (typeof id !== 'string') continue;
      const actual: TareaObjetivo = { ...fase.entrada, ...fase, id, motivo: fase.motivo ?? '' };
      actuales.set(id, actual);
      const anterior = previas.get(id);
      const cambio = actual.estado !== anterior?.estado || actual.mision !== anterior?.mision;
      const integrada = !!actual.integrada_en && actual.integrada_en !== anterior?.integrada_en;
      const verificada = actual.estado === 'verificada';
      if (verificada && anterior?.estado !== 'verificada') fases[id] = fecha;
      if (verificada && integrada && !Number.isFinite(fases[id])) fases[id] = fecha;
      if (!Number.isFinite(fecha)) continue;
      const registrar = (tipo: HitoObjetivo['tipo']) => hitos.push({
        tipo, fecha, origen: typeof evento.secuencia === 'number' ? evento.secuencia : indice,
        fase: id, titulo: actual.plan_fase?.titulo, mision: actual.mision, detalle: actual.motivo,
        ...(tipo === 'integrada' ? { commit: actual.integrada_en } : {}),
      });
      if (integrada) registrar('integrada');
      if (verificada && anterior?.estado !== 'verificada' && (!integrada || anterior)) registrar('verificada');
      if (cambio && actual.estado === 'en_curso') registrar('iniciada');
      if (actual.espera_cuota && (actual.espera_cuota.hasta_unix !== anterior?.espera_cuota?.hasta_unix ||
        actual.espera_cuota.agente !== anterior?.espera_cuota?.agente)) registrar('cuota');
      else if (cambio || actual.motivo !== anterior?.motivo) {
        const fallo = ['fallida', 'fallida_auditoria', 'auditoria_incompleta', 'bloqueada', 'parcial'].includes(actual.estado);
        const conflicto = evento.tipo === 'conflicto_integracion' && actual.motivo.startsWith('CONFLICTO_INTEGRACION');
        const detenida = actual.estado === 'esperando_aprobacion' && /^(?:FAILED:|BLOQUEO:|SILENCIO:|Corrida interrumpida)/.test(actual.motivo);
        const reintento = actual.estado === 'pendiente' && anterior?.estado === 'en_curso' && !!actual.firma_error
          && (evento.tipo === 'resultado_intento' || evento.tipo === 'resultado_recuperado');
        if (fallo || conflicto || detenida || reintento) registrar('fallida');
      }
    }
    previas = actuales;
  }
  return { objetivo: ultimaVerificacion(eventos), fases, hitos, ultimaActividad };
}

function fechaEvento(evento: EventoObjetivo) {
  const at = Date.parse(evento.at ?? '');
  return Number.isFinite(at) ? at : Date.parse(evento.fecha ?? '');
}

export type HitoObjetivo = {
  tipo: 'iniciada' | 'verificada' | 'integrada' | 'fallida' | 'cuota';
  fecha: number;
  origen: number;
  fase: string;
  titulo?: string;
  mision?: string | null;
  detalle: string;
  commit?: string | null;
};
