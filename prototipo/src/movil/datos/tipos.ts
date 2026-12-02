// Tipos y contrato del servicio móvil real (Supabase).

export type RolUsuario = 'empresario' | 'fde';

export type EstadoTrabajoDb =
  | 'recibido'
  | 'revision'
  | 'propuesta'
  | 'aceptado'
  | 'en_marcha'
  | 'pausado'
  | 'terminado';

export type PerfilDb = {
  id: string;
  rol: RolUsuario;
  nombre: string;
  negocio: string;
  creado: string;
};

export type SesionAuth = {
  userId: string;
  correo: string;
};

export type TrabajoDb = {
  id: string;
  empresario_id: string;
  empresario_nombre?: string | null;
  empresario_negocio?: string | null;
  fde_id: string | null;
  titulo: string;
  resumen: string;
  estado: EstadoTrabajoDb;
  reparaciones: number;
  creado: string;
  actualizado: string;
};

export type EventoTrabajoDb = {
  id: string;
  trabajo_id: string;
  tipo: string;
  texto: string;
  creado: string;
};

export type AvisoDb = {
  id: string;
  destinatario_id: string;
  trabajo_id: string | null;
  tipo: string;
  titulo: string;
  detalle: string;
  resuelto: boolean;
  creado: string;
};

export type DispositivoDb = {
  id: string;
  usuario_id: string;
  nombre: string;
  vinculado: string;
};

export type AudioSubido = {
  ruta: string;
  nombre: string;
};

export type EstadoLanzamientoDb =
  | 'pendiente'
  | 'tomado'
  | 'en_curso'
  | 'verificado'
  | 'fallido'
  | 'cancelado';

export type OrigenLanzamientoDb = 'trabajo' | 'proyecto_propio';

export type LanzamientoDb = {
  id: string;
  trabajo_id: string;
  fde_id: string;
  origen: OrigenLanzamientoDb;
  objetivo: string;
  estado: EstadoLanzamientoDb;
  run_id?: string | null;
  resultado?: Record<string, unknown>;
  error?: string | null;
  creado: string;
  actualizado: string;
};

export interface PaginacionConsulta {
  limite?: number;
  desde?: number;
}

export interface ServicioMovil {
  readonly configurado: boolean;
  obtenerSesion(): Promise<SesionAuth | null>;
  escucharAuth(alCambiar: (sesion: SesionAuth | null) => void): () => void;
  iniciarSesion(correo: string, contrasena: string): Promise<SesionAuth>;
  canjearCodigoQr(codigo: string, nombre?: string): Promise<SesionAuth>;
  registrarEmpresario(
    correo: string,
    contrasena: string,
    nombre: string,
    negocio: string
  ): Promise<{ sesion: SesionAuth | null; requiereConfirmacion: boolean }>;
  recuperarContrasena(correo: string): Promise<void>;
  cerrarSesion(): Promise<void>;

  obtenerPerfil(userId: string): Promise<PerfilDb | null>;

  listarTrabajos(paginacion?: PaginacionConsulta): Promise<TrabajoDb[]>;
  crearTrabajoEmpresario(userId: string, titulo: string, resumen: string): Promise<TrabajoDb>;
  crearTrabajoFde(userId: string, cliente: string, titulo?: string): Promise<TrabajoDb>;
  aceptarTrabajoFde(trabajoId: string, fdeId: string): Promise<TrabajoDb>;
  renombrarTrabajo(trabajoId: string, titulo: string): Promise<TrabajoDb>;
  aceptarPropuestaEmpresario(trabajoId: string): Promise<TrabajoDb>;

  listarEventos(trabajoId: string, paginacion?: PaginacionConsulta): Promise<EventoTrabajoDb[]>;
  crearEvento(trabajoId: string, tipo: string, texto: string): Promise<EventoTrabajoDb>;

  subirAudio(userId: string, archivo: Blob, nombre: string): Promise<AudioSubido>;
  borrarAudio(ruta: string): Promise<void>;

  listarAvisos(userId: string, paginacion?: PaginacionConsulta): Promise<AvisoDb[]>;
  resolverAviso(avisoId: string): Promise<AvisoDb>;
  suscribirAvisos(
    userId: string,
    alLlegar: (aviso: AvisoDb) => void,
    alEstado?: (conectado: boolean) => void
  ): () => void;

  listarDispositivos(userId: string): Promise<DispositivoDb[]>;
  desvincularDispositivo(id: string): Promise<void>;

  crearLanzamiento(
    trabajoId: string,
    fdeId: string,
    objetivo: string,
    origen: OrigenLanzamientoDb
  ): Promise<LanzamientoDb>;
  obtenerUltimoLanzamiento(trabajoId: string): Promise<LanzamientoDb | null>;
}
