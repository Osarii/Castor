// Tipos del dominio de Quimera (compartidos por todos los módulos).

export type Estado = 'curso' | 'ok' | 'borr' | 'ent' | 'nuevo';
export type Fila = { dt: string; dd: string; alerta?: boolean };
export type Resumen = { texto: string; filas: Fila[] };

export type Vista =
  | { tipo: 'ondas'; semilla: number; pista: 'fde' | 'emp' }
  | { tipo: 'lista'; items: { texto: string; alerta?: boolean }[] }
  | { tipo: 'esquema' }
  | { tipo: 'grande'; valor: string; nota: string };

export type Etapa = {
  id: string;
  tipo: string; // ENTREVISTA, REQUISITOS…
  estado: Estado;
  mono?: string;
  titulo: string;
  meta?: string;
  vista?: Vista;
  lanzar?: boolean;
  resumen: Resumen;
  arista?: 'ok' | 'vivo'; // cómo llega la arista a esta etapa
};

export type Proyecto = {
  id: string;
  nombre: string;
  iniciales: string;
  color: string;
  estado: Estado;
  estadoTexto: string;
  subtitulo: string; // en la barra
  x: number;
  y: number;
  resumen: { texto: string; pasos: number; filas: Fila[] };
  etapas: Etapa[];
  nuevo?: boolean;
  /** Dispositivo de la cuenta donde corre el trabajo del proyecto. */
  dispositivo: string;
  dispositivo_id?: string;
  sesion_id?: string;
  /** Id del trabajo de Supabase: es el `project_id` con el que Fiber guarda sus corridas (iniciar_mision_fiber). */
  trabajo_id?: string;
  /** Tareas recientes o en marcha (se ven bajo el proyecto en la barra). */
  tareas: Tarea[];
  /** Ruta local del repositorio git en el equipo. */
  repo?: string;
  /** Commit base o rama git de partida. */
  base_commit?: string;
};

export interface DatosNuevoProyecto {
  nombre: string;
  repo?: string;
  base_commit?: string;
}

export type EstadoTarea = 'corriendo' | 'hecha' | 'pendiente' | 'error';
export type Tarea = { id: string; texto: string; estado: EstadoTarea; cuando: string };

/** Un equipo vinculado a la misma cuenta (p. ej. la Mac, la PC con Windows o el celular). */
export type Dispositivo = {
  id: string;
  nombre: string;
  sistema: 'mac' | 'windows' | 'movil';
  detalle: string;
  enLinea: boolean;
  /** El equipo donde está abierta esta app. */
  actual?: boolean;
};

export type Reunion = { id?: string; cuando: string; hora: string; cliente: string; detalle: string; ahora?: boolean };
export type Turno = { quien: 'fde' | 'emp' | 'sin'; t: string; texto: string; choque?: boolean };
export type Caso = { k: string; sim: number; titulo: string; meta: string };
export type DatoPropuesta = { paso: string; dt: string; dd: string; nota: string; alerta?: boolean };
export type Propuesta = { transcripcion: string; cuando: string; datos: DatoPropuesta[]; proyecto: Proyecto };

// ============================================================
// Quimera Trabajos (mercado de consultoría)
// ============================================================
export type SectorTrabajo = 'Comercio' | 'Salud' | 'Logística' | 'Servicios';
export type EstadoTrabajo = 'abierto' | 'en_curso' | 'pausado' | 'cerrado';
export type EstadoHito = 'pendiente' | 'en_revision' | 'aprobado';

export type Hito = {
  id: string;
  numero: number;
  titulo: string;
  monto: number;
  nota?: string;
  estado: EstadoHito;
  entregables?: string[];
  archivo?: { nombre: string; detalle: string };
};

export type MensajeTrabajo = {
  id: string;
  quien: 'fde' | 'emp' | 'sistema';
  autor?: string;
  hora?: string;
  texto: string;
  adjunto?: { nombre: string; detalle: string };
};

export type Trabajo = {
  id: string;
  titulo: string;
  sector: SectorTrabajo;
  publicado: string;
  encaje: number;
  resumenCorto: string;
  resumenCompleto: string;
  requisitos: number;
  requisitosCumplidos: number;
  porAclarar: number;
  contradicciones: string[];
  fueraDeAlcance: string[];
  presupuestoMin: number;
  presupuestoMax: number;
  estado: EstadoTrabajo;
  /** Estado real en Supabase cuando el trabajo proviene de la base de datos. */
  estadoDb?: 'recibido' | 'revision' | 'propuesta' | 'aceptado' | 'en_marcha' | 'pausado' | 'terminado';
  empresario: { id?: string; nombre: string; negocio?: string; calificacion: number; trabajos: number };
  hitos: Hito[];
  mensajes: MensajeTrabajo[];
  /** Marcado como prioritario en la lista móvil del FDE. */
  fijado?: boolean;
  /** Indica si el trabajo está pausado esperando decisión del FDE. */
  esperandoFde?: boolean;
  /** Etapa actual legible para mostrar en el subtítulo. */
  etapaActual?: string;
  /** Identificador del consultor FDE asignado en Supabase, si existe. */
  fdeId?: string | null;
  /** Quién lleva el trabajo en el escritorio. */
  responsable?: string;
  /** Intentos de reparación automática usados (regla de las 3 reparaciones). */
  reparacionesUsadas?: number;
  /** Resumen corto de la última actividad para la tarjeta «Retomar». */
  ultimoEvento?: string;
};

export type NuevoTrabajoEntrada = {
  cliente: string;
  titulo?: string;
  sector?: SectorTrabajo;
  responsable: string;
};

export type AvisoTipo = 'reparaciones' | 'aprobacion' | 'empresario';

export type AccionAviso = {
  id: string;
  etiqueta: string;
  primaria?: boolean;
  resultado: string;
};

export type AvisoFde = {
  id: string;
  tipo: AvisoTipo;
  trabajoId: string;
  trabajoNombre: string;
  cliente: string;
  titulo: string;
  detalle: string;
  cuando: string;
  leido: boolean;
  resuelto: boolean;
  resolucion?: string;
  acciones: AccionAviso[];
};

export type CodigoVinculacion = {
  codigo: string;
  cargaQr: string;
  expiraEnSeg: number;
  creadoEn: number;
};

export type SenalFde = { etiqueta: string; valor: string; porcentaje: number };
export type TrabajoRecienteFde = { titulo: string; sector: SectorTrabajo; estrellas: number; nota?: string };

export type PerfilFde = {
  id: string;
  nombre: string;
  iniciales: string;
  verificado: boolean;
  especialidad: string;
  pais: string;
  idiomas: string[];
  puntuacion: number;
  nivel: string;
  senales: SenalFde[];
  recientes: TrabajoRecienteFde[];
};
