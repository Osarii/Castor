import type { TareaObjetivo } from '$lib/servicios/objetivos';
import type { Evidencia } from '$lib/modulos/lienzo/orquestacion';

export function evidenciaDeFase(tarea: TareaObjetivo, corridas: Evidencia[]): Evidencia[] {
  const ids = new Set([...(tarea.historial_misiones ?? []), tarea.mision].filter(Boolean));
  return corridas.filter((corrida) => ids.has(corrida.run_id));
}

export function duracionCorrida(corrida: { receipts: Array<{ start_ms?: number; end_ms?: number }> }): number | null {
  const completos = corrida.receipts.filter((r) => typeof r.start_ms === 'number' && typeof r.end_ms === 'number');
  return completos.length ? Math.max(...completos.map((r) => r.end_ms!)) - Math.min(...completos.map((r) => r.start_ms!)) : null;
}

export function puedeIntegrarFase(tarea: TareaObjetivo): boolean {
  return tarea.estado === 'verificada' && !!tarea.rama_fase && !tarea.integrada_en;
}

export function puedeCancelarFase(tarea: TareaObjetivo): boolean {
  return tarea.estado === 'en_curso';
}

/** Solo una fase que ya chocó al integrarse puede descartar su rama y ejecutarse otra vez. */
export function puedeReejecutarFase(tarea: TareaObjetivo): boolean {
  return puedeIntegrarFase(tarea) && !!tarea.motivo?.startsWith('CONFLICTO_INTEGRACION');
}

export function esConflictoIntegracion(error: unknown): boolean {
  return String(error).includes('CONFLICTO_INTEGRACION');
}
