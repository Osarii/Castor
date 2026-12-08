// Servicio para fases detalladas, commit HEAD y actividad en vivo de corridas.
import { invoke } from '@tauri-apps/api/core';
import { prepararPermisos } from '$lib/modulos/permisos/servicio';
import type { NuevoObjetivoInput, ObjetivoPersistente } from './objetivos';
import type { PasoLineaActividad, TipoCuerpoPaso } from './vistaCambios';

export type TipoPasoActividadRust =
  | 'comando'
  | 'edicion'
  | 'lectura'
  | 'pensamiento'
  | 'texto'
  | 'salida'
  | 'fin'
  | 'archivo'
  | (string & {});

export interface PasoActividadRust {
  id: string;
  ts?: number | null;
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
  agente?: string | null;
  rol?: string | null;
}

export interface PasoVivoCorrida {
  tipo: string;
  inicio_ms: number;
  agente: string | null;
  rol: string | null;
}

export interface RespuestaActividadCorrida {
  pasos: PasoActividadRust[];
  total: number;
  paso_vivo?: PasoVivoCorrida | null;
  ultimo_evento_ms?: number | null;
  huella_sistema?: { escrituras_bloqueadas: number; no_disponible: boolean };
}

export type AreaFasePrevista = 'backend' | 'frontend' | 'integracion' | 'pruebas' | 'docs' | 'datos' | 'otro';

export interface FasePrevista {
  id: string;
  titulo: string;
  area: AreaFasePrevista;
  detalle: string;
  archivos: string[];
  agente?: 'codex' | 'claude' | 'antigravity';
  objetivo?: string;
  pasos?: string[];
  criterios?: string[];
  pruebas?: string[];
  comando_pruebas?: string;
  ruta_captura?: string;
  endpoints?: string[];
  depende_de?: string[];
  motivo_fase_unica?: string;
}

export function gitHead(repo: string): Promise<string> {
  return invoke<string>('git_head', { repo });
}

export function actividadCorrida(mision: string, desde: number): Promise<RespuestaActividadCorrida> {
  return invoke<RespuestaActividadCorrida>('actividad_corrida', { mision, desde });
}

export type AgentePlan = 'codex' | 'claude' | 'agy' | 'gemini' | 'personalizado' | 'ollama' | 'deepseek' | 'openrouter';

export function planificarFases(prompt: string, repo: string, agente: AgentePlan, cuenta: string, confirmado: boolean, modeloPlan?: string, proyectoPlan?: string): Promise<FasePrevista[]> {
  return invoke<FasePrevista[]>('planificar_fases', { prompt, repo, agente, cuenta, confirmado, modeloPlan, proyectoPlan });
}

export interface RevisionFases {
  prompt: string;
  fasesEditadas: FasePrevista[];
  concurrenciaMaximaFases: number;
  repartirCuentas: boolean;
  cuentasFases: Record<string, string>;
  cuentasReparto?: Record<string, string[]>;
}

export function mejorarPromptFases(prompt: string, repo: string, agente: AgentePlan, cuenta: string, confirmado: boolean, modeloPlan?: string, proyectoPlan?: string): Promise<string> {
  return invoke('mejorar_prompt_fases', { prompt, repo, agente, cuenta, confirmado, modeloPlan, proyectoPlan });
}

/** Crea el objetivo por fases; `cuentasFases` (fase→cuenta) gana siempre sobre el reparto. */
export function crearObjetivoPorFases(
  prompt: string,
  repo: string,
  plantilla: unknown,
  opciones: Partial<RevisionFases> & { maxFasesPorCorrida?: number } = {},
): Promise<ObjetivoPersistente> {
  if (plantilla && typeof plantilla === 'object' && 'politica' in plantilla) plantilla = prepararPermisos(plantilla as NuevoObjetivoInput);
  return invoke('crear_objetivo_por_fases', {
    prompt,
    repo,
    plantilla,
    maxFasesPorCorrida: opciones.maxFasesPorCorrida ?? null,
    concurrenciaMaximaFases: opciones.concurrenciaMaximaFases ?? 1,
    repartirCuentas: opciones.repartirCuentas ?? false,
    ...(opciones.fasesEditadas ? { fasesEditadas: opciones.fasesEditadas } : {}),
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

/** Conserva los datos que usa el panel de archivos y diferencias. */
export function convertirPasoActividad(paso: PasoActividadRust): PasoLineaActividad {
  return {
    id: paso.id,
    tipo: mapearTipoPaso(paso.tipo),
    ruta: paso.ruta ?? undefined,
    cuerpoTipo: paso.cuerpo_tipo ?? undefined,
    cuerpo: paso.cuerpo ?? undefined,
  };
}
