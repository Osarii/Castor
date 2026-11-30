// Servicio para el trabajo persistente en Quimera (contrato docs/objetivos-contrato.md)
// Conexión exclusiva con el comando Tauri invoke('objetivos', { accion, datos })

import { invoke } from '@tauri-apps/api/core';
import { prepararPermisos } from '$lib/modulos/permisos/servicio';
import type { ModoPermisos } from '$lib/modulos/permisos/modelo';
import { idCuentaCodexValido } from './cuentasCodex';
import type { Capture } from '$lib/modulos/design/service';
import { AGENTES, esAgenteValido, validarConfigModelo } from '$lib/util/rolesAgentes';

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
  | 'descartada'
  | 'bloqueada'
  | 'parcial';

export interface VentanaUtc {
  dias: number[];
  inicio: number; // minutos desde 00:00 (0..1439)
  fin: number; // minutos desde 00:00 (0..1439)
}

export interface PoliticaObjetivo {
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
}

export interface UsoIntento {
  mision: string;
  agente: string;
  reservadas: number;
  reservadas_por_proveedor?: Record<string, number>;
  uso_observado?: UsoObservado | null;
}

export interface TareaObjetivo {
  id: string;
  criterio: string;
  cuenta?: string | null;
  variantes?: VarianteAgente[];
  estado: EstadoTarea;
  intentos: number;
  intentos_agente: number;
  intentos_totales: number;
  depende_de: string[];
  revision_manual: boolean;
  archivos_aceptacion: string[];
  prueba_aceptacion?: string | null;
  agentes: string[];
  motivo: string;
  firma_error?: string | null;
  mision?: string | null;
  base_integrada?: string | null;
  division_aplicada?: boolean;
  candidato_reversion?: { commit: string; referencia: string } | null;
  historial_misiones?: string[];
  uso_intentos?: UsoIntento[];
  diagnostico?: 'pruebas' | 'auditoria' | null;
  checkpoint?: { run_id: string } | null;
  rama_fase?: string | null;
  commit_fase?: string | null;
  integrada_en?: string | null;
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
  receipts: Array<{ agent: string; role: string; exit_code: number; start_ms?: number; end_ms?: number }>;
  audit_verdict?: string | null;
  changed_files: string[];
  file_diffs?: DiffArchivoFase[];
  before_capture_id?: string | null;
  after_capture_id?: string | null;
}
export interface VistaEvidenciaFase { evidence: EvidenciaFase; captures: Capture[]; before: Capture | null; after: Capture | null }

export async function leerFase(runId: string, projectId: string): Promise<VistaEvidenciaFase> {
  return invoke('fase_evidencia', { runId, projectId });
}
export async function adjuntarCapturaFase(runId: string, projectId: string, captureId: string, momento: 'antes' | 'despues'): Promise<VistaEvidenciaFase> {
  return invoke('fase_evidencia', { runId, projectId, captureId, momento });
}

// -------------------------------------------------------------
// Validaciones puras en cliente (probadas con bun test)
// -------------------------------------------------------------

