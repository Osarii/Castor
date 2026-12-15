import { insigniaSeguridad, type ResumenElemento, type RevisionSeguridad } from '$lib/modulos/skills/catalogoModelo';
import type { ElementoInstalado } from '$lib/modulos/skills/instalacionModelo';
import { hallazgosDe } from '$lib/modulos/skills/seguridadBibliotecaModelo';
import type { SkillDetectada } from '$lib/modulos/skills/skillsLocalesModelo';
import type {
  CapaStack,
  CapaStackNombre,
  TecnologiaDetectada,
  TipoProyecto,
} from '$lib/servicios/vistaFases';

export const TIPOS_PROYECTO: readonly TipoProyecto[] = [
  'landing',
  'sitio_web',
  'tienda',
  'erp',
  'crm',
  'panel_admin',
  'api',
  'app_movil',
  'app_escritorio',
  'automatizacion',
  'datos',
  'juego',
  'otro',
];

export const CAPAS_STACK: readonly CapaStackNombre[] = [
  'frontend',
  'backend',
  'base_de_datos',
  'pruebas',
  'despliegue',
];

export const ETIQUETA_TIPO_PROYECTO: Record<TipoProyecto, string> = {
  landing: 'Landing page',
  sitio_web: 'Sitio web',
  tienda: 'Tienda en línea',
  erp: 'ERP',
  crm: 'CRM',
  panel_admin: 'Panel de administración',
  api: 'API',
  app_movil: 'App móvil',
  app_escritorio: 'App de escritorio',
  automatizacion: 'Automatización',
  datos: 'Datos',
  juego: 'Juego',
  otro: 'Otro',
};

export const ETIQUETA_CAPA_STACK: Record<CapaStackNombre, string> = {
  frontend: 'Frontend',
  backend: 'Backend',
  base_de_datos: 'Base de datos',
  pruebas: 'Pruebas',
  despliegue: 'Despliegue',
};

export const PALABRAS_POR_TIPO: Record<TipoProyecto, readonly string[]> = {
  landing: ['landing', 'diseno', 'design', 'tipografia', 'typography', 'animacion', 'seo', 'ui', 'web'],
  sitio_web: ['web', 'sitio', 'seo', 'accesibilidad', 'diseno', 'design', 'contenido', 'frontend'],
  tienda: ['tienda', 'ecommerce', 'pagos', 'payments', 'catalogo', 'carrito', 'checkout', 'stripe'],
  erp: ['erp', 'inventario', 'facturacion', 'contabilidad', 'tablas', 'permisos', 'reportes', 'datos'],
  crm: ['crm', 'clientes', 'pipeline', 'ventas', 'tablas', 'permisos', 'reportes', 'datos'],
  panel_admin: ['admin', 'dashboard', 'panel', 'tablas', 'permisos', 'roles', 'reportes', 'metricas'],
  api: ['api', 'backend', 'rest', 'graphql', 'pruebas', 'testing', 'seguridad', 'auth'],
  app_movil: ['movil', 'mobile', 'ios', 'android', 'flutter', 'react-native', 'ui'],
  app_escritorio: ['escritorio', 'desktop', 'tauri', 'electron', 'macos', 'windows', 'rust'],
  automatizacion: ['automatizacion', 'automation', 'workflow', 'cron', 'bot', 'scraping', 'scripts'],
  datos: ['datos', 'data', 'sql', 'analytics', 'etl', 'pipeline', 'graficos', 'reportes'],
  juego: ['juego', 'game', 'canvas', 'webgl', 'fisica', 'audio', 'sprites'],
  otro: [],
};

