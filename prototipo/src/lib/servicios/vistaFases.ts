// Servicio para fases detalladas, commit HEAD y actividad en vivo de corridas.
import { Channel, invoke } from '@tauri-apps/api/core';
import { prepararPermisos } from '$lib/modulos/permisos/servicio';
import type { NuevoObjetivoInput, ObjetivoPersistente } from './objetivos';
import type { PasoLineaActividad, TipoCuerpoPaso } from './vistaCambios';
import { actividadEstres } from '$lib/modulos/persistente/estresPintadoModelo';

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
  uso_en_curso?: Record<string, { llamadas: number; tokens: import('./consumo').Uso }>;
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
  requisitos?: string[];
  lote_datos?: { serie: string; desde: number; hasta: number; total: number; bytes_estimados: number };
}

export function gitHead(repo: string): Promise<string> {
  return invoke<string>('git_head', { repo });
}

export async function actividadCorrida(mision: string, desde: number): Promise<RespuestaActividadCorrida> {
  const simulada = actividadEstres(mision, desde);
  if (simulada) return simulada;
  return invoke<RespuestaActividadCorrida>('actividad_corrida', { mision, desde });
}

export async function resumenCorrida(mision: string): Promise<RespuestaActividadCorrida> {
  const simulada = actividadEstres(mision, 0, true);
  if (simulada) return simulada;
  return invoke<RespuestaActividadCorrida>('actividad_corrida', { mision, desde: 0, resumen: true });
}

export type AgentePlan = 'codex' | 'claude' | 'agy' | 'gemini' | 'personalizado' | 'ollama' | 'deepseek' | 'openrouter';

export type TipoProyecto =
  | 'landing'
  | 'sitio_web'
  | 'tienda'
  | 'erp'
  | 'crm'
  | 'panel_admin'
  | 'api'
  | 'app_movil'
  | 'app_escritorio'
  | 'automatizacion'
  | 'datos'
  | 'juego'
  | 'otro';

export type CapaStackNombre = 'frontend' | 'backend' | 'base_de_datos' | 'pruebas' | 'despliegue';

export interface CapaStack {
  capa: CapaStackNombre;
  tecnologia: string;
  motivo: string;
}

export interface TecnologiaDetectada {
  capa: string;
  tecnologia: string;
  evidencia: string;
}

export interface ContextoProyectoDetectado {
  repo: string;
  base_commit: string;
  archivos_codigo: string[];
  archivos_pruebas: string[];
  comando_pruebas: string | null;
  stack_detectado?: TecnologiaDetectada[];
}

export interface DatoFaltante {
  clave: string;
  pregunta: string;
  obligatorio: boolean;
}

export interface RevisionPedido {
  prompt: string;
  tipo_proyecto?: TipoProyecto;
  stack: CapaStack[];
  palabras_skills: string[];
  datos_faltantes?: DatoFaltante[];
}

export interface SkillGenerada {
  name: string;
  description: string;
  contenido: string;
}

export function detectarContextoProyecto(repo: string): Promise<ContextoProyectoDetectado> {
  return invoke<ContextoProyectoDetectado>('detectar_contexto_proyecto', { repo });
}

export type TipoRequisito = 'funcion' | 'restriccion' | 'proceso' | 'exclusion';
export interface RequisitoPlan {
  id: string;
  texto: string;
  tipo: TipoRequisito;
  fragmentos: string[];
  de_la_persona?: boolean;
}
export interface RevisionRequisitos {
  requisitos: RequisitoPlan[];
  fragmentos: { id: string; texto: string; titulos: number[] }[];
  titulos: string[];
  contexto: { id: string; motivo: string }[];
}
export type AvancePorPartes = { etapa: 'esqueleto' | 'control' | 'extraccion' }
  | { etapa: 'detalle'; numero: number; total: number };

export function extraerRequisitosPlan(
  prompt: string, repo: string, agente: AgentePlan, cuenta: string, confirmado: boolean,
  modeloPlan?: string, proyectoPlan?: string,
): Promise<RevisionRequisitos> {
  return invoke('extraer_requisitos_plan', { prompt, repo, agente, cuenta, confirmado, modeloPlan, proyectoPlan });
}

