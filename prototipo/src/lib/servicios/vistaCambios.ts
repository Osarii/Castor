import { invoke } from '@tauri-apps/api/core';

export type TipoLineaDiff = 'igual' | 'agregada' | 'quitada';

export interface LineaDiff {
  tipo: TipoLineaDiff;
  contenido: string;
  num_antes: number | null;
  num_despues: number | null;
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
  ruta?: string | null;
  cuerpoTipo?: TipoCuerpoPaso;
  cuerpo?: string;
  lineasDiff?: LineaDiff[];
}

export function diffLineas(antes: string, despues: string): Promise<LineaDiff[]> {
  return invoke<LineaDiff[]>('diff_lineas', { antes, despues });
}
