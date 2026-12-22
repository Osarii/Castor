import type {
  ModoObjetivo,
  EstadoObjetivo,
  EstadoTarea,
  VentanaUtc,
  PoliticaObjetivo,
  VarianteAgente,
  TareaInput,
  NuevoObjetivoInput,
  UsoObservado,
  UsoIntento,
  TareaObjetivo,
  ObjetivoPersistente,
  MensajeCola,
  EventoObjetivo,
  SubtareaDivision,
  PropuestaDivision,
  DiagnosticoProveedores,
  DiagnosticoPlanHost,
  CasoMemoria,
  ContratoVariantePrevia,
  TareaPrevia,
  VistaPreviaObjetivo,
  DiffArchivoFase,
  EvidenciaFase,
  VistaEvidenciaFase,
} from '$lib/modulos/persistente/contrato';
export type {
  ModoObjetivo,
  EstadoObjetivo,
  EstadoTarea,
  VentanaUtc,
  PoliticaObjetivo,
  VarianteAgente,
  TareaInput,
  NuevoObjetivoInput,
  UsoObservado,
  UsoIntento,
  TareaObjetivo,
  ObjetivoPersistente,
  MensajeCola,
  EventoObjetivo,
  SubtareaDivision,
  PropuestaDivision,
  DiagnosticoProveedores,
  DiagnosticoPlanHost,
  CasoMemoria,
  ContratoVariantePrevia,
  TareaPrevia,
  VistaPreviaObjetivo,
  DiffArchivoFase,
  EvidenciaFase,
  VistaEvidenciaFase,
} from '$lib/modulos/persistente/contrato';
import { validarNuevoObjetivo, validarShaGit } from '$lib/modulos/persistente/modelo';
export {
  validarShaGit,
  detectarCicloDependencias,
  validarManifiestoMision,
  validarNuevoObjetivo,
  ETIQUETAS_ESTADO_OBJETIVO,
  ETIQUETAS_ESTADO_TAREA,
  ETIQUETAS_MODO_OBJETIVO,
  etiquetaEstadoObjetivo,
  etiquetaEstadoTarea,
  etiquetaModo,
  requiereAtencionOperador,
  siguientePasoTarea,
} from '$lib/modulos/persistente/modelo';

// Servicio para el trabajo persistente en Quimera (contrato docs/objetivos-contrato.md)
// Conexión exclusiva con el comando Tauri invoke('objetivos', { accion, datos })

import { invoke } from '@tauri-apps/api/core';
import { prepararPermisos } from '$lib/modulos/permisos/servicio';
import type { LecturaFaseTablero } from './planVivo';

export async function leerFase(runId: string, projectId: string, incluirCapturas?: boolean): Promise<VistaEvidenciaFase> {
  return invoke('fase_evidencia', incluirCapturas === undefined ? { runId, projectId } : { runId, projectId, incluirCapturas });
}
export async function adjuntarCapturaFase(runId: string, projectId: string, captureId: string, momento: 'antes' | 'despues'): Promise<VistaEvidenciaFase> {
  return invoke('fase_evidencia', { runId, projectId, captureId, momento });
}

// -------------------------------------------------------------
// Invocación a Tauri
// -------------------------------------------------------------

async function invocarComando<T>(accion: string, datos: Record<string, unknown> = {}): Promise<T> {
  return await invoke<T>('objetivos', { accion, datos });
}

export const servicioObjetivos = {
  configurarDestrabador(id: string, config: import('$lib/modulos/persistente/contrato').ConfigDestrabador) {
    return invocarComando('configurar_destrabador', { id, config });
  },
  async encolarMensaje(id: string, texto: string, tarea?: string): Promise<ObjetivoPersistente> {
    return await invocarComando<ObjetivoPersistente>('encolar_mensaje', { id, texto, ...(tarea ? { tarea } : {}) });
  },
  async editarMensaje(id: string, mensaje: string, texto: string): Promise<ObjetivoPersistente> {
    return await invocarComando<ObjetivoPersistente>('editar_mensaje', { id, mensaje, texto });
  },
  async cancelarMensaje(id: string, mensaje: string): Promise<ObjetivoPersistente> {
    return await invocarComando<ObjetivoPersistente>('cancelar_mensaje', { id, mensaje });
  },
  /** Indica si el motor tiene un trabajador vivo para el objetivo. */
  async trabajando(id: string): Promise<boolean> {
    return (await invocarComando<{ trabajando: boolean }>('trabajando', { id })).trabajando;
  },
  /** Devuelve a espera de decisión las fases en curso que se quedaron sin trabajador. */
  async recuperarInterrumpida(id: string): Promise<void> {
    await invocarComando('recuperar_interrumpida', { id, confirmado: true });
  },
  async listar(): Promise<ObjetivoPersistente[]> {
    return await invocarComando<ObjetivoPersistente[]>('listar', {});
  },
  listarSiCambio(version: string | null, tablero?: string[]) {
    return invocarComando<{ version: string; objetivos: ObjetivoPersistente[] | null; tablero?: LecturaFaseTablero[] }>(
      'listar_si_cambio', tablero ? { version, tablero } : { version },
    );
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

  async continuar(id: string, confirmado: true, planAprobado = false): Promise<ObjetivoPersistente> {
    return await invocarComando<ObjetivoPersistente>('continuar', { id, confirmado, ...(planAprobado ? { plan_aprobado: true } : {}) });
  },

  guardarAjusteYContinuar(id: string, tarea: string, ajuste: { texto: string; alcance?: string[] }, reintento: boolean) {
    return invocarComando<ObjetivoPersistente>(reintento ? 'reintentar_fase' : 'continuar', {
      id, tarea, confirmado: true, ajuste_proximo_intento: ajuste,
    });
  },

  reanudarFase(id: string, tarea: string): Promise<ObjetivoPersistente> {
    return invocarComando('reanudar_fase', { id, tarea, confirmado: true });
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

  volverAAuditar(id: string, tarea: string): Promise<ObjetivoPersistente> {
    return invocarComando('volver_a_auditar', { id, tarea, confirmado: true });
  },

  async cancelarFase(id: string, tarea: string): Promise<ObjetivoPersistente> {
    return await invocarComando<ObjetivoPersistente>('cancelar_fase', { id, tarea });
  },

  async prepararReanudacion(id: string, tarea: string): Promise<unknown> {
    return invocarComando('cancelar_fase', { id, tarea, reanudar: true, confirmado: true });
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
  reintentarFase(id: string, tarea: string, conservarCandidato = true) {
    return invocarComando<ObjetivoPersistente>('reintentar_fase', { id, tarea, confirmado: true,
      ...(conservarCandidato ? {} : { empezar_de_cero: true }) });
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

  /** Los mismos eventos con solo el estado de cada fase, para no traer todo el historial. */
  async historial(id: string): Promise<EventoObjetivo[]> {
    return await invocarComando<EventoObjetivo[]>('historial', { id });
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
