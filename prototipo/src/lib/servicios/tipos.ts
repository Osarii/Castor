import type {
  AvisoFde,
  Caso,
  CodigoVinculacion,
  DatosNuevoProyecto,
  Dispositivo,
  MensajeTrabajo,
  NuevoTrabajoEntrada,
  PerfilFde,
  Propuesta,
  Proyecto,
  Reunion,
  Trabajo,
  Turno,
} from '$lib/tipos';

/**
 * Contrato entre la interfaz de escritorio y el origen real de datos
 * (Supabase para FDE/trabajos/avisos/dispositivos y Tauri para el servidor Go local).
 */
export interface Servicios {
  /** Equipos vinculados a la cuenta (Mac, PC con Windows, celular…) y si están en línea. */
  listarDispositivos(): Promise<Dispositivo[]>;
  listarProyectos(): Promise<Proyecto[]>;
  /** Crea un nuevo proyecto propio con su repositorio y commit base opcional. */
  crearProyecto(datos: DatosNuevoProyecto): Promise<Proyecto>;
  /** Elimina un proyecto de la cuenta (sus tareas se borran aparte en Fiber). */
  eliminarProyecto(id: string): Promise<void>;
  propuestaPendiente(): Promise<Propuesta | null>;
  listarReuniones(): Promise<Reunion[]>;
  obtenerTranscripcion(id: string): Promise<Turno[]>;
  /** Biblioteca PRIVADA del FDE. Devuelve solo casos por encima del umbral. */
  buscarCasos(consulta: string): Promise<Caso[]>;
  recientesQuimera(): Promise<Caso[]>;
  /** Acepta una sesión pendiente y crea su proyecto en el servidor. */
  aceptarSesion(id: string): Promise<unknown>;
  /** Lista trabajos del mercado Quimera Trabajos. */
  listarTrabajos(): Promise<Trabajo[]>;
  /** Obtiene el perfil y puntuación del FDE actual. */
  obtenerPerfilFde(): Promise<PerfilFde>;
  /** Acepta un trabajo abierto y lo pasa a estado «en curso». */
  aceptarTrabajo(id: string): Promise<Trabajo>;
  /** Renombra el título de un trabajo asignado al FDE actual. */
  renombrarTrabajo?(id: string, titulo: string): Promise<Trabajo>;
  /** Crea un trabajo nuevo desde la hoja rápida del FDE. */
  crearTrabajo(entrada: NuevoTrabajoEntrada): Promise<Trabajo>;
  /** Envía una instrucción (escrita o dictada) al escritorio para un trabajo. */
  enviarInstruccionTrabajo(id: string, texto: string, origen: 'texto' | 'voz'): Promise<MensajeTrabajo>;
  /** Lista los avisos que requieren decisión del FDE. */
  listarAvisos(): Promise<AvisoFde[]>;
  /** Resuelve un aviso con una de sus acciones disponibles. */
  resolverAviso(avisoId: string, accionId: string): Promise<AvisoFde>;
  /** Genera un código de un solo uso y su carga QR para vincular un celular. */
  generarCodigoVinculacion(): Promise<CodigoVinculacion>;
  /** Completa la vinculación de un celular con el código de un solo uso. */
  vincularDispositivo(codigo: string, nombre?: string): Promise<Dispositivo>;
  /** Desvincula un equipo de la cuenta. */
  desvincularDispositivo(id: string): Promise<void>;
}

/** Similitud mínima para decir «hay un caso parecido» (calibración del 2026-11-16). */
export const UMBRAL_CASO = 0.62;
