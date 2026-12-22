import { textoTrabajo } from '$lib/modulos/hoy/portadaHoyModelo';
import { tituloFase } from '$lib/modulos/tablero/fasesModelo';
import type { TareaObjetivo } from '$lib/servicios/objetivos';
import type { EstadoProyectoHoy, ObjetivoResumido } from '$lib/servicios/planVivo';
import { textoCierre, type CierreProyecto } from './cierre/recorridoModelo';

/** Un cierre que falló también espera una decisión, aunque todas las fases estén verificadas. */
export const estadoConCierre = (estado: EstadoProyectoHoy, cierre?: Pick<CierreProyecto, 'estado'> | null): EstadoProyectoHoy =>
  estado === 'terminado' && cierre?.estado === 'fallido' ? 'atencion' : estado;

export interface DatosFoco {
  estado: EstadoProyectoHoy;
  total: number;
  verificadas: number;
  /** Posición de la fase en juego. */
  indice?: number;
  fase?: Pick<TareaObjetivo, 'criterio' | 'plan_fase' | 'revision_manual' | 'estado'>;
  resumen?: Pick<ObjetivoResumido, 'agente' | 'ahora' | 'aviso'>;
  /** Nombre de la tarea, solo cuando el proyecto tiene varias. */
  tarea?: string;
  cierre?: Pick<CierreProyecto, 'estado' | 'error' | 'espera' | 'paso' | 'total' | 'web' | 'humo_superado'> | null;
}

/** Lo que dice la Portada en grande. El nombre del proyecto no se repite: ya está en la cabecera. */
export function textoFoco({ estado, total, verificadas, indice, fase, resumen, tarea, cierre }: DatosFoco): { sobre?: string; titulo: string; agente?: string; detalle: string } {
  const sigue = fase ? `Sigue «${tituloFase(fase)}».` : '';
  if (estado === 'atencion') {
    if (cierre?.estado === 'fallido') return { sobre: tarea, titulo: 'El cierre no terminó', detalle: cierre.error || 'Las fases están verificadas. Falta repetir la revisión final.' };
    return {
      sobre: [indice === undefined ? '' : `Fase ${indice + 1} de ${total}`, tarea].filter(Boolean).join(' · ') || undefined,
      titulo: resumen?.aviso?.titulo ?? (fase?.revision_manual && fase.estado === 'pendiente' ? 'Falta tu aprobación' : 'La fase se detuvo'),
      detalle: resumen?.aviso?.detalle ?? 'Quimera necesita tu decisión para seguir.',
    };
  }
  if (estado === 'trabajando') return { sobre: tarea, titulo: fase ? tituloFase(fase) : 'En marcha', agente: textoTrabajo({ agente: resumen?.agente }), detalle: resumen?.ahora ?? '' };
  if (estado === 'terminado') {
    if (cierre && cierre.estado !== 'terminado') return { sobre: tarea, titulo: 'Falta la revisión final', detalle: `${textoCierre(cierre as CierreProyecto)}.`.replace(/([….])\.$/, '$1') };
    const fases = total === 1 ? 'Su fase quedó verificada' : `Las ${total} fases quedaron verificadas`;
    return { sobre: tarea, titulo: 'Todo quedó listo', detalle: `${fases}${cierre?.humo_superado ? ' y la aplicación completa pasó la prueba final' : ''}.` };
  }
  if (estado === 'cancelado') return { sobre: tarea, titulo: 'Tarea cancelada', detalle: `${verificadas} de ${total} fases verificadas.` };
  if (!total) return { titulo: tarea ?? 'Sin fases todavía', detalle: 'Esta tarea todavía no tiene fases.' };
  if (estado === 'pausado') return { sobre: tarea, titulo: 'En pausa', detalle: sigue };
  return { sobre: tarea, titulo: 'En espera', detalle: [resumen?.ahora, sigue].filter(Boolean).join(' ') };
}

/** Las fases con algo que mostrar, de la más reciente a la más vieja. La que está en el foco no se repite. */
export function loUltimo<F extends Pick<TareaObjetivo, 'id' | 'mision' | 'historial_misiones'> & { estado?: TareaObjetivo['estado'] }>(fases: readonly F[], enFoco?: string, cuantas = 3): F[] {
  return fases.filter(f => f.id !== enFoco && f.estado !== 'pendiente' && (f.mision || f.historial_misiones?.length)).reverse().slice(0, cuantas);
}
