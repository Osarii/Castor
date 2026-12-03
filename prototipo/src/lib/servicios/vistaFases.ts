// Servicio para fases detalladas, commit HEAD y actividad en vivo de corridas.
import { invoke } from '@tauri-apps/api/core';
import { prepararPermisos } from '$lib/modulos/permisos/servicio';
import type { NuevoObjetivoInput } from './objetivos';
import type { PasoLineaActividad, TipoCuerpoPaso } from './vistaCambios';

export type TipoPasoActividadRust =
  | 'comando'
  | 'edicion'
  | 'lectura'
  | 'pensamiento'
  | 'texto'
  | 'salida'
  | 'fin'
  | (string & {});

export interface PasoActividadRust {
  ts?: number | null;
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

export function planificarFases(prompt: string, repo: string, agente: 'codex' | 'claude' | 'agy', cuenta: string, confirmado: boolean): Promise<FasePrevista[]> {
  return invoke<FasePrevista[]>('planificar_fases', { prompt, repo, agente, cuenta, confirmado });
}

/** Crea el objetivo por fases; `cuentasFases` (fase→cuenta) gana siempre sobre el reparto. */
export function crearObjetivoPorFases(
  prompt: string,
  repo: string,
  plantilla: unknown,
  opciones: { maxFasesPorCorrida?: number; concurrenciaMaximaFases?: number; repartirCuentas?: boolean; cuentasFases?: Record<string, string>; cuentasReparto?: Record<string, string[]> } = {},
): Promise<unknown> {
  if (plantilla && typeof plantilla === 'object' && 'politica' in plantilla) plantilla = prepararPermisos(plantilla as NuevoObjetivoInput);
  return invoke('crear_objetivo_por_fases', {
    prompt,
    repo,
    plantilla,
    maxFasesPorCorrida: opciones.maxFasesPorCorrida ?? null,
    concurrenciaMaximaFases: opciones.concurrenciaMaximaFases ?? 1,
    repartirCuentas: opciones.repartirCuentas ?? false,
    cuentasFases: opciones.cuentasFases && Object.keys(opciones.cuentasFases).length ? opciones.cuentasFases : null,
    cuentasReparto: opciones.cuentasReparto && Object.keys(opciones.cuentasReparto).length ? opciones.cuentasReparto : null,
  });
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
    case 'salida':
      return 'salida';
    case 'fin':
      return 'fin';
    case 'texto':
      return 'texto';
    default:
      return tipo || 'texto';
  }
}

function vistaPreviaLinea(cuerpo?: string | null): string | undefined {
  if (!cuerpo) return undefined;
  const primera = cuerpo
    .split('\n')
    .map((l) => l.trim())
    .find(Boolean);
  if (!primera) return undefined;
  return primera.length > 110 ? `${primera.slice(0, 107)}…` : primera;
}

/**
 * Convierte un paso recibido desde el comando Tauri `actividad_corrida`
 * al formato `PasoLineaActividad` usado por `LineaActividad.svelte`.
 */
export function convertirPasoActividad(paso: PasoActividadRust): PasoLineaActividad {
  const tipo = mapearTipoPaso(paso.tipo);
  const falloPorCodigo = typeof paso.codigo_salida === 'number' && paso.codigo_salida !== 0;
  const subtitulo =
    paso.subtitulo ??
    (tipo === 'salida' ? vistaPreviaLinea(paso.cuerpo) : undefined) ??
    (tipo === 'fin' && typeof paso.codigo_salida === 'number' ? `código ${paso.codigo_salida}` : undefined);

  return {
    id: paso.id,
    tipo,
    titulo: paso.titulo,
    subtitulo,
    ruta: paso.ruta ?? undefined,
    duracionMs: paso.duracion_ms ?? undefined,
    fallo: Boolean(paso.fallo || falloPorCodigo),
    enCurso: paso.en_curso,
    cuerpoTipo: paso.cuerpo_tipo ?? undefined,
    cuerpo: paso.cuerpo ?? undefined,
    comando: paso.comando ?? undefined,
    codigoSalida: paso.codigo_salida ?? undefined,
  };
}
