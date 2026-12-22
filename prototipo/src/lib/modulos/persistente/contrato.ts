import type { ModoPermisos } from '$lib/modulos/permisos/modelo';
import type { Capture } from '$lib/modulos/design/service';

export type ModoObjetivo = 'supervisado' | 'semiautonomo' | 'autonomo_controlado';

export type EstadoObjetivo =
  | 'pausado'
  | 'en_curso'
  | 'esperando_operador'
  | 'verificado'
  | 'cancelado'
  | 'bloqueado';

export type EstadoTarea =
  | 'pendiente'
  | 'esperando_aprobacion'
  | 'en_curso'
  | 'verificada'
  | 'fallida'
  | 'fallida_auditoria'
  | 'auditoria_incompleta'
  | 'descartada'
  | 'bloqueada'
  | 'parcial';

export interface VentanaUtc {
  dias: number[];
  inicio: number; // minutos desde 00:00 (0..1439)
  fin: number; // minutos desde 00:00 (0..1439)
}

export interface ConfigDestrabador {
  activado: boolean;
  max_intervenciones: number;
  rondas?: number;
  max_bytes?: number;
  agente?: string | null;
  modelo?: { modelo?: string; esfuerzo?: string } | null;
}
export interface PoliticaObjetivo {
  destrabador?: ConfigDestrabador;
  permisos?: ModoPermisos;
  modo: ModoObjetivo;
  intentos_por_agente: number;
  intentos_totales: number;
  sustituciones: number;
  estancamiento: number;
  ventanas_utc?: VentanaUtc[];
  vence_en?: string;
  max_invocaciones?: number;
  max_fases_por_corrida?: number;
  concurrencia_maxima_fases?: number;
  repartir_cuentas?: boolean;
}

export interface VarianteAgente {
  agente: string;
  manifiesto: Record<string, unknown>;
}

export interface TareaInput {
  id: string;
  criterio: string;
  depende_de: string[];
  variantes: VarianteAgente[];
  revision_manual?: boolean;
  archivos_aceptacion?: string[];
  prueba_aceptacion?: string;
  cuenta?: string;
}

export interface NuevoObjetivoInput {
  permisos_confirmados?: boolean;
  cuenta_codex?: string;
  cuenta_claude?: string;
  cuenta_agy?: string;
  solicitud_id: string;
  titulo: string;
  politica: PoliticaObjetivo;
  tareas: TareaInput[];
}

export interface UsoObservado {
  invocaciones_por_proveedor: Record<string, number>;
  duracion_ms?: number | null;
  rtk_tokens_ahorrados?: number | null;
}

export interface UsoIntento {
  mision: string;
  agente: string;
  reservadas: number;
  reservadas_por_proveedor?: Record<string, number>;
  uso_observado?: UsoObservado | null;
}

export interface TareaObjetivo {
  objetivo_agente?: string | null;
  plan_fase?: import('$lib/servicios/vistaFases').FasePrevista | null;
  id: string;
  criterio: string;
  cuenta?: string | null;
  variantes?: VarianteAgente[];
  estado: EstadoTarea;
  intentos: number;
  intentos_agente: number;
  intento_concedido?: number | null;
  variante?: number;
  intentos_totales: number;
  depende_de: string[];
  revision_manual: boolean;
  archivos_aceptacion: string[];
  prueba_aceptacion?: string | null;
  agentes: string[];
  motivo: string;
  destrabador?: { diagnostico: string; aplicadas: boolean; aviso: string };
  firma_error?: string | null;
  mision?: string | null;
  base_integrada?: string | null;
  division_aplicada?: boolean;
  candidato_reversion?: { commit: string; referencia: string } | null;
  historial_misiones?: string[];
  uso_intentos?: UsoIntento[];
  diagnostico?: 'pruebas' | 'auditoria' | null;
  checkpoint?: { run_id: string; base_rama?: string | null; archivos_tocados?: string[]; base_commit?: string } | null;
  rama_fase?: string | null;
  commit_fase?: string | null;
  integrada_en?: string | null;
  rama_integracion?: string | null;
  espera_cuota?: { agente: string; hasta_unix: number; hora_conocida?: boolean } | null;
}