const REGEX_UUID = /^[0-9a-f]{8}-[0-9a-f]{4}-[1-5][0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$/i;
const REGEX_ID_TAREA = /^[a-zA-Z0-9_-]{1,64}$/;
const REGEX_SHA1 = /^[0-9a-fA-F]{40}$/;
const AGENTES_IMPLEMENTADORES_VALIDOS: readonly string[] = AGENTES;

/**
 * Valida un SHA-1 de Git (40 caracteres hexadecimales).
 */
export function validarShaGit(sha: string): boolean {
  return REGEX_SHA1.test(sha.trim());
}

/**
 * Detecta si existe algún ciclo de dependencias en una lista de tareas usando el algoritmo de Kahn.
 */
export function detectarCicloDependencias(
  tareas: Array<{ id: string; depende_de?: string[] }>,
): { hayCiclo: boolean; error?: string } {
  const inDegree = new Map<string, number>();
  const adj = new Map<string, string[]>();

  for (const t of tareas) {
    inDegree.set(t.id, 0);
    adj.set(t.id, []);
  }

  for (const t of tareas) {
    const deps = t.depende_de || [];
    for (const dep of deps) {
      if (!inDegree.has(dep)) {
        return { hayCiclo: true, error: `La tarea '${t.id}' depende de '${dep}' que no existe en el objetivo` };
      }
      if (dep === t.id) {
        return { hayCiclo: true, error: `La tarea '${t.id}' no puede depender de sí misma` };
      }
      adj.get(dep)?.push(t.id);
      inDegree.set(t.id, (inDegree.get(t.id) ?? 0) + 1);
    }
  }

  const cola: string[] = [];
  for (const [id, grado] of inDegree.entries()) {
    if (grado === 0) {
      cola.push(id);
    }
  }

  let visitados = 0;
  while (cola.length > 0) {
    const actual = cola.shift()!;
    visitados += 1;
    const vecinos = adj.get(actual) || [];
    for (const v of vecinos) {
      const nuevoGrado = (inDegree.get(v) ?? 1) - 1;
      inDegree.set(v, nuevoGrado);
      if (nuevoGrado === 0) {
        cola.push(v);
      }
    }
  }

  if (visitados < tareas.length) {
    return { hayCiclo: true, error: 'Se detectó una dependencia circular entre las tareas del objetivo' };
  }

  return { hayCiclo: false };
}

/**
 * Valida un manifiesto de misión conforme al schema S0 (orchestor.mission/v1).
 */
export function validarManifiestoMision(manifiesto: unknown): { ok: boolean; error?: string } {
  if (!manifiesto || typeof manifiesto !== 'object') {
    return { ok: false, error: 'El manifiesto debe ser un objeto JSON válido' };
  }
  const m = manifiesto as Record<string, unknown>;

  if (m.schema !== 'orchestor.mission/v1') {
    return { ok: false, error: "El esquema del manifiesto debe ser 'orchestor.mission/v1'" };
  }

  if (!m.project || typeof m.project !== 'object') {
    return { ok: false, error: 'Falta la sección project en el manifiesto' };
  }
  const p = m.project as Record<string, unknown>;
  if (!p.id || typeof p.id !== 'string') {
    return { ok: false, error: 'Falta project.id en el manifiesto' };
  }
  if (!p.repo || typeof p.repo !== 'string') {
    return { ok: false, error: 'Falta project.repo en el manifiesto' };
  }
  if (!p.base_commit || typeof p.base_commit !== 'string') {
    return { ok: false, error: 'Falta project.base_commit en el manifiesto' };
  }

  if (!m.objective || typeof m.objective !== 'string') {
    return { ok: false, error: 'Falta el campo objective en el manifiesto' };
  }
  if (m.objective.length > 1200) {
    return { ok: false, error: 'El objective del manifiesto excede 1200 caracteres' };
  }

  if (!Array.isArray(m.authorized_files)) {
    return { ok: false, error: 'authorized_files debe ser un arreglo' };
  }

  if (!Array.isArray(m.assignments) || m.assignments.length === 0) {
    return { ok: false, error: 'assignments debe ser un arreglo con al menos una asignación' };
  }

  const agentesImplementadores = new Set<string>();
  for (const a of m.assignments) {
    if (!a || typeof a !== 'object') {
      return { ok: false, error: 'Asignación inválida en manifiesto' };
    }
    const asign = a as Record<string, unknown>;
    if (!asign.agent || typeof asign.agent !== 'string' || !esAgenteValido(asign.agent)) {
      return { ok: false, error: 'Agente inválido en asignación del manifiesto (usa claude, codex o antigravity)' };
    }
    agentesImplementadores.add(asign.agent);
    if (!Array.isArray(asign.write_scope)) {
      return { ok: false, error: 'write_scope en asignación debe ser un arreglo' };
    }
    const valCfg = validarConfigModelo(asign.config);
    if (!valCfg.ok) {
      return { ok: false, error: `Configuración inválida en asignación: ${valCfg.error}` };
    }
  }

  if (m.supervisor !== undefined && m.supervisor !== null && !esAgenteValido(m.supervisor)) {
    return { ok: false, error: `Supervisor no soportado '${String(m.supervisor)}' (usa claude, codex o antigravity)` };
  }
  if (m.auditor !== undefined && m.auditor !== null && !esAgenteValido(m.auditor)) {
    return { ok: false, error: `Auditor no soportado '${String(m.auditor)}' (usa claude, codex o antigravity)` };
  }
  const auditorEfectivo = typeof m.auditor === 'string' ? m.auditor : 'claude';
  if (agentesImplementadores.has(auditorEfectivo)) {
    return { ok: false, error: `El auditor '${auditorEfectivo}' también implementa; elige otro agente para auditar` };
  }

  for (const [nombre, cfg] of [
    ['supervisor', m.supervisor_config],
    ['auditor', m.auditor_config],
  ] as const) {
    const valCfg = validarConfigModelo(cfg);
    if (!valCfg.ok) {
      return { ok: false, error: `Configuración inválida en ${nombre}: ${valCfg.error}` };
    }
  }

  return { ok: true };
}

/**
 * Valida rigurosamente la solicitud de creación o previsualización de un objetivo persistente.
 */
export function validarNuevoObjetivo(nuevo: NuevoObjetivoInput): { ok: boolean; error?: string } {
  if (nuevo.cuenta_codex !== undefined && !idCuentaCodexValido(nuevo.cuenta_codex)) {
    return { ok: false, error: 'La cuenta de Codex no es válida. Elige una cuenta en el selector o usa la cuenta por defecto.' };
  }
  if (nuevo.cuenta_claude !== undefined && !idCuentaCodexValido(nuevo.cuenta_claude)) return { ok: false, error: 'El ID de cuenta Claude no es válido.' };
  if (nuevo.cuenta_agy !== undefined && !idCuentaCodexValido(nuevo.cuenta_agy)) return { ok: false, error: 'El ID de cuenta Gravity no es válido.' };
  if (!nuevo.solicitud_id || !REGEX_UUID.test(nuevo.solicitud_id.trim())) {
    return { ok: false, error: "El parámetro 'solicitud_id' debe ser un UUID válido" };
  }

  const titulo = (nuevo.titulo || '').trim();
  if (titulo.length < 1 || titulo.length > 200) {
    return { ok: false, error: 'El título del objetivo debe tener entre 1 y 200 caracteres' };
  }

  const pol = nuevo.politica;
  if (!pol) {
    return { ok: false, error: 'Falta la política del objetivo' };
  }
  if (pol.max_fases_por_corrida !== undefined && (!Number.isInteger(pol.max_fases_por_corrida) || pol.max_fases_por_corrida < 1)) {
    return { ok: false, error: 'El máximo de fases por corrida debe ser un entero mayor que cero' };
  }
  if (pol.concurrencia_maxima_fases !== undefined && (!Number.isInteger(pol.concurrencia_maxima_fases) || pol.concurrencia_maxima_fases < 1 || pol.concurrencia_maxima_fases > 4)) return { ok: false, error: 'La concurrencia máxima de fases debe ser un entero entre 1 y 4' };

  if (!['supervisado', 'semiautonomo', 'autonomo_controlado'].includes(pol.modo)) {
    return { ok: false, error: `Modo de política desconocido: '${pol.modo}'` };
  }

  if (pol.intentos_totales < 1) {
    return { ok: false, error: 'La política debe permitir al menos 1 intento total' };
  }
  if (pol.intentos_por_agente < 1 || pol.intentos_por_agente > pol.intentos_totales) {
    return {
      ok: false,
      error: 'Los intentos por agente deben ser mayores a 0 y no exceder los intentos totales',
    };
  }
  if (pol.estancamiento < 1) {
    return { ok: false, error: 'El umbral de estancamiento debe ser al menos 1' };
  }

  if (!Array.isArray(nuevo.tareas) || nuevo.tareas.length === 0 || nuevo.tareas.length > 50) {
    return { ok: false, error: 'El objetivo debe tener entre 1 y 50 tareas' };
  }

  const idsVistos = new Set<string>();

  for (const t of nuevo.tareas) {
    const tid = (t.id || '').trim();
    if (!REGEX_ID_TAREA.test(tid)) {
      return {
        ok: false,
        error: `El id de tarea '${tid}' es inválido (debe tener entre 1 y 64 caracteres alfanuméricos, guion o guion bajo)`,
      };
    }
    if (idsVistos.has(tid)) {
      return { ok: false, error: `Id de tarea duplicado: '${tid}'` };
    }
    idsVistos.add(tid);

    const criterio = (t.criterio || '').trim();
    if (criterio.length < 1 || criterio.length > 2000) {
      return {
        ok: false,
        error: `El criterio de la tarea '${tid}' debe tener entre 1 y 2000 caracteres`,
      };
    }

    if (!Array.isArray(t.variantes) || t.variantes.length === 0) {
      return { ok: false, error: `La tarea '${tid}' debe tener al menos una variante de agente` };
    }

    const archivosAceptacion = t.archivos_aceptacion || [];

    for (const v of t.variantes) {
      if (!AGENTES_IMPLEMENTADORES_VALIDOS.includes(v.agente)) {
        return {
          ok: false,
          error: `La tarea '${tid}' especifica un agente no soportado '${v.agente}' (solo 'claude', 'codex' y 'antigravity')`,
        };
      }
      const valMan = validarManifiestoMision(v.manifiesto);
      if (!valMan.ok) {
        return { ok: false, error: `Error en manifiesto de tarea '${tid}': ${valMan.error}` };
      }

      const man = v.manifiesto as {
        authorized_files: string[];
        assignments: Array<{ write_scope: string[] }>;
      };

      for (const arch of archivosAceptacion) {
        if (man.authorized_files.includes(arch)) {
          return {
            ok: false,
            error: `El archivo de aceptación '${arch}' no puede estar en el alcance de escritura (authorized_files) de la tarea '${tid}'`,
          };
        }
        for (const asign of man.assignments) {
          if (asign.write_scope?.includes(arch)) {
            return {
              ok: false,
              error: `El archivo de aceptación '${arch}' no puede estar en el write_scope de la tarea '${tid}'`,
            };
          }
        }
      }
    }
  }

  // Detección de ciclos
  const resCiclos = detectarCicloDependencias(nuevo.tareas);
  if (resCiclos.hayCiclo) {
    return { ok: false, error: resCiclos.error };
  }

  return { ok: true };
}

// -------------------------------------------------------------
// Etiquetas legibles y mapeos en español neutro
// -------------------------------------------------------------

export const ETIQUETAS_ESTADO_OBJETIVO: Record<EstadoObjetivo, string> = {
  pausado: 'En pausa',
  en_curso: 'En ejecución',
  esperando_operador: 'Requiere operador',
  verificado: 'Verificado',
  cancelado: 'Cancelado',
  bloqueado: 'Bloqueado',
};

export const ETIQUETAS_ESTADO_TAREA: Record<EstadoTarea, string> = {
  pendiente: 'Pendiente',
  esperando_aprobacion: 'Esperando aprobación',
  en_curso: 'En ejecución',
  verificada: 'Verificada (PASS)',
  fallida: 'Fallida',
  descartada: 'Descartada',
  bloqueada: 'Bloqueada (Recuperación)',
  parcial: 'Parcial (cambios sin verificar)',
};

export const ETIQUETAS_MODO_OBJETIVO: Record<ModoObjetivo, string> = {
  supervisado: 'Supervisado (autorizar cada avance)',
  semiautonomo: 'Semiautónomo (pausa ante fallos)',
  autonomo_controlado: 'Autónomo controlado (reintentos automáticos)',
};

export function etiquetaEstadoObjetivo(estado: EstadoObjetivo | string): string {
  return ETIQUETAS_ESTADO_OBJETIVO[estado as EstadoObjetivo] || estado;
}

export function etiquetaEstadoTarea(estado: EstadoTarea | string): string {
  return ETIQUETAS_ESTADO_TAREA[estado as EstadoTarea] || estado;
}

export function etiquetaModo(modo: ModoObjetivo | string): string {
  return ETIQUETAS_MODO_OBJETIVO[modo as ModoObjetivo] || modo;
}

/**
 * Indica si el objetivo requiere atención directa y urgente del operador humano.
 */
export function requiereAtencionOperador(obj: ObjetivoPersistente): boolean {
  if (obj.estado === 'esperando_operador' || obj.estado === 'bloqueado') {
    return true;
  }
  return obj.tareas.some(
    (t) =>
      t.estado === 'esperando_aprobacion' ||
      t.estado === 'bloqueada' ||
      (t.estado === 'pendiente' && t.revision_manual && t.intentos === 0),
  );
}

/**
 * Describe la siguiente acción recomendada o necesaria para una tarea.
 */
export function siguientePasoTarea(t: TareaObjetivo, limiteTotales: number): string {
  if (t.estado === 'bloqueada') {
    return 'Tarea bloqueada tras reinicio. Pause el objetivo y use la revisión de recuperación.';
  }
  if (t.estado === 'esperando_aprobacion') {
    if (t.intentos >= limiteTotales) {
      return 'Límite total de intentos alcanzado. Se requiere ajustar política o descartar tarea.';
    }
    if (t.motivo?.startsWith('BLOQUEO:')) {
      return 'Bloqueo crítico reportado. Requiere diagnóstico previo del operador.';
    }
    if (t.diagnostico === 'pruebas') {
      return 'Revise las pruebas fallidas antes de autorizar el siguiente intento.';
    }
    if (t.diagnostico === 'auditoria') {
      return 'Revise los hallazgos de auditoría antes de autorizar el siguiente intento.';
    }
    return 'Esperando autorización explícita del operador para continuar.';
  }
  if (t.estado === 'pendiente') {
    if (t.depende_de?.length > 0 && t.intentos === 0 && !t.base_integrada) {
      return 'Requiere confirmar la base Git integrada que incluye las dependencias.';
    }
    if (t.revision_manual && t.intentos === 0) {
      return 'Revisión manual activa: autorice el primer intento cuando esté listo.';
    }
    return 'Lista para despacho automático en cuanto haya un agente disponible.';
  }
  if (t.estado === 'verificada') {
    return 'Completada y verificada con pruebas y auditoría PASS.';
  }
  if (t.estado === 'descartada') {
    return 'Descartada por el operador. Su historial se conserva.';
  }
  if (t.estado === 'fallida') {
    return 'Intentos agotados sin éxito.';
  }
  return '';
}

// -------------------------------------------------------------
// Invocación a Tauri
// -------------------------------------------------------------

async function invocarComando<T>(accion: string, datos: Record<string, unknown> = {}): Promise<T> {
  return await invoke<T>('objetivos', { accion, datos });
}

export const servicioObjetivos = {
  async encolarMensaje(id: string, texto: string, tarea?: string): Promise<ObjetivoPersistente> {
    return await invocarComando<ObjetivoPersistente>('encolar_mensaje', { id, texto, ...(tarea ? { tarea } : {}) });
  },
  async editarMensaje(id: string, mensaje: string, texto: string): Promise<ObjetivoPersistente> {
    return await invocarComando<ObjetivoPersistente>('editar_mensaje', { id, mensaje, texto });
  },
  async cancelarMensaje(id: string, mensaje: string): Promise<ObjetivoPersistente> {
    return await invocarComando<ObjetivoPersistente>('cancelar_mensaje', { id, mensaje });
  },
  async listar(): Promise<ObjetivoPersistente[]> {
    return await invocarComando<ObjetivoPersistente[]>('listar', {});
  },

  async previsualizar(datos: NuevoObjetivoInput): Promise<VistaPreviaObjetivo> {
    datos = prepararPermisos(datos);
    const val = validarNuevoObjetivo(datos);
    if (!val.ok) {
      throw new Error(val.error);
    }
    return await invocarComando<VistaPreviaObjetivo>('previsualizar', datos as unknown as Record<string, unknown>);
  },

  async crear(datos: NuevoObjetivoInput): Promise<ObjetivoPersistente> {
    datos = prepararPermisos(datos);
    const val = validarNuevoObjetivo(datos);
    if (!val.ok) {
      throw new Error(val.error);
    }
    return await invocarComando<ObjetivoPersistente>('crear', datos as unknown as Record<string, unknown>);
  },

  async continuar(id: string, confirmado: true): Promise<ObjetivoPersistente> {
    return await invocarComando<ObjetivoPersistente>('continuar', { id, confirmado });
  },

  async recuperarUltima(id: string, tarea: string): Promise<ObjetivoPersistente> {
    return await invocarComando<ObjetivoPersistente>('recuperar_ultima', { id, tarea, confirmado: true });
  },

  async ampliarAlcance(id: string, tarea: string): Promise<ObjetivoPersistente> {
    return await invocarComando<ObjetivoPersistente>('ampliar_alcance', { id, tarea, confirmado: true });
  },
  async pausar(id: string): Promise<ObjetivoPersistente> {
    return await invocarComando<ObjetivoPersistente>('pausar', { id });
  },

  async cancelar(id: string): Promise<ObjetivoPersistente> {
    return await invocarComando<ObjetivoPersistente>('cancelar', { id });
  },

  async cancelarFase(id: string, tarea: string): Promise<ObjetivoPersistente> {
    return await invocarComando<ObjetivoPersistente>('cancelar_fase', { id, tarea });
  },

  async aprobarTarea(id: string, tarea: string, origen: string): Promise<ObjetivoPersistente> {
    return await invocarComando<ObjetivoPersistente>('aprobar_tarea', {
      id,
      tarea,
      confirmado: true,
      origen,
    });
  },

  async descartarTarea(id: string, tarea: string): Promise<ObjetivoPersistente> {
    return await invocarComando<ObjetivoPersistente>('descartar_tarea', { id, tarea });
  },

  async revisarRecuperacion(id: string, tarea: string): Promise<ObjetivoPersistente> {
    return await invocarComando<ObjetivoPersistente>('revisar_recuperacion', { id, tarea });
  },

  async confirmarIntegracion(id: string, tarea: string, base_commit: string): Promise<ObjetivoPersistente> {
    if (!validarShaGit(base_commit)) {
      throw new Error('El base commit Git debe ser un SHA-1 válido de 40 caracteres hexadecimales');
    }
    return await invocarComando<ObjetivoPersistente>('confirmar_integracion', { id, tarea, base_commit });
  },

  async integrarFase(id: string, tarea: string): Promise<ObjetivoPersistente> {
    return await invocarComando<ObjetivoPersistente>('confirmar_integracion', { id, tarea });
  },

  async reejecutarFase(id: string, tarea: string): Promise<ObjetivoPersistente> {
    return await invocarComando<ObjetivoPersistente>('reejecutar_fase', { id, tarea, confirmado: true });
  },

  async prepararReversion(id: string, tarea: string, candidato: string): Promise<ObjetivoPersistente> {
    if (!validarShaGit(candidato)) {
      throw new Error('El commit candidato de reversión debe ser un SHA-1 válido de 40 caracteres hexadecimales');
    }
    return await invocarComando<ObjetivoPersistente>('preparar_reversion', { id, tarea, candidato });
  },

  async reordenarPlan(id: string, revision: number, orden: string[]): Promise<ObjetivoPersistente> {
    return await invocarComando<ObjetivoPersistente>('reordenar_plan', { id, revision, orden });
  },

  async proponerDivision(
    id: string,
    tarea: string,
    revision: number,
    grupos: number,
  ): Promise<PropuestaDivision> {
    return await invocarComando<PropuestaDivision>('proponer_division', {
      id,
      tarea,
      revision,
      grupos,
    });
  },

  async aplicarDivision(
    id: string,
    tarea: string,
    revision: number,
    huella: string,
    subtareas?: unknown[],
  ): Promise<unknown> {
    return await invocarComando('aplicar_division', {
      id,
      tarea,
      revision,
      huella,
      subtareas,
    });
  },

  async eventos(id: string): Promise<EventoObjetivo[]> {
    return await invocarComando<EventoObjetivo[]>('eventos', { id });
  },

  async reporte(id: string): Promise<Record<string, unknown>> {
    return await invocarComando<Record<string, unknown>>('reporte', { id });
  },

  async memoria(proyecto: string, base_commit: string): Promise<CasoMemoria[]> {
    return await invocarComando<CasoMemoria[]>('memoria', { proyecto, base_commit });
  },

  async comprobarProveedores(): Promise<DiagnosticoProveedores> {
    return await invocarComando<DiagnosticoProveedores>('comprobar_proveedores', {});
  },

  async comprobarPlanHost(id?: string): Promise<DiagnosticoPlanHost> {
    return await invocarComando<DiagnosticoPlanHost>('comprobar_plan_host', id ? { id } : {});
  },

  async registrarValidacionHost(id: string, observacion: Record<string, unknown>): Promise<unknown> {
    return await invocarComando('registrar_validacion_host', { id, observacion });
  },

  /** Estado de la carpeta del repositorio: repositorio, sin_git, vacia o no_existe. */
  async estadoCarpeta(ruta: string): Promise<{ estado: 'repositorio' | 'sin_git' | 'vacia' | 'no_existe' }> {
    return await invocarComando('estado_carpeta', { ruta });
  },

  /** Crea el repositorio Git y un primer commit con lo que ya tiene la carpeta. */
  async prepararCarpeta(ruta: string): Promise<{ estado: string; creado: boolean }> {
    return await invocarComando('preparar_carpeta', { ruta });
  },

  /** Quita la tarea de Quimera; falla si un agente está trabajando en ella. */
  async eliminar(id: string): Promise<unknown> {
    return await invocarComando('eliminar', { id });
  },

  async listarPlantillas(): Promise<unknown> {
    return await invocarComando('listar_plantillas', {});
  },

  async guardarPlantilla(id: string, nombre: string): Promise<unknown> {
    return await invocarComando('guardar_plantilla', { id, nombre });
  },
};
