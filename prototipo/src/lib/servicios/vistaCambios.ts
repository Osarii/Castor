import { invoke } from '@tauri-apps/api/core';

export type TipoLineaDiff = 'igual' | 'agregada' | 'quitada';

export interface LineaDiff {
  tipo: TipoLineaDiff;
  contenido: string;
  num_antes: number | null;
  num_despues: number | null;
}

export interface PasoActividadResumen {
  tipo: string;
  ruta?: string | null;
  fallo: boolean;
}

export interface ChurnCuadros {
  verdes: number;
  rojos: number;
}

export type EstadoArchivo = 'M' | 'A' | 'R' | 'D';

export interface ArchivoCambiado {
  ruta: string;
  estado: EstadoArchivo;
  agregadas: number;
  borradas: number;
  churn?: ChurnCuadros;
  rutaAnterior?: string;
}

export type TipoCuerpoPaso = 'terminal' | 'diff' | 'codigo' | 'pensamiento' | 'texto';

export interface PasoLineaActividad {
  id: string;
  tipo: string;
  titulo: string;
  subtitulo?: string;
  ruta?: string | null;
  duracionMs?: number;
  fallo?: boolean;
  enCurso?: boolean;
  cuerpoTipo?: TipoCuerpoPaso;
  cuerpo?: string;
  lineasDiff?: LineaDiff[];
  comando?: string;
  codigoSalida?: number;
}

export interface GrupoActividad {
  id: string;
  resumen: string;
  etiqueta?: string;
  pasos: PasoLineaActividad[];
  abiertoInicial?: boolean;
}

export function diffLineas(antes: string, despues: string): Promise<LineaDiff[]> {
  return invoke<LineaDiff[]>('diff_lineas', { antes, despues });
}

export function resumenActividad(pasos: PasoActividadResumen[]): Promise<string> {
  return invoke<string>('resumen_actividad', { pasos });
}

export function churnCuadros(agregadas: number, borradas: number): Promise<ChurnCuadros> {
  return invoke<ChurnCuadros>('churn_cuadros', { agregadas, borradas });
}