const GRUPOS_POR_TIPO: Record<TipoProyecto, readonly string[]> = {
  landing: ['web-diseno', 'negocios'],
  sitio_web: ['web-diseno', 'negocios'],
  tienda: ['negocios', 'web-diseno', 'seguridad'],
  erp: ['datos', 'negocios', 'seguridad'],
  crm: ['negocios', 'datos', 'seguridad'],
  panel_admin: ['datos', 'web-diseno', 'seguridad'],
  api: ['desarrollo', 'seguridad', 'datos'],
  app_movil: ['desarrollo', 'web-diseno'],
  app_escritorio: ['desarrollo', 'web-diseno'],
  automatizacion: ['productividad', 'infraestructura', 'desarrollo'],
  datos: ['datos', 'ciencia'],
  juego: ['web-diseno', 'desarrollo'],
  otro: [],
};

export function esTipoProyectoValido(valor: unknown): valor is TipoProyecto {
  return typeof valor === 'string' && (TIPOS_PROYECTO as readonly string[]).includes(valor);
}

export function esCapaStackValida(valor: unknown): valor is CapaStackNombre {
  return typeof valor === 'string' && (CAPAS_STACK as readonly string[]).includes(valor);
}

export function etiquetaTipoProyecto(tipo?: TipoProyecto): string {
  return tipo ? ETIQUETA_TIPO_PROYECTO[tipo] : '';
}

export function etiquetaCapaStack(capa: string): string {
  return esCapaStackValida(capa) ? ETIQUETA_CAPA_STACK[capa] : capa;
}

export function tituloRecomendaciones(tipo?: TipoProyecto): string {
  return tipo
    ? `Recomendado para este proyecto (${ETIQUETA_TIPO_PROYECTO[tipo]})`
    : 'Recomendado para este proyecto';
}

export function normalizarStackRecomendado(lista: unknown): CapaStack[] {
  if (!Array.isArray(lista)) return [];
  const vistas = new Set<CapaStackNombre>();
  const salida: CapaStack[] = [];
  for (const item of lista) {
    if (!item || typeof item !== 'object') continue;
    const obj = item as Record<string, unknown>;
    if (!esCapaStackValida(obj.capa)) continue;
    if (vistas.has(obj.capa)) continue;
    const tecnologia = typeof obj.tecnologia === 'string' ? obj.tecnologia.trim().slice(0, 80) : '';
    const motivo = typeof obj.motivo === 'string' ? obj.motivo.trim().slice(0, 160) : '';
    if (!tecnologia) continue;
    vistas.add(obj.capa);
    salida.push({ capa: obj.capa, tecnologia, motivo });
  }
  return salida;
}

export function normalizarPalabrasSkills(lista: unknown): string[] {
  if (!Array.isArray(lista)) return [];
  const vistas = new Set<string>();
  const salida: string[] = [];
  for (const item of lista) {
    if (salida.length >= 8) break;
    if (typeof item !== 'string') continue;
    const limpia = item.trim().toLowerCase().slice(0, 40);
    if (!limpia || vistas.has(limpia)) continue;
    vistas.add(limpia);
    salida.push(limpia);
  }
  return salida;
}

export function normalizarTextoBusqueda(texto: string): string {
  return texto
    .normalize('NFD')
    .replace(/[\u0300-\u036f]/g, '')
    .toLowerCase()
    .trim();
}

function tokensTecnologia(texto: string): string[] {
  const ignorar = new Set(['js', 'ts', 'css', 'db', 'de', 'y', 'con', 'para', 'framework']);
  return normalizarTextoBusqueda(texto)
    .split(/[^a-z0-9]+/)
    .filter(t => t.length >= 2 && !ignorar.has(t));
}

export function tecnologiasCompatibles(recomendada: string, detectada: string, capa?: CapaStackNombre): boolean {
  const a = normalizarTextoBusqueda(recomendada);
  const b = normalizarTextoBusqueda(detectada);
  if (!a || !b) return true;
  if (a.includes(b) || b.includes(a)) return true;
  const tokensA = tokensTecnologia(recomendada);
  const tokensB = tokensTecnologia(detectada);
  if (capa === 'frontend') {
    const herramienta = new Set(['vite', 'typescript', 'tailwind', 'motion', 'framer', 'gsap']);
    const propiasA = tokensA.filter(t => !herramienta.has(t));
    const propiasB = tokensB.filter(t => !herramienta.has(t));
    if (propiasA.length && propiasB.length) return propiasA.some(t => propiasB.includes(t));
  }
  return tokensA.some(t => tokensB.includes(t));
}

