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

export interface RespuestaPreguntaFase {
  texto: string;
  contexto_bytes: number;
}

export async function avanceFasesEnCurso(): Promise<AvanceFaseActiva[]> {
  if (!enEscritorio) return [];
  return invoke<AvanceFaseActiva[]>('avance_fases_en_curso');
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
