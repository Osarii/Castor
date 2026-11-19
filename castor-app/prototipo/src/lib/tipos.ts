// Tipos del dominio de Castor (compartidos por todos los módulos).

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
  /** Tareas recientes o en marcha (se ven bajo el proyecto en la barra). */
  tareas: Tarea[];
};

export type EstadoTarea = 'corriendo' | 'hecha' | 'pendiente' | 'error';
export type Tarea = { id: string; texto: string; estado: EstadoTarea; cuando: string };

/** Un equipo vinculado a la misma cuenta (p. ej. la Mac y la PC con Windows). */
export type Dispositivo = {
  id: string;
  nombre: string;
  sistema: 'mac' | 'windows';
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
// Castor Trabajos (mercado de consultoría)
// ============================================================
export type SectorTrabajo = 'Comercio' | 'Salud' | 'Logística' | 'Servicios';
export type EstadoTrabajo = 'abierto' | 'en_curso' | 'cerrado';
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
  empresario: { nombre: string; calificacion: number; trabajos: number };
  hitos: Hito[];
  mensajes: MensajeTrabajo[];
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
