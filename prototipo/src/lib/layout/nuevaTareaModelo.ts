import { normalizarModo, type ModoPermisos } from '$lib/modulos/permisos/modelo';
import {
  BORRADOR_PLAN_VACIO,
  type BorradorPlanFases,
} from '$lib/modulos/persistente/planFasesModelo';
import type { AgentePlan, CapaStack, TipoProyecto } from '$lib/servicios/vistaFases';
import {
  esTipoProyectoValido,
  normalizarPalabrasSkills,
  normalizarStackRecomendado,
} from '$lib/modulos/persistente/recomendacionesProyectoModelo';
import {
  esAgenteValido,
  esEsfuerzoValido,
  esRevisorValido,
  type ConfigRol,
  type ConfigRolesMision,
} from '$lib/util/rolesAgentes';

export { BORRADOR_PLAN_VACIO, type BorradorPlanFases };

export type EstadoCarpeta = 'repositorio' | 'sin_git' | 'vacia' | 'no_existe' | '';
export type EstadoDeteccion = 'cargando' | 'lista' | 'vacia' | 'error';
export type PasoNuevaTarea = 1 | 2 | 3;

export const CLAVE_BORRADOR_NUEVO_PROYECTO = 'quimera:borrador-nuevo-proyecto';
export const CLAVE_BORRADOR_NUEVA_APP = 'quimera:borrador-nueva-app';
export const VERSION_BORRADOR_NUEVO_PROYECTO = 1;

export function claveBorradorNuevaTarea(esApp: boolean): string {
  return esApp ? CLAVE_BORRADOR_NUEVA_APP : CLAVE_BORRADOR_NUEVO_PROYECTO;
}

const AGENTES_PLAN_VALIDOS: readonly AgentePlan[] = [
  'codex',
  'claude',
  'agy',
  'gemini',
  'personalizado',
  'ollama',
  'deepseek',
  'openrouter',
];

export interface BorradorNuevoProyecto {
  proyectoCreadoId?: string;
  version: typeof VERSION_BORRADOR_NUEVO_PROYECTO;
  titulo: string;
  repo: string;
  criterio: string;
  permisos: ModoPermisos;
  base: string;
  archivos: string;
  pruebas: string;
  comando: string;
  roles?: ConfigRolesMision;
  permitirDependencias?: boolean;
  cuentaCodex: string;
  cuentaClaude: string;
  cuentaAgy: string;
  proveedorPlan?: AgentePlan;
  cuentaPlanificacion: string;
  modeloPlan: string;
  pedidoOriginal: string;
  especificacion: string;
  autorizado: boolean;
  tipoProyecto?: TipoProyecto;
  stackEditado?: CapaStack[];
  palabrasSkills?: string[];
  skillsMarcadas?: string[];
}

export interface DatosInicialesNuevaTarea {
  tituloInicial?: string;
  repoInicial?: string;
  criterioInicial?: string;
}

export const PASOS_NUEVA_TAREA: readonly { numero: PasoNuevaTarea; etiqueta: string }[] = [
  { numero: 1, etiqueta: 'Datos' },
  { numero: 2, etiqueta: 'Revisar pedido' },
  { numero: 3, etiqueta: 'Fases' },
];

export interface DatosNuevaTarea {
  crearProyecto: boolean;
  carpetaAutomatica?: boolean;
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
  datos: Pick<DatosNuevaTarea, 'crearProyecto' | 'carpetaAutomatica' | 'proyectoId' | 'titulo' | 'repo' | 'criterio' | 'estadoCarpeta' | 'deteccion'>,
): string {
  if (!datos.crearProyecto && !datos.proyectoId.trim()) return 'Falta elegir el proyecto';
  if (!datos.titulo.trim()) return 'Falta el nombre';
  if (!datos.carpetaAutomatica) {
    if (!datos.repo.trim()) return 'Falta elegir la carpeta';
    if (datos.estadoCarpeta === 'no_existe') return 'La carpeta no existe';
    if (datos.estadoCarpeta === 'sin_git' || datos.estadoCarpeta === 'vacia') return 'Falta preparar la carpeta con Git';
  }
  if (datos.crearProyecto && !datos.criterio.trim()) return 'Falta describir qué debe hacer';
  if (datos.deteccion === 'cargando') return 'Detectando agentes…';
  if (datos.deteccion === 'vacia') return 'Falta iniciar sesión en un agente';
  if (datos.deteccion === 'error') return 'No se pudieron consultar los agentes';
  return '';
}