export interface ItemStackConConflicto extends CapaStack {
  conflicto: boolean;
  detectado?: string;
}

export function detectarConflictosStack(
  recomendado: readonly CapaStack[],
  detectado: readonly TecnologiaDetectada[],
): ItemStackConConflicto[] {
  const porCapa = new Map<string, TecnologiaDetectada>();
  for (const item of detectado) {
    if (!porCapa.has(item.capa)) porCapa.set(item.capa, item);
  }
  return recomendado.map(item => {
    const existente = porCapa.get(item.capa);
    if (!existente) return { ...item, conflicto: false };
    const conflicto = !tecnologiasCompatibles(item.tecnologia, existente.tecnologia, item.capa);
    return {
      ...item,
      conflicto,
      detectado: conflicto ? existente.tecnologia : undefined,
    };
  });
}

export function editarTecnologiaStack(
  stack: readonly CapaStack[],
  capa: CapaStackNombre,
  tecnologia: string,
  motivo?: string,
): CapaStack[] {
  return stack.map(item => item.capa === capa
    ? { ...item, tecnologia, motivo: motivo ?? item.motivo }
    : item);
}

export function elegirOpcionStack(
  stack: CapaStack[],
  item: CapaStack,
  tecnologia: string,
  descripcion: string,
  recomendada?: CapaStack,
): CapaStack[] {
  if (tecnologia === item.tecnologia) return stack;
  const motivo = recomendada?.tecnologia === tecnologia ? recomendada.motivo : descripcion;
  return editarTecnologiaStack(stack, item.capa, tecnologia, motivo);
}

export function quitarCapaStack(stack: readonly CapaStack[], capa: CapaStackNombre): CapaStack[] {
  return stack.filter(item => item.capa !== capa);
}

export function combinarStackRevision(
  actual: readonly CapaStack[],
  sugerido: readonly CapaStack[],
  opciones: { conservarRevision: boolean; esApp: boolean },
): CapaStack[] {
  if (!opciones.esApp) {
    return !opciones.conservarRevision || !actual.length ? [...sugerido] : [...actual];
  }
  if (!actual.length) return [...sugerido];
  if (opciones.conservarRevision) return [...actual];
  const elegidas = new Set(actual.map(item => item.capa));
  return [...actual, ...sugerido.filter(item => !elegidas.has(item.capa))];
}

export function stackParaEnvio(stack: readonly CapaStack[]): CapaStack[] {
  return stack
    .map(item => ({
      capa: item.capa,
      tecnologia: item.tecnologia.trim(),
      motivo: item.motivo.trim(),
    }))
    .filter(item => item.tecnologia.length > 0);
}

export interface CandidataSkillPuntuacion {
  name: string;
  description?: string;
  resumenEs?: string;
  grupo?: string;
  category?: string;
}

const PALABRAS_VACIAS = new Set([
  'con', 'sin', 'del', 'las', 'los', 'una', 'uno', 'unos', 'unas', 'para', 'por', 'que',
  'como', 'este', 'esta', 'estos', 'estas', 'eso', 'esa', 'sus', 'sobre', 'entre', 'desde',
  'hasta', 'todo', 'toda', 'todos', 'todas', 'mas', 'pero', 'muy', 'the', 'and', 'for',
  'with', 'from', 'that', 'this', 'your', 'you', 'are', 'not', 'but', 'all',
]);

export const PUNTAJE_MINIMO_RECOMENDACION = 3;

function extraerPalabrasValidas(texto: string): Set<string> {
  return new Set(
    normalizarTextoBusqueda(texto)
      .split(/[^a-z0-9]+/)
      .filter(p => p.length >= 3 && !PALABRAS_VACIAS.has(p)),
  );
}