export function planificarFases(
  prompt: string,
  repo: string,
  agente: AgentePlan,
  cuenta: string,
  confirmado: boolean,
  modeloPlan?: string,
  proyectoPlan?: string,
  stackElegido?: CapaStack[],
  revision?: { requisitos: RequisitoPlan[]; alAvanzar: (avance: AvancePorPartes) => void },
): Promise<FasePrevista[]> {
  const avance = revision && new Channel<AvancePorPartes>(revision.alAvanzar);
  return invoke<FasePrevista[]>('planificar_fases', {
    prompt,
    repo,
    agente,
    cuenta,
    confirmado,
    modeloPlan,
    proyectoPlan,
    ...(stackElegido?.length ? { stackElegido } : {}),
    ...(revision ? { requisitosRevisados: revision.requisitos, avance } : {}),
  });
}

export interface RevisionFases {
  prompt: string;
  pedidoOriginal?: string;
  fasesEditadas: FasePrevista[];
  revisionRequisitos?: { requisitos: RequisitoPlan[]; retirados: string[] };
  concurrenciaMaximaFases: number;
  repartirCuentas: boolean;
  cuentasFases: Record<string, string>;
  cuentasReparto?: Record<string, string[]>;
  stackElegido?: CapaStack[];
  tipoProyecto?: TipoProyecto;
}

export async function mejorarPromptFases(
  prompt: string,
  repo: string,
  agente: AgentePlan,
  cuenta: string,
  confirmado: boolean,
  modeloPlan?: string,
  proyectoPlan?: string,
): Promise<RevisionPedido> {
  const res = await invoke<RevisionPedido | string>('mejorar_prompt_fases', {
    prompt,
    repo,
    agente,
    cuenta,
    confirmado,
    modeloPlan,
    proyectoPlan,
  });
  if (typeof res === 'string') {
    return { prompt: res, stack: [], palabras_skills: [] };
  }
  return {
    prompt: res.prompt,
    tipo_proyecto: res.tipo_proyecto,
    stack: Array.isArray(res.stack) ? res.stack : [],
    palabras_skills: Array.isArray(res.palabras_skills) ? res.palabras_skills : [],
    datos_faltantes: Array.isArray(res.datos_faltantes) ? res.datos_faltantes : undefined,
  };
}

export function redactarSkillProyecto(
  prompt: string,
  repo: string,
  agente: AgentePlan,
  cuenta: string,
  confirmado: boolean,
  modeloPlan?: string,
  proyectoPlan?: string,
  tipoProyecto?: TipoProyecto,
  stackElegido?: CapaStack[],
): Promise<SkillGenerada> {
  return invoke<SkillGenerada>('redactar_skill_proyecto', {
    prompt,
    repo,
    agente,
    cuenta,
    confirmado,
    modeloPlan,
    proyectoPlan,
    ...(tipoProyecto ? { tipoProyecto } : {}),
    ...(stackElegido?.length ? { stackElegido } : {}),
  });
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
    ...(opciones.pedidoOriginal ? { pedidoOriginal: opciones.pedidoOriginal } : {}),
    repo,
    plantilla,
    maxFasesPorCorrida: opciones.maxFasesPorCorrida ?? null,
    concurrenciaMaximaFases: opciones.concurrenciaMaximaFases ?? 1,
    repartirCuentas: opciones.repartirCuentas ?? false,
    ...(opciones.fasesEditadas ? { fasesEditadas: opciones.fasesEditadas } : {}),
    ...(opciones.revisionRequisitos ? { revisionRequisitos: opciones.revisionRequisitos } : {}),
    cuentasFases: opciones.cuentasFases && Object.keys(opciones.cuentasFases).length ? opciones.cuentasFases : null,
    cuentasReparto: opciones.cuentasReparto && Object.keys(opciones.cuentasReparto).length ? opciones.cuentasReparto : null,
    ...(opciones.stackElegido?.length ? { stackElegido: opciones.stackElegido } : {}),
    ...(opciones.tipoProyecto ? { tipoProyecto: opciones.tipoProyecto } : {}),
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
