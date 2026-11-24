// Servicio para fases detalladas, commit HEAD y actividad en vivo de corridas.
import { invoke } from '@tauri-apps/api/core';
import type { PasoLineaActividad, TipoCuerpoPaso } from './vistaCambios';

export type TipoPasoActividadRust = 'comando' | 'edicion' | 'lectura' | 'pensamiento' | 'texto';

export interface PasoActividadRust {
  id: string;
  tipo: TipoPasoActividadRust;
  titulo: string;
  subtitulo?: string | null;
  ruta?: string | null;
  duracion_ms?: number | null;
  fallo: boolean;
  en_curso: boolean;
  cuerpo_tipo?: TipoCuerpoPaso | null;
  cuerpo?: string | null;
  comando?: string | null;
  codigo_salida?: number | null;
}

export interface RespuestaActividadCorrida {
  pasos: PasoActividadRust[];
  total: number;
}

export type AreaFasePrevista = 'backend' | 'frontend' | 'pruebas' | 'docs' | 'datos' | 'otro';

export interface FasePrevista {
  id: string;
  titulo: string;
  area: AreaFasePrevista;
  detalle: string;
  archivos: string[];
}

export function gitHead(repo: string): Promise<string> {
  return invoke<string>('git_head', { repo });
}

export function actividadCorrida(mision: string, desde: number): Promise<RespuestaActividadCorrida> {
  return invoke<RespuestaActividadCorrida>('actividad_corrida', { mision, desde });
}

export function planificarFases(prompt: string, repo: string): Promise<FasePrevista[]> {
  return invoke<FasePrevista[]>('planificar_fases', { prompt, repo });
}

export const git_head = gitHead;
export const actividad_corrida = actividadCorrida;
export const planificar_fases = planificarFases;

function mapearTipoPaso(tipo: TipoPasoActividadRust): string {
  switch (tipo) {
    case 'comando':
      return 'exec';
    case 'edicion':
      return 'edit';
    case 'lectura':
      return 'read';
    case 'pensamiento':
      return 'pensamiento';
    case 'texto':
      return 'texto';
  }
}

/**
 * Convierte un paso recibido desde el comando Tauri `actividad_corrida`
 * al formato `PasoLineaActividad` usado por `LineaActividad.svelte`.
 */
export function convertirPasoActividad(paso: PasoActividadRust): PasoLineaActividad {
  return {
    id: paso.id,
    tipo: mapearTipoPaso(paso.tipo),
    titulo: paso.titulo,
    subtitulo: paso.subtitulo ?? undefined,
    ruta: paso.ruta ?? undefined,
    duracionMs: paso.duracion_ms ?? undefined,
    fallo: paso.fallo,
    enCurso: paso.en_curso,
    cuerpoTipo: paso.cuerpo_tipo ?? undefined,
    cuerpo: paso.cuerpo ?? undefined,
    comando: paso.comando ?? undefined,
    codigoSalida: paso.codigo_salida ?? undefined,
  };
}