export function puntuarSkillRecomendada(
  candidata: CandidataSkillPuntuacion,
  contexto: { tipoProyecto?: TipoProyecto; palabrasSkills: readonly string[] },
): number {
  const palabrasNombre = extraerPalabrasValidas(candidata.name);
  const palabrasDesc = extraerPalabrasValidas(
    [candidata.description ?? '', candidata.resumenEs ?? ''].join(' '),
  );
  const palabrasGrupo = extraerPalabrasValidas(
    [candidata.grupo ?? '', candidata.category ?? ''].join(' '),
  );
  if (palabrasNombre.size === 0 && palabrasDesc.size === 0) return 0;

  let puntaje = 0;
  const palabras = new Set<string>();
  for (const entrada of contexto.palabrasSkills) {
    for (const token of extraerPalabrasValidas(entrada)) {
      palabras.add(token);
    }
  }

  for (const palabra of palabras) {
    if (palabrasNombre.has(palabra)) puntaje += 6;
    else if (palabrasDesc.has(palabra)) puntaje += 3;
    else if (palabrasGrupo.has(palabra)) puntaje += 2;
  }

  if (contexto.tipoProyecto && contexto.tipoProyecto !== 'otro') {
    const terminosTipo = new Set<string>();
    for (const fuente of [
      contexto.tipoProyecto.replace(/_/g, ' '),
      ...PALABRAS_POR_TIPO[contexto.tipoProyecto],
    ]) {
      for (const token of extraerPalabrasValidas(fuente)) {
        terminosTipo.add(token);
      }
    }
    for (const termino of terminosTipo) {
      if (palabras.has(termino)) continue;
      if (palabrasNombre.has(termino)) puntaje += 4;
      else if (palabrasDesc.has(termino)) puntaje += 2;
    }

    const gruposAfines = GRUPOS_POR_TIPO[contexto.tipoProyecto];
    if (puntaje > 0 && candidata.grupo && gruposAfines.includes(candidata.grupo)) {
      puntaje += 2;
    }
  }

  return puntaje;
}

export interface SkillInstaladaRecomendada {
  /** Solo las instaladas desde la biblioteca; las detectadas se identifican por nombre. */
  id?: string;
  name: string;
  description: string;
  origen: 'local' | 'instalada';
  etiquetaOrigen: string;
  sha256Total: string;
  conflicto: boolean;
  puntaje: number;
  recomendada: boolean;
}

/** Todas las instaladas y, de las detectadas, las afines o ya elegidas. Ninguna queda marcada por sí sola. */
export function recomendarSkillsInstaladas(params: {
  detectadas: readonly SkillDetectada[];
  instaladas: readonly ElementoInstalado[];
  bloqueadasNombres?: ReadonlySet<string>;
  elegidas?: ReadonlySet<string>;
  tipoProyecto?: TipoProyecto;
  palabrasSkills: readonly string[];
}): SkillInstaladaRecomendada[] {
  const bloqueadas = params.bloqueadasNombres ?? new Set<string>();
  const contexto = { tipoProyecto: params.tipoProyecto, palabrasSkills: params.palabrasSkills };
  const porNombre = new Map<string, SkillInstaladaRecomendada>();

  for (const inst of params.instaladas) {
    if (inst.tipo !== 'skills') continue;
    if (inst.skillspector?.recommendation === 'DO_NOT_INSTALL') continue;
    const clave = inst.name.toLowerCase();
    if (bloqueadas.has(clave)) continue;
    const puntaje = puntuarSkillRecomendada(
      { name: inst.name, description: inst.description, category: inst.category }, contexto);
    porNombre.set(clave, {
      id: inst.id,
      name: inst.name,
      description: inst.description,
      origen: 'instalada',
      etiquetaOrigen: 'Instalada desde la biblioteca',
      sha256Total: inst.sha256Total,
      conflicto: false,
      puntaje,
      recomendada: puntaje >= PUNTAJE_MINIMO_RECOMENDACION,
    });
  }

  for (const det of params.detectadas) {
    const clave = det.name.toLowerCase();
    if (bloqueadas.has(clave) || porNombre.has(clave)) continue;
    const puntaje = puntuarSkillRecomendada({ name: det.name, description: det.description }, contexto);
    const recomendada = puntaje >= PUNTAJE_MINIMO_RECOMENDACION;
    if (!recomendada && !params.elegidas?.has(clave)) continue;
    porNombre.set(clave, {
      name: det.name,
      description: det.description,
      origen: 'local',
      etiquetaOrigen: det.origenes.join(' · ') || 'Local',
      sha256Total: det.sha256Total,
      conflicto: det.conflicto,
      puntaje,
      recomendada,
    });
  }

  return Array.from(porNombre.values()).sort(
    (a, b) => b.puntaje - a.puntaje || a.name.localeCompare(b.name),
  );
}

