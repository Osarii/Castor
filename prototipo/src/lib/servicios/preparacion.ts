import { invoke } from '@tauri-apps/api/core';

export interface EstadoPreparacion {
  presente: boolean;
  aprobado: boolean;
  hash: string | null;
  preparacion: string[];
  limpieza: string[];
  red: boolean;
  timeout_segundos: number;
  commit: string;
}

type Llamar = <T>(comando: string, datos: Record<string, unknown>) => Promise<T>;

export function crearServicioPreparacion(llamar: Llamar = invoke) {
  return {
    estado(repo: string, commit?: string) { return llamar<EstadoPreparacion>('preparacion_estado', { repo, commit: commit || null }); },
    aprobar(repo: string, commit: string, hash: string) { return llamar<void>('preparacion_aprobar', { repo, commit, hash }); },
    revocar(repo: string) { return llamar<void>('preparacion_revocar', { repo }); },
    dependencias(repo: string) { return llamar<EstadoPreparacion | null>('dependencias_estado', { repo }); },
    aprobarDependencias(repo: string, commit: string) { return llamar<void>('dependencias_aprobar', { repo, commit }); },
  };
}

export const preparacionProyecto = crearServicioPreparacion();
