import type { Caso, Dispositivo, PerfilFde, Propuesta, Proyecto, Reunion, Trabajo, Turno } from '$lib/tipos';

/**
 * Contrato entre la interfaz y el origen de los datos.
 * Hoy lo cumple `ejemplo.ts` (datos en memoria); en la app de escritorio lo
 * cumplirá una implementación con `invoke` de Tauri sin tocar los módulos.
 */
export interface Servicios {
  /** Equipos vinculados a la cuenta (Mac, PC con Windows…) y si están en línea. */
  listarDispositivos(): Promise<Dispositivo[]>;
  listarProyectos(): Promise<Proyecto[]>;
  propuestaPendiente(): Promise<Propuesta | null>;
  listarReuniones(): Promise<Reunion[]>;
  obtenerTranscripcion(id: string): Promise<Turno[]>;
  /** Biblioteca PRIVADA del FDE. Devuelve solo casos por encima del umbral. */
  buscarCasos(consulta: string): Promise<Caso[]>;
  recientesCastor(): Promise<Caso[]>;
  /** Acepta una sesión pendiente y crea su proyecto en el servidor. */
  aceptarSesion(id: string): Promise<unknown>;
  /** Lista trabajos del mercado Castor Trabajos. */
  listarTrabajos(): Promise<Trabajo[]>;
  /** Obtiene el perfil y puntuación del FDE actual. */
  obtenerPerfilFde(): Promise<PerfilFde>;
  /** Acepta un trabajo abierto y lo pasa a estado «en curso». */
  aceptarTrabajo(id: string): Promise<Trabajo>;
}

/** Similitud mínima para decir «hay un caso parecido» (calibración del 2026-11-16). */
export const UMBRAL_CASO = 0.62;