/** Indica si tras actualizar aparece alguna skill que antes no se veía. */
export function hayOtrasRecomendaciones(antes: readonly string[], despues: readonly string[]): boolean {
  const vistas = new Set(antes);
  return despues.some(nombre => !vistas.has(nombre));
}

export interface SkillCatalogoRecomendada {
  item: ResumenElemento;
  puntaje: number;
  verificado: boolean;
  etiquetaSeguridad: string;
  claseSeguridad: 'trabajando' | 'necesita' | 'error' | 'hecha';
  avisoSeguridad: string;
}

export function avisoSeguridadSkill(rev: RevisionSeguridad | null | undefined) {
  const insignia = insigniaSeguridad(rev);
  const hallazgos = hallazgosDe(rev, 1);
  const aviso = hallazgos[0]?.titulo ? `${insignia.detalle} (${hallazgos[0].titulo})` : insignia.detalle;
  return {
    etiqueta: insignia.etiqueta,
    clase: insignia.clase,
    bloqueado: insignia.bloqueado,
    aviso,
  };
}

export function seleccionarSkillsCatalogo(params: {
  candidatos: readonly ResumenElemento[];
  excluidosNombres?: ReadonlySet<string>;
  tipoProyecto?: TipoProyecto;
  palabrasSkills: readonly string[];
  limite?: number;
}): SkillCatalogoRecomendada[] {
  const excluidos = params.excluidosNombres ?? new Set<string>();
  const limite = params.limite ?? 5;
  const vistos = new Map<string, SkillCatalogoRecomendada>();

  for (const item of params.candidatos) {
    if (item.tipo !== 'skills') continue;
    if (item.skillspector?.recommendation === 'DO_NOT_INSTALL') continue;
    if (excluidos.has(item.name.toLowerCase())) continue;
    if (vistos.has(item.id)) continue;

    const puntaje = puntuarSkillRecomendada(
      {
        name: item.name,
        description: item.descriptionCorta,
        resumenEs: item.resumenEs,
        grupo: item.grupo,
        category: item.category,
      },
      { tipoProyecto: params.tipoProyecto, palabrasSkills: params.palabrasSkills },
    );
    if (puntaje < PUNTAJE_MINIMO_RECOMENDACION) continue;

    const seg = avisoSeguridadSkill(item.skillspector);
    if (seg.bloqueado) continue;

    vistos.set(item.id, {
      item,
      puntaje,
      verificado: item.skillspector?.autorVerificado === true,
      etiquetaSeguridad: seg.etiqueta,
      claseSeguridad: seg.clase,
      avisoSeguridad: seg.aviso,
    });
  }

  return Array.from(vistos.values())
    .sort(
      (a, b) =>
        b.puntaje - a.puntaje ||
        Number(b.verificado) - Number(a.verificado) ||
        b.item.downloads - a.item.downloads ||
        a.item.name.localeCompare(b.item.name),
    )
    .slice(0, limite);
}
