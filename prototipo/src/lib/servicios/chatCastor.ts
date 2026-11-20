// Servicio del chat de orquestación de Castor.
// Conecta con el comando Tauri `chat_castor` (implementado en Rust).

import { invoke } from '@tauri-apps/api/core';
import type { NuevoObjetivoInput } from './objetivos';

export type IntencionChatCastor =
  | 'construir'
  | 'estado'
  | 'informe'
  | 'pausar'
  | 'continuar'
  | 'cancelar'
  | 'ayuda';

export interface ContextoChatCastor {
  proyecto_id: string;
  repo: string;
  base_commit: string;
  test_command?: string;
  objetivo_id?: string;
}

export interface RespuestaChatCastor {
  intencion: IntencionChatCastor;
  respuesta: string;
  plan: NuevoObjetivoInput | null;
  objetivo_id: string | null;
}

export type InvocadorTauri = <T>(comando: string, args?: Record<string, unknown>) => Promise<T>;

export type ValidacionContexto =
  | { ok: true; contexto: ContextoChatCastor }
  | { ok: false; faltantes: string[]; mensaje: string };

const INTENCIONES_VALIDAS: ReadonlySet<string> = new Set<IntencionChatCastor>([
  'construir',
  'estado',
  'informe',
  'pausar',
  'continuar',
  'cancelar',
  'ayuda',
]);

/**
 * Verifica que el contexto mínimo del proyecto/trabajo esté completo antes de invocar `chat_castor`.
 * No duplica la validación del plan (eso corresponde a Rust).
 */
export function validarContextoChat(
  contexto: Partial<ContextoChatCastor> | null | undefined,
): ValidacionContexto {
  const faltantes: string[] = [];
  const proyectoId = contexto?.proyecto_id?.trim() ?? '';
  const repo = contexto?.repo?.trim() ?? '';
  const baseCommit = contexto?.base_commit?.trim() ?? '';

  if (!proyectoId) faltantes.push('trabajo vinculado (proyecto_id)');
  if (!repo) faltantes.push('repositorio (repo)');
  if (!baseCommit) faltantes.push('commit base (base_commit)');

  if (faltantes.length > 0) {
    return {
      ok: false,
      faltantes,
      mensaje: `Falta configurar: ${faltantes.join(', ')}.`,
    };
  }

  const limpio: ContextoChatCastor = {
    proyecto_id: proyectoId,
    repo,
    base_commit: baseCommit,
  };
  const testCommand = contexto?.test_command?.trim();
  if (testCommand) limpio.test_command = testCommand;
  const objetivoId = contexto?.objetivo_id?.trim();
  if (objetivoId) limpio.objetivo_id = objetivoId;

  return { ok: true, contexto: limpio };
}

/**
 * Indica si una intención modifica o detiene trabajo en curso y requiere confirmación explícita.
 */
export function requiereConfirmacionAccion(intencion: IntencionChatCastor): boolean {
  return intencion === 'cancelar';
}

/**
 * Indica si la respuesta trae un plan de construcción editable listo para revisión.
 */
export function esRespuestaConPlan(res: RespuestaChatCastor): res is RespuestaChatCastor & { plan: NuevoObjetivoInput } {
  return res.intencion === 'construir' && res.plan !== null;
}

/**
 * Crea una instancia del servicio de chat con un invocador inyectable (útil para pruebas con doble).
 */
export function crearServicioChatCastor(invocar: InvocadorTauri = invoke) {
  return {
    async enviar(
      mensaje: string,
      contexto: Partial<ContextoChatCastor>,
    ): Promise<RespuestaChatCastor> {
      const texto = mensaje.trim();
      if (!texto) {
        throw new Error('Escribe un mensaje antes de enviar.');
      }

      const validacion = validarContextoChat(contexto);
      if (!validacion.ok) {
        throw new Error(validacion.mensaje);
      }

      const respuesta = await invocar<RespuestaChatCastor>('chat_castor', {
        mensaje: texto,
        contexto: validacion.contexto,
      });

      if (!respuesta || typeof respuesta !== 'object' || !INTENCIONES_VALIDAS.has(respuesta.intencion)) {
        throw new Error('Respuesta inválida del comando chat_castor.');
      }

      return {
        intencion: respuesta.intencion,
        respuesta: typeof respuesta.respuesta === 'string' ? respuesta.respuesta : '',
        plan: respuesta.plan ?? null,
        objetivo_id: respuesta.objetivo_id ?? null,
      };
    },
  };
}

export const servicioChatCastor = crearServicioChatCastor();