export interface ObjetivoPersistente {
  cuenta_codex?: string | null;
  cuenta_claude?: string | null;
  cuenta_agy?: string | null;
  mensajes?: MensajeCola[];
  id: string;
  titulo: string;
  estado: EstadoObjetivo;
  politica: PoliticaObjetivo;
  tareas: TareaObjetivo[];
  avisos: string[];
  creado_en: string;
  pausado: boolean;
  cancelado: boolean;
  vencido: boolean;
  invocaciones_reservadas: number;
  revision_plan: number;
  observaciones_host?: Array<Record<string, unknown>>;
}

export interface MensajeCola {
  id: string;
  texto: string;
  tarea: string | null;
  estado: 'pendiente' | 'entregado' | 'cancelado';
  creado: string;
  editado: string | null;
  entregado_en: { mision: string; tarea: string; hora: string } | null;
}

export interface EventoObjetivo {
  tipo: string;
  at?: string;
  fecha?: string;
  detalle?: string;
  mision?: string;
  payload?: unknown;
  [key: string]: unknown;
}

export interface SubtareaDivision {
  id: string;
  archivos: string[];
}

export interface PropuestaDivision {
  subtareas: SubtareaDivision[];
  huella: string;
  mensaje?: string;
  revision?: number;
  archivos_para_el_cierre?: string[];
  invocaciones_minimas_adicionales?: number;
}

export interface DiagnosticoProveedores {
  codex: boolean;
  antigravity: boolean;
  claude: boolean;
  motivo_aislamiento?: string;
  motivo_git?: string;
  [key: string]: unknown;
}

export interface DiagnosticoPlanHost {
  host_ok: boolean;
  aislamiento_compatible: boolean;
  proveedores?: Array<{ proveedor: string; estado: string }>;
  espera_turno?: boolean;
  [key: string]: unknown;
}

export interface CasoMemoria {
  objetivo: string;
  criterio: string;
  mision: string;
  [key: string]: unknown;
}

export interface ContratoVariantePrevia {
  agente: string;
  proyecto: string;
  base: string;
  comando_pruebas?: string | null;
  alcance: string[];
}

export interface TareaPrevia {
  id: string;
  criterio: string;
  depende_de: string[];
  agentes: string[];
  revision_manual: boolean;
  archivos_aceptacion: string[];
  contratos: ContratoVariantePrevia[];
  invocaciones_por_intento: number;
}

export interface VistaPreviaObjetivo {
  politica: PoliticaObjetivo;
  tareas: TareaPrevia[];
}

export interface DiffArchivoFase { path: string; added_lines: number; removed_lines: number; patch: string; truncated: boolean }
export interface EvidenciaFase {
  run_id: string;
  status: string;
  error?: string | null;
  receipts: Array<{ agent: string; role: string; exit_code: number; start_ms?: number; end_ms?: number }>;
  audit_verdict?: string | null;
  changed_files: string[];
  file_diffs?: DiffArchivoFase[];
  before_capture_id?: string | null;
  after_capture_id?: string | null;
  extra?: {
    audit_session_isolated?: boolean;
    arranque_fase?: string;
    comparacion_fase?: string;
    test_output?: string | null;
    failed_test_output?: string | null;
    evidencia_fase?: Partial<Record<'antes' | 'despues', EvidenciaMomento>>;
  };
}
export interface EvidenciaMomento {
  aviso?: string;
  endpoints?: { metodo: string; ruta: string; estado?: number; respuesta?: string; aviso?: string }[];
}
export interface VistaEvidenciaFase { evidence: EvidenciaFase; captures: Capture[]; before: Capture | null; after: Capture | null }

