import type { TareaVisible } from '$lib/estado';
import type { ObjetivoPersistente, TareaObjetivo } from '$lib/modulos/persistente/contrato';
import type { AvanceFaseActiva } from '$lib/servicios/planVivo';
import type { Proyecto } from '$lib/tipos';
import type { FilaHoy } from './colaHoyModelo';

/** Identificador reservado de la fase de demostración (solo compilaciones debug). */
export const ID_OBJETIVO_DEMO_PLAN_VIVO = 'demo-plan-vivo-obj';

export interface CorridaPlanVivoDemo {
  tarea: TareaVisible;
  fase: TareaObjetivo;
  indice: number;
  total: number;
  clave: string;
  inicio: number;
  fila: FilaHoy;
  esDemo: true;
}

export function debugPlanVivoActivo(): boolean {
  return typeof __QUIMERA_DEBUG__ !== 'undefined' && __QUIMERA_DEBUG__;
}

/** Comprueba si un avance corresponde a la vista de prueba; en release siempre es `false`. */
export function esAvanceDemo(
  avance: AvanceFaseActiva | undefined,
  debug = debugPlanVivoActivo(),
): boolean {
  return debug && avance?.objetivo_id === ID_OBJETIVO_DEMO_PLAN_VIVO;
}

/**
 * Construye corridas sintéticas para mostrar `TarjetaPlanVivo` en Hoy cuando Rust
 * entrega la fase de ejemplo (`QUIMERA_PLAN_VIVO_DEMO=1`). En release devuelve `[]`.
 */
export function corridasDemoPlanVivo(
  avances: readonly AvanceFaseActiva[],
  clavesExistentes: ReadonlySet<string>,
  inicioDemoMs: number,
  debug = debugPlanVivoActivo(),
): CorridaPlanVivoDemo[] {
  if (!debug) return [];
  const salida: CorridaPlanVivoDemo[] = [];
  for (const avance of avances) {
    if (!esAvanceDemo(avance, debug)) continue;
    const clave = `${avance.objetivo_id}:${avance.tarea_id}`;
    if (clavesExistentes.has(clave)) continue;

    const total = Math.max(1, avance.total_fases);
    const indice = Math.min(Math.max(0, avance.fase_indice), total - 1);
    const fases: TareaObjetivo[] = Array.from({ length: total }, (_, idx) => {
      const esActiva = idx === indice;
      return {
        id: esActiva ? avance.tarea_id : `fase-${idx + 1}`,
        criterio: esActiva ? avance.fase_titulo : `Fase ${idx + 1}`,
        estado: idx < indice ? 'verificada' : esActiva ? 'en_curso' : 'pendiente',
        intentos: esActiva ? 2 : idx < indice ? 1 : 0,
        intentos_agente: esActiva ? 2 : 1,
        intentos_totales: esActiva ? 2 : 1,
        depende_de: [],
        revision_manual: false,
        archivos_aceptacion: [],
        agentes: [avance.agente_constructor || 'codex'],
        motivo: '',
        ...(esActiva
          ? {
              mision: avance.mision_id ?? undefined,
              plan_fase: {
                id: avance.tarea_id,
                titulo: avance.fase_titulo,
                area: 'frontend',
                detalle: avance.fase_titulo,
                archivos: [],
                pasos: avance.avance.pasos.map(p => p.texto),
              },
            }
          : {}),
      };
    });

    const fase = fases[indice];
    const proyecto = {
      id: avance.proyecto_id,
      nombre: avance.objetivo_titulo,
      iniciales: 'LV',
      color: 'var(--pri)',
      estado: 'curso',
      estadoTexto: 'En marcha',
      subtitulo: avance.fase_titulo,
      x: 0,
      y: 0,
    } as Proyecto;

    const objetivo: ObjetivoPersistente = {
      id: avance.objetivo_id,
      titulo: avance.objetivo_titulo,
      estado: 'en_curso',
      politica: {
        modo: 'supervisado',
        intentos_por_agente: 2,
        intentos_totales: 3,
        sustituciones: 1,
        estancamiento: 2,
      },
      creado_en: new Date(inicioDemoMs).toISOString(),
      pausado: false,
      cancelado: false,
      vencido: false,
      invocaciones_reservadas: 2,
      revision_plan: 1,
      avisos: [],
      tareas: fases,
    };

    const tarea: TareaVisible = {
      id: avance.objetivo_id,
      proyecto,
      objetivo,
      titulo: avance.objetivo_titulo,
      estado: 'trabajando',
      agente: avance.agente_constructor || 'codex',
      firma: `demo:${avance.objetivo_id}:${avance.tarea_id}`,
      fijada: false,
    };

    salida.push({
      tarea,
      fase,
      indice,
      total,
      clave,
      inicio: inicioDemoMs,
      fila: { tarea: avance.objetivo_id, fase: avance.tarea_id, grupo: 'curso' },
      esDemo: true,
    });
  }
  return salida;
}
