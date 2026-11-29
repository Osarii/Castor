// Estado e historial persistente de chats por proyecto.
// Guarda conversaciones y configuración local (repo, base_commit, test_command) en localStorage con try/catch.

import type { IntencionChatQuimera } from '$lib/servicios/chatQuimera';
import type { NuevoObjetivoInput } from '$lib/servicios/objetivos';

const CLAVE_CHATS = 'castor:chats:v1';
const CLAVE_CONTEXTOS = 'castor:chats-contexto:v1';

export interface AccionPendienteChat {
  intencion: 'cancelar' | 'continuar';
  objetivoId: string;
  estado: 'pendiente' | 'confirmada' | 'descartada';
}

export interface MensajeChat {
  id: string;
  rol: 'usuario' | 'asistente' | 'sistema';
  texto: string;
  creadoEn: string;
  intencion?: IntencionChatQuimera;
  plan?: NuevoObjetivoInput | null;
  objetivoId?: string | null;
  planEnviado?: boolean;
  planObjetivoCreadoId?: string | null;
  accionPendiente?: AccionPendienteChat | null;
}

export interface ConversacionProyecto {
  proyectoId: string;
  creadoEn: string;
  actualizadoEn: string;
  mensajes: MensajeChat[];
  objetivoActivoId?: string | null;
}

export interface ContextoLocalProyecto {
  repo: string;
  base_commit: string;
  archivos_codigo: string[];
  archivos_pruebas: string[];
  carpeta_docs?: string;
  test_command?: string;
}

function leerAlmacen<T>(clave: string, respaldo: T): T {
  if (typeof localStorage === 'undefined') return respaldo;
  try {
    const crudo = localStorage.getItem(clave);
    if (!crudo) return respaldo;
    return JSON.parse(crudo) as T;
  } catch {
    return respaldo;
  }
}

function escribirAlmacen(clave: string, valor: unknown): void {
  if (typeof localStorage === 'undefined') return;
  try {
    localStorage.setItem(clave, JSON.stringify(valor));
  } catch {
    // Ignorar cuota llena o modo privado sin bloquear la interfaz
  }
}

export const chats = $state({
  porProyecto: leerAlmacen<Record<string, ConversacionProyecto>>(CLAVE_CHATS, {}),
  contextos: leerAlmacen<Record<string, ContextoLocalProyecto>>(CLAVE_CONTEXTOS, {}),
  activoProyectoId: null as string | null,
  borradores: {} as Record<string, string>,
});

function persistirChats() {
  escribirAlmacen(CLAVE_CHATS, $state.snapshot(chats.porProyecto));
}

function persistirContextos() {
  escribirAlmacen(CLAVE_CONTEXTOS, $state.snapshot(chats.contextos));
}

export function generarIdMensaje(): string {
  if (typeof crypto !== 'undefined' && typeof crypto.randomUUID === 'function') {
    return crypto.randomUUID();
  }
  return `msg-${Date.now()}-${Math.random().toString(36).slice(2, 8)}`;
}

export function asegurarConversacion(proyectoId: string): ConversacionProyecto {
  const existente = chats.porProyecto[proyectoId];
  if (existente) return existente;
  const ahora = new Date().toISOString();
  const nueva: ConversacionProyecto = {
    proyectoId,
    creadoEn: ahora,
    actualizadoEn: ahora,
    mensajes: [],
    objetivoActivoId: null,
  };
  chats.porProyecto[proyectoId] = nueva;
  persistirChats();
  return nueva;
}

export function seleccionarChatProyecto(proyectoId: string): ConversacionProyecto {
  const conv = asegurarConversacion(proyectoId);
  chats.activoProyectoId = proyectoId;
  return conv;
}

export function agregarMensajeChat(
  proyectoId: string,
  entrada: Omit<MensajeChat, 'id' | 'creadoEn'> & { id?: string; creadoEn?: string },
): MensajeChat {
  const conv = asegurarConversacion(proyectoId);
  const ahora = entrada.creadoEn ?? new Date().toISOString();
  const mensaje: MensajeChat = {
    ...entrada,
    id: entrada.id ?? generarIdMensaje(),
    creadoEn: ahora,
  };
  conv.mensajes.push(mensaje);
  conv.actualizadoEn = ahora;
  if (entrada.objetivoId) {
    conv.objetivoActivoId = entrada.objetivoId;
  }
  persistirChats();
  return mensaje;
}

export function actualizarMensajeChat(
  proyectoId: string,
  mensajeId: string,
  cambios: Partial<MensajeChat>,
): void {
  const conv = chats.porProyecto[proyectoId];
  if (!conv) return;
  const idx = conv.mensajes.findIndex((m) => m.id === mensajeId);
  if (idx === -1) return;
  conv.mensajes[idx] = { ...conv.mensajes[idx], ...cambios };
  if (cambios.planObjetivoCreadoId) {
    conv.objetivoActivoId = cambios.planObjetivoCreadoId;
  }
  conv.actualizadoEn = new Date().toISOString();
  persistirChats();
}

export function obtenerContextoLocal(proyectoId: string): ContextoLocalProyecto {
  const guardado = chats.contextos[proyectoId];
  return {
    repo: guardado?.repo ?? '',
    base_commit: guardado?.base_commit ?? '',
    archivos_codigo: Array.isArray(guardado?.archivos_codigo) ? guardado.archivos_codigo : [],
    archivos_pruebas: Array.isArray(guardado?.archivos_pruebas) ? guardado.archivos_pruebas : [],
    carpeta_docs: guardado?.carpeta_docs ?? '',
    test_command: guardado?.test_command ?? '',
  };
}

export function guardarContextoLocal(proyectoId: string, ctx: ContextoLocalProyecto): void {
  chats.contextos[proyectoId] = {
    repo: ctx.repo.trim(),
    base_commit: ctx.base_commit.trim(),
    archivos_codigo: ctx.archivos_codigo.map((r) => r.trim()).filter(Boolean),
    archivos_pruebas: ctx.archivos_pruebas.map((r) => r.trim()).filter(Boolean),
    carpeta_docs: ctx.carpeta_docs?.trim() || '',
    test_command: ctx.test_command?.trim() || '',
  };
  persistirContextos();
}

export function ultimoMensajeDe(proyectoId: string): MensajeChat | null {
  const conv = chats.porProyecto[proyectoId];
  if (!conv || conv.mensajes.length === 0) return null;
  return conv.mensajes[conv.mensajes.length - 1];
}

export function recargarChatsDesdeAlmacen(): void {
  chats.porProyecto = leerAlmacen<Record<string, ConversacionProyecto>>(CLAVE_CHATS, {});
  chats.contextos = leerAlmacen<Record<string, ContextoLocalProyecto>>(CLAVE_CONTEXTOS, {});
}

export function claveBorrador(proyecto: string, tarea: string | null): string {
  return tarea ? JSON.stringify([proyecto, tarea]) : proyecto;
}

export function asegurarBorrador(proyecto: string, tarea: string | null): string {
  const clave = claveBorrador(proyecto, tarea);
  // Svelte rechaza enlazar undefined a una propiedad con $bindable('').
  chats.borradores[clave] ??= '';
  return clave;
}
