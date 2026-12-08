export type EstadoCarpeta = 'repositorio' | 'sin_git' | 'vacia' | 'no_existe' | '';
export type EstadoDeteccion = 'cargando' | 'lista' | 'vacia' | 'error';
export type PasoNuevaTarea = 1 | 2 | 3;

export const PASOS_NUEVA_TAREA: readonly { numero: PasoNuevaTarea; etiqueta: string }[] = [
  { numero: 1, etiqueta: 'Datos' },
  { numero: 2, etiqueta: 'Revisar pedido' },
  { numero: 3, etiqueta: 'Fases' },
];

export interface DatosNuevaTarea {
  crearProyecto: boolean;
  proyectoId: string;
  titulo: string;
  repo: string;
  criterio: string;
  estadoCarpeta: EstadoCarpeta;
  deteccion: EstadoDeteccion;
  faltaPlan: string;
  planListo: boolean;
  planificando: boolean;
  creando: boolean;
  puedePlanificar: boolean;
  puedeCrear: boolean;
}

export function queFaltaDatos(
  datos: Pick<DatosNuevaTarea, 'crearProyecto' | 'proyectoId' | 'titulo' | 'repo' | 'criterio' | 'estadoCarpeta' | 'deteccion'>,
): string {
  if (!datos.crearProyecto && !datos.proyectoId.trim()) return 'Falta elegir el proyecto';
  if (!datos.titulo.trim()) return 'Falta el nombre';
  if (!datos.repo.trim()) return 'Falta elegir la carpeta';
  if (datos.estadoCarpeta === 'no_existe') return 'La carpeta no existe';
  if (datos.estadoCarpeta === 'sin_git' || datos.estadoCarpeta === 'vacia') return 'Falta preparar la carpeta con Git';
  if (datos.crearProyecto && !datos.criterio.trim()) return 'Falta describir qué debe hacer';
  if (datos.deteccion === 'cargando') return 'Detectando agentes…';
  if (datos.deteccion === 'vacia') return 'Falta iniciar sesión en un agente';
  if (datos.deteccion === 'error') return 'No se pudieron consultar los agentes';
  return '';
}

export function datosListosParaPlan(
  datos: Pick<DatosNuevaTarea, 'crearProyecto' | 'proyectoId' | 'titulo' | 'repo' | 'criterio' | 'estadoCarpeta' | 'deteccion'>,
): boolean {
  return queFaltaDatos(datos) === '';
}

export function queFaltaNuevaTarea(datos: DatosNuevaTarea): string {
  if (datos.creando || datos.planificando) return '';
  const faltante = queFaltaDatos(datos);
  if (faltante) return faltante;
  if (datos.planListo) return '';
  return datos.faltaPlan;
}

export function pasoActualNuevaTarea(datos: DatosNuevaTarea): PasoNuevaTarea {
  if (!datosListosParaPlan(datos)) return 1;
  if (datos.planListo) return 3;
  return 2;
}

export function etiquetaBotonPrincipal(
  datos: Pick<DatosNuevaTarea, 'crearProyecto' | 'planListo' | 'planificando' | 'creando'>,
): string {
  if (datos.creando) return 'Creando…';
  if (datos.planificando) return 'Planificando…';
  if (datos.planListo) return datos.crearProyecto ? 'Crear proyecto' : 'Crear tarea';
  return 'Planificar';
}

export function principalDeshabilitadoNuevaTarea(datos: DatosNuevaTarea): boolean {
  if (datos.creando || datos.planificando) return true;
  if (!datosListosParaPlan(datos)) return true;
  if (datos.planListo) return !datos.puedeCrear;
  return !datos.puedePlanificar;
}