export function datosListosParaPlan(
  datos: Pick<DatosNuevaTarea, 'crearProyecto' | 'carpetaAutomatica' | 'proyectoId' | 'titulo' | 'repo' | 'criterio' | 'estadoCarpeta' | 'deteccion'>,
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

/** Pantalla que se muestra: la pedida, sin pasar de la que los datos y el plan permiten. */
export function pasoVisibleNuevaTarea(solicitado: PasoNuevaTarea, datos: DatosNuevaTarea): PasoNuevaTarea {
  return Math.min(solicitado, pasoActualNuevaTarea(datos)) as PasoNuevaTarea;
}

/** Texto y estado del pie según la pantalla visible. */
export function pieNuevaTarea(paso: PasoNuevaTarea, datos: DatosNuevaTarea) {
  const ocupado = datos.creando || datos.planificando;
  if (paso === 1) {
    return {
      falta: ocupado ? '' : queFaltaDatos(datos),
      etiqueta: 'Siguiente',
      deshabilitado: ocupado || !datosListosParaPlan(datos),
    };
  }
  if (paso === 2 && datos.planListo && !ocupado) {
    return { falta: '', etiqueta: 'Ver fases', deshabilitado: false };
  }
  return {
    falta: queFaltaNuevaTarea(datos),
    etiqueta: etiquetaBotonPrincipal(datos),
    deshabilitado: principalDeshabilitadoNuevaTarea(datos),
  };
}

const NOMBRE_AGENTE_PLAN: Record<AgentePlan, string> = {
  codex: 'Codex',
  claude: 'Claude Code',
  agy: 'Gravity',
  gemini: 'Gemini CLI',
  personalizado: 'Agente personalizado',
  ollama: 'Ollama',
  deepseek: 'DeepSeek',
  openrouter: 'OpenRouter',
};

export interface EstadoCargaPlanificacion {
  etapa: 'revisando' | 'planificando' | 'redactando_skill';
  agente?: AgentePlan | string;
  reintentando?: boolean;
  segundos: number;
}

export interface TextoCargaPlanificacion {
  mensaje: string;
  tiempo: string;
  etiquetaBarra: string;
}

export function nombreAgentePlan(agente?: AgentePlan | string): string {
  const limpio = typeof agente === 'string' ? agente.trim() : '';
  if (!limpio) return '';
  if (limpio === 'antigravity') return NOMBRE_AGENTE_PLAN.agy;
  if (esAgentePlanValido(limpio)) return NOMBRE_AGENTE_PLAN[limpio];
  return limpio;
}

export function formatearTiempoTranscurrido(segundos: number): string {
  const total = Number.isFinite(segundos) && segundos > 0 ? Math.floor(segundos) : 0;
  const minutos = Math.floor(total / 60);
  const resto = total % 60;
  return `${minutos}:${String(resto).padStart(2, '0')}`;
}

export function textoCargaPlanificacion(estado: EstadoCargaPlanificacion): TextoCargaPlanificacion {
  const nombre = nombreAgentePlan(estado.agente);
  const sufijoReintento = estado.reintentando ? ' (reintentando)' : '';
  const base = estado.etapa === 'revisando'
    ? (nombre ? `Revisando tu pedido con ${nombre}` : 'Revisando tu pedido')
    : estado.etapa === 'redactando_skill'
      ? `${nombre || 'El agente'} está redactando la skill`
      : `${nombre || 'El agente'} está armando las fases`;
  const mensaje = `${base}${sufijoReintento}…`;
  return {
    mensaje,
    tiempo: formatearTiempoTranscurrido(estado.segundos),
    etiquetaBarra: mensaje,
  };
}

function textoSeguro(valor: unknown): string {
  return typeof valor === 'string' ? valor : '';
}

function esAgentePlanValido(valor: unknown): valor is AgentePlan {
  return typeof valor === 'string' && (AGENTES_PLAN_VALIDOS as readonly string[]).includes(valor);
}

function normalizarConfigRol(valor: unknown, soloAgente: boolean): ConfigRol | null {
  if (!valor || typeof valor !== 'object' || Array.isArray(valor)) return null;
  const obj = valor as Record<string, unknown>;
  const agenteValido = soloAgente ? esAgenteValido(obj.agente) : esRevisorValido(obj.agente);
  if (!agenteValido) return null;
  const esfuerzo = obj.esfuerzo === '' || esEsfuerzoValido(obj.esfuerzo) ? obj.esfuerzo : '';
  return {
    agente: obj.agente as ConfigRol['agente'],
    modelo: textoSeguro(obj.modelo),
    esfuerzo,
  };
}

function normalizarRolesBorrador(valor: unknown): ConfigRolesMision | undefined {
  if (!valor || typeof valor !== 'object' || Array.isArray(valor)) return undefined;
  const obj = valor as Record<string, unknown>;
  const supervisor = normalizarConfigRol(obj.supervisor, false);
  const implementador = normalizarConfigRol(obj.implementador, true);
  const auditor = normalizarConfigRol(obj.auditor, false);
  if (!supervisor || !implementador || !auditor) return undefined;
  if (!esAgenteValido(implementador.agente)) return undefined;
  return {
    supervisor,
    implementador: { ...implementador, agente: implementador.agente },
    auditor,
  };
}

export function normalizarBorradorNuevoProyecto(entrada: Partial<Omit<BorradorNuevoProyecto, 'version'>>): BorradorNuevoProyecto {
  const roles = normalizarRolesBorrador(entrada.roles);
  const proveedorPlan = esAgentePlanValido(entrada.proveedorPlan) ? entrada.proveedorPlan : undefined;
  const tipoProyecto = esTipoProyectoValido(entrada.tipoProyecto) ? entrada.tipoProyecto : undefined;
  const stackEditado = normalizarStackRecomendado(entrada.stackEditado);
  const palabrasSkills = normalizarPalabrasSkills(entrada.palabrasSkills);
  const skillsMarcadas = Array.isArray(entrada.skillsMarcadas)
    ? [...new Set(entrada.skillsMarcadas.filter((s): s is string => typeof s === 'string').map(s => s.trim()).filter(Boolean))].slice(0, 32)
    : [];
  const borrador: BorradorNuevoProyecto = {
    version: VERSION_BORRADOR_NUEVO_PROYECTO,
    titulo: textoSeguro(entrada.titulo),
    repo: textoSeguro(entrada.repo),
    criterio: textoSeguro(entrada.criterio),
    permisos: normalizarModo(entrada.permisos),
    base: textoSeguro(entrada.base),
    archivos: textoSeguro(entrada.archivos),
    pruebas: textoSeguro(entrada.pruebas),
    comando: textoSeguro(entrada.comando),
    cuentaCodex: textoSeguro(entrada.cuentaCodex),
    cuentaClaude: textoSeguro(entrada.cuentaClaude),
    cuentaAgy: textoSeguro(entrada.cuentaAgy),
    cuentaPlanificacion: textoSeguro(entrada.cuentaPlanificacion),
    modeloPlan: textoSeguro(entrada.modeloPlan),
    pedidoOriginal: textoSeguro(entrada.pedidoOriginal),
    especificacion: textoSeguro(entrada.especificacion),
    autorizado: entrada.autorizado === true,
  };
  if (roles) borrador.roles = roles;
  if (textoSeguro(entrada.proyectoCreadoId).trim()) borrador.proyectoCreadoId = textoSeguro(entrada.proyectoCreadoId).trim();
  if (typeof entrada.permitirDependencias === 'boolean') borrador.permitirDependencias = entrada.permitirDependencias;
  if (proveedorPlan) borrador.proveedorPlan = proveedorPlan;
  if (tipoProyecto) borrador.tipoProyecto = tipoProyecto;
  if (stackEditado.length) borrador.stackEditado = stackEditado;
  if (palabrasSkills.length) borrador.palabrasSkills = palabrasSkills;
  if (skillsMarcadas.length) borrador.skillsMarcadas = skillsMarcadas;
  return borrador;
}

export function borradorTieneContenido(borrador: BorradorNuevoProyecto): boolean {
  const basePersonalizada = borrador.base.trim() !== '' && borrador.base.trim() !== 'HEAD';
  return Boolean(
    borrador.titulo.trim() ||
    borrador.repo.trim() ||
    borrador.criterio.trim() ||
    basePersonalizada ||
    borrador.archivos.trim() ||
    borrador.pruebas.trim() ||
    borrador.comando.trim() ||
    borrador.pedidoOriginal.trim() ||
    borrador.especificacion.trim() ||
    borrador.autorizado,
  );
}

/** Serializa únicamente los campos permitidos del borrador (sin secretos ni plan de fases). */
export function serializarBorradorNuevoProyecto(entrada: Partial<Omit<BorradorNuevoProyecto, 'version'>>): string {
  return JSON.stringify(normalizarBorradorNuevoProyecto(entrada));
}

/** Valida y deserializa un borrador guardado; devuelve null si está corrupto o es de otra versión. */
export function deserializarBorradorNuevoProyecto(crudo: string | null | undefined): BorradorNuevoProyecto | null {
  if (!crudo || typeof crudo !== 'string') return null;
  let datos: unknown;
  try {
    datos = JSON.parse(crudo);
  } catch {
    return null;
  }
  if (!datos || typeof datos !== 'object' || Array.isArray(datos)) return null;
  const obj = datos as Record<string, unknown>;
  if (obj.version !== VERSION_BORRADOR_NUEVO_PROYECTO) return null;
  if (obj.permisos !== 'completo' && obj.permisos !== 'medio' && obj.permisos !== 'estricto') return null;
  return normalizarBorradorNuevoProyecto({
    proyectoCreadoId: textoSeguro(obj.proyectoCreadoId),
    titulo: textoSeguro(obj.titulo),
    repo: textoSeguro(obj.repo),
    criterio: textoSeguro(obj.criterio),
    permisos: obj.permisos,
    base: textoSeguro(obj.base),
    archivos: textoSeguro(obj.archivos),
    pruebas: textoSeguro(obj.pruebas),
    comando: textoSeguro(obj.comando),
    roles: obj.roles as ConfigRolesMision | undefined,
    permitirDependencias: typeof obj.permitirDependencias === 'boolean' ? obj.permitirDependencias : undefined,
    cuentaCodex: textoSeguro(obj.cuentaCodex),
    cuentaClaude: textoSeguro(obj.cuentaClaude),
    cuentaAgy: textoSeguro(obj.cuentaAgy),
    proveedorPlan: obj.proveedorPlan as AgentePlan | undefined,
    cuentaPlanificacion: textoSeguro(obj.cuentaPlanificacion),
    modeloPlan: textoSeguro(obj.modeloPlan),
    pedidoOriginal: textoSeguro(obj.pedidoOriginal),
    especificacion: textoSeguro(obj.especificacion),
    autorizado: obj.autorizado === true,
    tipoProyecto: obj.tipoProyecto as TipoProyecto | undefined,
    stackEditado: obj.stackEditado as CapaStack[] | undefined,
    palabrasSkills: obj.palabrasSkills as string[] | undefined,
    skillsMarcadas: obj.skillsMarcadas as string[] | undefined,
  });
}

export function aplicarDatosInicialesSobreBorrador(
  borrador: BorradorNuevoProyecto,
  iniciales: DatosInicialesNuevaTarea,
): BorradorNuevoProyecto {
  const tituloInicial = iniciales.tituloInicial?.trim() ?? '';
  const repoInicial = iniciales.repoInicial?.trim() ?? '';
  const criterioInicial = iniciales.criterioInicial?.trim() ?? '';
  const cambiaContextoPlan =
    (repoInicial !== '' && repoInicial !== borrador.repo.trim()) ||
    (criterioInicial !== '' && criterioInicial !== borrador.criterio.trim());
  return {
    ...borrador,
    titulo: tituloInicial || borrador.titulo,
    repo: repoInicial || borrador.repo,
    proyectoCreadoId: repoInicial && repoInicial !== borrador.repo.trim() ? undefined : borrador.proyectoCreadoId,
    criterio: criterioInicial || borrador.criterio,
    pedidoOriginal: cambiaContextoPlan ? '' : borrador.pedidoOriginal,
    especificacion: cambiaContextoPlan ? '' : borrador.especificacion,
    autorizado: cambiaContextoPlan ? false : borrador.autorizado,
    ...(cambiaContextoPlan
      ? { tipoProyecto: undefined, stackEditado: undefined, palabrasSkills: undefined, skillsMarcadas: undefined }
      : {}),
  };
}

function obtenerAlmacen(almacen?: Pick<Storage, 'getItem' | 'setItem' | 'removeItem'> | null) {
  if (almacen !== undefined) return almacen;
  try {
    return typeof localStorage === 'undefined' ? null : localStorage;
  } catch {
    return null;
  }
}

export function leerBorradorNuevoProyecto(
  almacen?: Pick<Storage, 'getItem' | 'setItem' | 'removeItem'> | null,
  clave = CLAVE_BORRADOR_NUEVO_PROYECTO,
): BorradorNuevoProyecto | null {
  try {
    const storage = obtenerAlmacen(almacen);
    if (!storage) return null;
    const borrador = deserializarBorradorNuevoProyecto(storage.getItem(clave));
    return borrador && borradorTieneContenido(borrador) ? borrador : null;
  } catch {
    return null;
  }
}

export function guardarBorradorNuevoProyecto(
  entrada: Partial<Omit<BorradorNuevoProyecto, 'version'>>,
  almacen?: Pick<Storage, 'getItem' | 'setItem' | 'removeItem'> | null,
  clave = CLAVE_BORRADOR_NUEVO_PROYECTO,
): void {
  try {
    const storage = obtenerAlmacen(almacen);
    if (!storage) return;
    const normalizado = normalizarBorradorNuevoProyecto(entrada);
    if (!borradorTieneContenido(normalizado)) return;
    storage.setItem(clave, JSON.stringify(normalizado));
  } catch {
    // Ignorar errores de cuota o almacenamiento no disponible.
  }
}

export function limpiarBorradorNuevoProyecto(
  almacen?: Pick<Storage, 'getItem' | 'setItem' | 'removeItem'> | null,
  clave = CLAVE_BORRADOR_NUEVO_PROYECTO,
): void {
  try {
    obtenerAlmacen(almacen)?.removeItem(clave);
  } catch {
    // Ignorar errores de almacenamiento no disponible.
  }
}
