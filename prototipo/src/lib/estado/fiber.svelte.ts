// Corridas de Fiber guardadas en disco (evidencia real). Solo existen dentro de la app de escritorio.
import { invoke } from '@tauri-apps/api/core';
import type { Evidencia } from '$lib/modulos/lienzo/orquestacion';

export const fiber = $state({
  corridas: [] as Evidencia[],
  cargado: false,
  error: null as string | null,
});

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
