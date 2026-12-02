// Corridas de Fiber guardadas en disco (evidencia real). Solo existen dentro de la app de escritorio.
import { invoke } from '@tauri-apps/api/core';
import type { Evidencia } from '$lib/modulos/lienzo/orquestacion';
import type { ProgresoTraza } from '$lib/modulos/lienzo/trazaModelo';

export type CorridaActiva = { run_id: string; project_id: string; status: string; progreso: ProgresoTraza | null };

export const fiber = $state({
  corridas: [] as Evidencia[],
  cargado: false,
  error: null as string | null,
  activa: null as CorridaActiva | null,
});

let temporizador: ReturnType<typeof setTimeout> | undefined;
let seguidores = 0;
let generacion = 0;

function oculto(): boolean {
  return typeof document !== 'undefined' && document.hidden;
}

function alCambiarVisibilidad() {
  clearTimeout(temporizador);
  if (!seguidores || oculto()) return;
  void leerProgreso(++generacion);
}

async function leerProgreso(version: number) {
  if (oculto()) return;
  try {
    const anterior = fiber.activa;
    const actual = await invoke<CorridaActiva | null>('progreso_fiber');
    if (version !== generacion) return;
    fiber.activa = actual;
    if (actual?.status === 'RUNNING') {
      if (!oculto()) temporizador = setTimeout(() => void leerProgreso(version), 1500);
    } else if (anterior?.status === 'RUNNING' || actual) {
      await cargarCorridas();
    }
  } catch (e) {
    if (version === generacion) fiber.error = e instanceof Error ? e.message : String(e);
  }
}

export function iniciarSeguimiento() {
  if (typeof window === 'undefined' || !('__TAURI_INTERNALS__' in window)) return;
  seguidores++;
  if (seguidores === 1) {
    if (typeof document !== 'undefined') document.addEventListener('visibilitychange', alCambiarVisibilidad);
    void leerProgreso(++generacion);
  }
}

export function actualizarSeguimiento() {
  if (!seguidores) return;
  clearTimeout(temporizador);
  void leerProgreso(++generacion);
}

export function detenerSeguimiento() {
  if (seguidores > 0 && --seguidores === 0) {
    generacion++;
    clearTimeout(temporizador);
    if (typeof document !== 'undefined') document.removeEventListener('visibilitychange', alCambiarVisibilidad);
  }
}

export async function cargarCorridas() {
  if (typeof window === 'undefined' || !('__TAURI_INTERNALS__' in window)) {
    fiber.cargado = true;
    return;
  }
  try {
    fiber.corridas = await invoke<Evidencia[]>('corridas_fiber');
    fiber.error = null;
  } catch (e) {
    fiber.error = e instanceof Error ? e.message : String(e);
  }
  fiber.cargado = true;
}

/** Agente elegido en el diagrama del proyecto abierto (abre su historial). */
export const seleccion = $state({ agente: null as import('$lib/modulos/lienzo/orquestacion').IdAgente | null, corrida: null as string | null });
