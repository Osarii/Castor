import { invoke } from '@tauri-apps/api/core';
import { enEscritorio } from '$lib/shell/escritorio.svelte';
import type { Proveedor } from '$lib/modulos/asistente/modelo';

export type EstadoPasoPlan = 'hecho' | 'en_curso' | 'pendiente';

export interface PasoPlanAvance {
  indice: number;
  texto: string;
  estado: EstadoPasoPlan;
  evidencia?: string[];
}

export interface AvanceFase {
  tiene_reporte: boolean;
  paso_actual: number | null;
  pasos_hechos: number;
  total_pasos: number;
  pasos: PasoPlanAvance[];
  supuestos: string[];
  pruebas_pasadas?: number | null;
  tiene_captura?: boolean;
}

export type EstadoActividadAhora =
  | 'preparando'
  | 'construyendo'
  | 'revisando'
  | 'reintentando'
  | 'esperando_cuota';

export interface EventoAgrupado {
  texto: string;
  cantidad: number;
  fallo: boolean;
  ultimo_ts?: number | null;
}

export interface ResumenAhora {
  frase: string;
  estado: EstadoActividadAhora;
  ultimos_eventos?: EventoAgrupado[];
  resumen_repeticiones?: string | null;
}

export interface AvanceFaseActiva {
  objetivo_id: string;
  objetivo_titulo: string;
  proyecto_id: string;
  tarea_id: string;
  fase_indice: number;
  total_fases: number;
  fase_titulo: string;
  mision_id?: string | null;
  agente_constructor: string;
  agente_revisor: string;
  avance: AvanceFase;
  ahora: ResumenAhora;
}

export interface NotaRelevoFase {
  texto: string;
  hora_ms: number | null;
  agente: string;
}

export interface LecturaFaseTablero {
  objetivo_id: string;
  fase_id: string;
  mision: string | null;
  avance: AvanceFaseActiva | null;
  revisando: boolean;
  notas: NotaRelevoFase[];
}

export interface RespuestaPreguntaFase {
  texto: string;
  contexto_bytes: number;
}

export type CategoriaProyectoHoy = 'en_curso' | 'fallo' | 'pausado' | 'terminado' | 'sin_fases';

export type AccionProyectoHoy =
  | 'Ir a la fase'
  | 'Reanudar'
  | 'Volver a auditar'
  | 'Abrir'
  | 'Ver recorrido';

export interface ResumenObjetivoHoy {
  objetivo_id: string;
  proyecto_id: string;
  fase_id?: string | null;
  fase_indice?: number | null;
  total_fases: number;
  categoria: CategoriaProyectoHoy;
  etiqueta_estado: string;
  razon: string;
  accion: AccionProyectoHoy;
  necesita_de_vos: boolean;
  terminado: boolean;
}

export type EstadoFaseHoy = 'verificada' | 'en_curso' | 'atencion' | 'pendiente' | 'descartada';
export type EstadoProyectoHoy = 'trabajando' | 'atencion' | 'pausado' | 'en_espera' | 'terminado' | 'cancelado';
export type NombreAccionHoy = 'continuar' | 'volver_a_auditar' | 'pausar' | 'cancelar_fase';

/** Acción que el motor admite ahora. Sin `fase` actúa sobre el proyecto entero. */
export interface AccionPosibleHoy {
  accion: NombreAccionHoy;
  fase?: string;
  usa_cuota: boolean;
}

/** Resumen de un objetivo, el mismo que recibe el teléfono. `id` es el objetivo. */
export interface ObjetivoResumido {
  id: string;
  titulo: string;
  estado: EstadoProyectoHoy;
  fases: { id: string; titulo: string; estado: EstadoFaseHoy }[];
  fase_actual?: number;
  ahora?: string;
  agente?: string;
  aviso?: { fase: string; titulo: string; detalle: string; revisor?: string };
  acciones: AccionPosibleHoy[];
}

export interface PortadaHoy {
  estado: 'trabajando' | 'te_necesita' | 'reposo';
  foco?: ObjetivoResumido & { archivos_cambiados?: number };
  proyectos: ObjetivoResumido[];
  listos: number;
  reposo: string;
}

export interface CandidatoHoy {
  objetivo: string;
  antiguo: boolean;
}

export type TonoCuota = 'rojo' | 'ambar' | 'verde' | 'neutro';

export interface ResumenCuotaCuenta {
  id: string;
  proveedor: string;
  proveedor_nombre: string;
  cuenta_id: string;
  cuenta_nombre: string;
  sesion_disponible?: number | null;
  sesion_reinicio_unix?: number | null;
  sesion_reinicio_texto?: string | null;
  semana_disponible?: number | null;
  semana_reinicio_unix?: number | null;
  semana_reinicio_texto?: string | null;
  tono: TonoCuota;
  sin_dato: boolean;
  motivo?: string | null;
}

export async function avanceFasesEnCurso(): Promise<AvanceFaseActiva[]> {
  if (!enEscritorio) return [];
  return invoke<AvanceFaseActiva[]>('avance_fases_en_curso');
}

export async function resumenHoyProyectos(): Promise<ResumenObjetivoHoy[]> {
  if (!enEscritorio) return [];
  return invoke<ResumenObjetivoHoy[]>('resumen_hoy_proyectos');
}

export async function portadaHoy(candidatos: CandidatoHoy[]): Promise<PortadaHoy> {
  if (!enEscritorio) return { estado: 'reposo', proyectos: [], listos: 0, reposo: 'Los proyectos se construyen desde la app de escritorio.' };
  return invoke<PortadaHoy>('portada_hoy', { candidatos });
}

export async function cuotasResumenHoy(): Promise<ResumenCuotaCuenta[]> {
  if (!enEscritorio) return [];
  return invoke<ResumenCuotaCuenta[]>('cuotas_resumen_hoy');
}

export async function preguntarFaseEnCurso(params: {
  id: string;
  proveedor: Proveedor;
  objetivoId: string;
  tareaId: string;
  pregunta: string;
  cuenta?: string;
}): Promise<RespuestaPreguntaFase> {
  return invoke<RespuestaPreguntaFase>('preguntar_fase_en_curso', {
    id: params.id,
    proveedor: params.proveedor,
    objetivoId: params.objetivoId,
    tareaId: params.tareaId,
    pregunta: params.pregunta,
    cuenta: params.cuenta ?? null,
  });
}
