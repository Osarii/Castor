import type { AgentePlan, AreaFasePrevista, CapaStack, FasePrevista, TipoProyecto } from '$lib/servicios/vistaFases';

export interface BorradorPlanFases {
  proveedorPlan?: AgentePlan;
  cuentaPlanificacion: string;
  modeloPlan: string;
  original: string;
  aceptado: string;
  confirmado: boolean;
  tipoProyecto?: TipoProyecto;
  stackEditado?: CapaStack[];
  palabrasSkills?: string[];
  skillsMarcadas?: string[];
}

export const BORRADOR_PLAN_VACIO: BorradorPlanFases = {
  cuentaPlanificacion: '',
  modeloPlan: '',
  original: '',
  aceptado: '',
  confirmado: false,
};

export type EtapaCargaPlan = 'revisando' | 'planificando' | 'redactando_skill' | null;

export interface EstadoFasesPrevistas {
  tieneOriginal: boolean;
  planListo: boolean;
  cargando: boolean;
  etapaCarga: EtapaCargaPlan;
  agentePlan: AgentePlan;
  reintentando: boolean;
  creando: boolean;
  puedePlanificar: boolean;
  puedeCrear: boolean;
  faltaPlan: string;
}

export const ESTADO_FASES_VACIO: EstadoFasesPrevistas = {
  tieneOriginal: false,
  planListo: false,
  cargando: false,
  etapaCarga: null,
  agentePlan: 'codex',
  reintentando: false,
  creando: false,
  puedePlanificar: false,
  puedeCrear: false,
  faltaPlan: '',
};

export interface ContextoPlanFases {
  prompt: string;
  repo: string;
  proveedor?: string;
  proveedorPlan: AgentePlan;
  proyectoPlan?: string;
}

/**
 * Reinicia el plan si cambia el pedido, el repositorio, el proveedor o de un proyecto existente a otro.
 * Pasar de sin proyecto (vacío) a un proyecto recién creado para el mismo formulario no borra el plan.
 */
export function debeReiniciarPlan(anterior: ContextoPlanFases, actual: ContextoPlanFases): boolean {
  if (
    anterior.prompt !== actual.prompt ||
    anterior.repo !== actual.repo ||
    (anterior.proveedor ?? '') !== (actual.proveedor ?? '') ||
    anterior.proveedorPlan !== actual.proveedorPlan
  ) {
    return true;
  }
  const proyectoAnterior = anterior.proyectoPlan?.trim() ?? '';
  const proyectoActual = actual.proyectoPlan?.trim() ?? '';
  return Boolean(proyectoAnterior) && proyectoAnterior !== proyectoActual;
}

export const AREAS_FASE: Record<AreaFasePrevista, string> = {
  frontend: 'Frontend', backend: 'Backend', integracion: 'Integración',
  pruebas: 'Pruebas', docs: 'Documentación', datos: 'Datos', otro: 'Otra área',
};

export const lineas = (texto: string) => texto.split('\n').map(p => p.trim()).filter(Boolean);

export function explicitarDependencias(fases: FasePrevista[]) {
  return fases.map((fase, i) => ({
    ...fase, depende_de: fase.depende_de ?? (i ? [fases[i - 1].id] : []),
  }));
}

export function editarEstructura(
  fases: FasePrevista[], i: number, accion: 'subir' | 'bajar' | 'unir' | 'partir', idNuevo?: string,
): FasePrevista[] {
  const fase = fases[i];
  if (!fase) return fases;
  const unir = (a: string[] = [], b: string[] = []) => [...new Set([...a, ...b])];
  const lista = [...fases];
  if (accion === 'subir' || accion === 'bajar') {
    const j = i + (accion === 'subir' ? -1 : 1);
    if (!lista[j]) return fases;
    [lista[i], lista[j]] = [lista[j], lista[i]];
    return lista;
  }
  if (accion === 'partir') {
    if (!idNuevo || fases.length >= 6 || fases.some(f => f.id === idNuevo)) return fases;
    const corte = Math.ceil((fase.pasos?.length ?? 0) / 2);
    lista[i] = { ...fase, pasos: fase.pasos?.slice(0, corte), motivo_fase_unica: undefined };
    lista.splice(i + 1, 0, {
      ...fase, id: idNuevo, titulo: fase.titulo + ' · continuación', pasos: fase.pasos?.slice(corte),
      depende_de: unir([fase.id], fase.depende_de), motivo_fase_unica: undefined,
    });
    return lista.map(f => f.id === idNuevo ? f : { ...f, depende_de: f.depende_de?.map(d => d === fase.id ? idNuevo : d) });
  }
  const siguiente = fases[i + 1];
  if (fases.length <= 2 || !siguiente || siguiente.area !== fase.area) return fases;
  lista.splice(i, 2, {
    ...fase, titulo: [fase.titulo, siguiente.titulo].join(' / '),
    objetivo: [fase.objetivo, siguiente.objetivo].filter(Boolean).join('\n'),
    detalle: [fase.detalle, siguiente.detalle].join('\n'),
    archivos: unir(fase.archivos, siguiente.archivos),
    pasos: unir(fase.pasos, siguiente.pasos),
    criterios: unir(fase.criterios, siguiente.criterios),
    pruebas: unir(fase.pruebas, siguiente.pruebas),
    endpoints: unir(fase.endpoints, siguiente.endpoints),
    ruta_captura: fase.ruta_captura ?? siguiente.ruta_captura,
    depende_de: unir(fase.depende_de, siguiente.depende_de).filter(d => d !== fase.id && d !== siguiente.id),
  });
  return lista.map(f => ({ ...f, depende_de: unir(f.depende_de?.map(d => d === siguiente.id ? fase.id : d)) }));
}
