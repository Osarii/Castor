import { invoke } from '@tauri-apps/api/core';
import { CONFIRMACION_COMPLETO, normalizarModo, type ModoPermisos } from './modelo';
import type { NuevoObjetivoInput } from '$lib/servicios/objetivos';

const CLAVE = 'quimera-permisos-v1';
export function leerModoPredeterminado(): ModoPermisos {
  try { return normalizarModo(localStorage.getItem(CLAVE) ?? 'completo'); } catch { return 'completo'; }
}
export function guardarModoPredeterminado(modo: ModoPermisos): void {
  localStorage.setItem(CLAVE, modo);
}
export async function cambiarPermisos(id: string, modo: ModoPermisos, archivos: string[]): Promise<unknown> {
  return invoke('objetivos', { accion: 'cambiar_permisos', datos: { id, modo, archivos, confirmado: true } });
}

export function prepararPermisos(datos: NuevoObjetivoInput): NuevoObjetivoInput {
  const predeterminado = leerModoPredeterminado();
  const modo = datos.politica.permisos == null ? predeterminado : normalizarModo(datos.politica.permisos);
  if (modo === 'completo' && !datos.permisos_confirmados && predeterminado !== 'completo' && !window.confirm(CONFIRMACION_COMPLETO)) {
    throw new Error('No se confirmó el modo Completo.');
  }
  return { ...datos, permisos_confirmados: modo === 'completo', politica: { ...datos.politica, permisos: modo } };
}
