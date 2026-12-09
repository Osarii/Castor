import type { EventoObjetivo } from '$lib/servicios/objetivos';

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
    if (actual && !cerrado) fecha = Date.parse(evento.at || evento.fecha || '');
    cerrado = actual;
  }
  return cerrado ? fecha : NaN;
}

/** Registra cada entrada a VERIFIED, incluidas verificaciones parciales del objetivo. */
export function verificacionesDesdeBitacora(eventos: readonly EventoObjetivo[]) {
  const fases: Record<string, number> = Object.create(null);
  let previas = new Set<string>();
  for (const evento of eventos) {
    const documento = evento.documento;
    if (!documento || typeof documento !== 'object' || !('tareas' in documento) || !Array.isArray(documento.tareas)) continue;
    const actuales = new Set<string>();
    for (const fase of documento.tareas) {
      if (fase?.estado !== 'verificada' || typeof fase.id !== 'string') continue;
      actuales.add(fase.id);
      if (!previas.has(fase.id)) fases[fase.id] = Date.parse(evento.at || evento.fecha || '');
    }
    previas = actuales;
  }
  return { objetivo: ultimaVerificacion(eventos), fases };
}
