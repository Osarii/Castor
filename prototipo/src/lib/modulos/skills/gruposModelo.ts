import type { NombreIcono } from '$lib/iconos';
import type { FiltroSeguridad, FiltroTipo, ResumenElemento } from './catalogoModelo';

export type ClaveGrupo =
  | 'desarrollo'
  | 'web-diseno'
  | 'datos'
  | 'ia'
  | 'ciencia'
  | 'seguridad'
  | 'infraestructura'
  | 'productividad'
  | 'negocios'
  | 'otros';

export type FiltroGrupo = 'todas' | ClaveGrupo;

export type InfoGrupo = {
  id: ClaveGrupo;
  nombre: string;
  icono: NombreIcono;
  descripcion: string;
};

export type EntradaResumen = {
  grupo: ClaveGrupo;
  resumen: string;
};

export type MapaResumenes = Record<string, EntradaResumen>;

export type ElementoConResumen = {
  id?: string | null;
  category?: string | null;
  descriptionCorta?: string | null;
  description?: string | null;
};

export type SeccionGrupo = {
  grupo: InfoGrupo;
  total: number;
  visibles: ResumenElemento[];
};

export type FiltroCatalogoLocal = {
  tipo?: FiltroTipo;
  grupo?: FiltroGrupo;
  seguridad?: FiltroSeguridad;
  texto?: string;
};

export const GRUPOS_CATALOGO: readonly InfoGrupo[] = [
  {
    id: 'desarrollo',
    nombre: 'Desarrollo',
    icono: 'codigo',
    descripcion: 'Programación, arquitectura, pruebas, Git y herramientas de código.',
  },
  {
    id: 'web-diseno',
    nombre: 'Web y diseño',
    icono: 'imagen',
    descripcion: 'Interfaces, accesibilidad, Figma, estilos, animación y desarrollo frontend.',
  },
  {
    id: 'datos',
    nombre: 'Datos',
    icono: 'mosaico',
    descripcion: 'Bases de datos, SQL, extracción web, analítica y tuberías de datos.',
  },
  {
    id: 'ia',
    nombre: 'IA y agentes',
    icono: 'agente',
    descripcion: 'Modelos de lenguaje, prompts, memoria, RAG, MCP y flujos con agentes.',
  },
  {
    id: 'ciencia',
    nombre: 'Ciencia',
    icono: 'libro',
    descripcion: 'Investigación académica, bioinformática, artículos científicos y matemáticas.',
  },
  {
    id: 'seguridad',
    nombre: 'Seguridad',
    icono: 'escudo',
    descripcion: 'Auditorías, permisos, cumplimiento normativo, privacidad y protección.',
  },
  {
    id: 'infraestructura',
    nombre: 'Infraestructura',
    icono: 'nodo',
    descripcion: 'Nube, despliegues, contenedores, monitoreo, CI/CD y servidores.',
  },
  {
    id: 'productividad',
    nombre: 'Productividad',
    icono: 'notas',
    descripcion: 'Documentos, planificación, automatización de tareas, notas y colaboración.',
  },
  {
    id: 'negocios',
    nombre: 'Negocios y marketing',
    icono: 'maletin',
    descripcion: 'Producto, SEO, ventas, finanzas, comunicación empresarial y carrera.',
  },
  {
    id: 'otros',
    nombre: 'Otros',
    icono: 'herramienta',
    descripcion: 'Utilidades varias, viajes, entretenimiento y herramientas especializadas.',
  },
];

const CLAVES_VALIDAS = new Set<string>(GRUPOS_CATALOGO.map(g => g.id));
const ORDEN_GRUPOS = new Map<ClaveGrupo, number>(GRUPOS_CATALOGO.map((g, i) => [g.id, i]));
const INFO_POR_CLAVE = new Map<ClaveGrupo, InfoGrupo>(GRUPOS_CATALOGO.map(g => [g.id, g]));

export const MAPA_CATEGORIA_GRUPO: Readonly<Record<string, ClaveGrupo>> = {
  // Desarrollo
  development: 'desarrollo',
  'api-graphql': 'desarrollo',
  'blockchain-web3': 'desarrollo',
  devtools: 'desarrollo',
  deepgraph: 'desarrollo',
  git: 'desarrollo',
  'git-workflow': 'desarrollo',
  modernization: 'desarrollo',
  'programming-languages': 'desarrollo',
  'quality-gates': 'desarrollo',
  realtime: 'desarrollo',
  sentry: 'desarrollo',
  'soft-eng-skills': 'desarrollo',
  'game-development': 'desarrollo',
  testing: 'desarrollo',
  // Web y diseño
  'creative-design': 'web-diseno',
  design: 'web-diseno',
  accessibility: 'web-diseno',
  'ui-analysis': 'web-diseno',
  'web-development': 'web-diseno',
  'web-tools': 'web-diseno',
  appearance: 'web-diseno',
  media: 'web-diseno',
  video: 'web-diseno',
  audio: 'web-diseno',
  // Datos
  analytics: 'datos',
  database: 'datos',
  'web-data': 'datos',
  web: 'datos',
  pocketbase: 'datos',
  // IA y agentes
  'ai-maestro': 'ia',
  'ai-research': 'ia',
  'ai-specialists': 'ia',
  'data-ai': 'ia',
  deepresearch: 'ia',
  'mcp-dev-team': 'ia',
  model: 'ia',
  partnerships: 'ia',
  hooks: 'ia',
  // Ciencia
  scientific: 'ciencia',
  science: 'ciencia',
  research: 'ciencia',
  'deep-research-team': 'ciencia',
  bioinformatics: 'ciencia',
  // Seguridad
  security: 'seguridad',
  authentication: 'seguridad',
  permissions: 'seguridad',
  analysis: 'seguridad',
  // Infraestructura
  devops: 'infraestructura',
  deployment: 'infraestructura',
  infrastructure: 'infraestructura',
  railway: 'infraestructura',
  azure: 'infraestructura',
  api: 'infraestructura',
  cloud: 'infraestructura',
  'performance-testing': 'infraestructura',
  automation: 'infraestructura',
  environment: 'infraestructura',
  statusline: 'infraestructura',
  // Productividad
  productivity: 'productividad',
  'document-processing': 'productividad',
  documentation: 'productividad',
  filesystem: 'productividad',
  'google-workspace': 'productividad',
  'obsidian-ops-team': 'productividad',
  'ocr-extraction-team': 'productividad',
  'workflow-automation': 'productividad',
  'browser_automation': 'productividad',
  cleanup: 'productividad',
  utilities: 'productividad',
  global: 'productividad',
  mcp: 'productividad',
  integration: 'productividad',
  // Negocios y marketing
  'business-marketing': 'negocios',
  career: 'negocios',
  curviate: 'negocios',
  'enterprise-communication': 'negocios',
  marketing: 'negocios',
  'open-banking-io': 'negocios',
  operations: 'negocios',
  finance: 'negocios',
  // Otros
  doordash: 'otros',
  sports: 'otros',
  travel: 'otros',
  agriculture: 'otros',
  'podcast-creator-team': 'otros',
};

export function esClaveGrupo(valor: unknown): valor is ClaveGrupo {
  return typeof valor === 'string' && CLAVES_VALIDAS.has(valor);
}

export function infoGrupo(clave: ClaveGrupo): InfoGrupo {
  return INFO_POR_CLAVE.get(clave) ?? GRUPOS_CATALOGO[GRUPOS_CATALOGO.length - 1];
}

export function grupoDe(
  elemento: Pick<ElementoConResumen, 'id' | 'category'>,
  resumenes: MapaResumenes = {},
): ClaveGrupo {
  const id = elemento.id?.trim() ?? '';
  if (id) {
    const entrada = resumenes[id];
    if (entrada && esClaveGrupo(entrada.grupo)) {
      return entrada.grupo;
    }
  }
  const cat = elemento.category?.trim().toLowerCase() ?? '';
  if (cat && cat in MAPA_CATEGORIA_GRUPO) {
    return MAPA_CATEGORIA_GRUPO[cat];
  }
  return 'otros';
}

export function resumenDe(
  elemento: ElementoConResumen,
  resumenes: MapaResumenes = {},
): string {
  const id = elemento.id?.trim() ?? '';
  if (id) {
    const texto = resumenes[id]?.resumen?.trim();
    if (texto) return texto;
  }
  return (elemento.descriptionCorta ?? elemento.description ?? '').trim();
}

export function normalizarTextoBusqueda(texto: string): string {
  return texto
    .normalize('NFD')
    .replace(/[\u0300-\u036f]/g, '')
    .toLowerCase();
}

function coincideSeguridad(item: ResumenElemento, filtro: FiltroSeguridad): boolean {
  if (filtro === 'todos') return true;
  if (filtro === 'sin_revision') return item.skillspector === null;
  return item.skillspector?.recommendation === filtro;
}

export function filtrarElementosCatalogo(
  items: readonly ResumenElemento[],
  filtro: FiltroCatalogoLocal,
  resumenes: MapaResumenes = {},
): ResumenElemento[] {
  const tipo = filtro.tipo ?? 'todos';
  const grupo = filtro.grupo ?? 'todas';
  const seguridad = filtro.seguridad ?? 'todos';
  const palabras = normalizarTextoBusqueda(filtro.texto ?? '')
    .trim()
    .split(/\s+/)
    .filter(Boolean)
    .slice(0, 12);

  return items.filter(item => {
    if (tipo !== 'todos' && item.tipo !== tipo) return false;
    if (grupo !== 'todas' && grupoDe(item, resumenes) !== grupo) return false;
    if (!coincideSeguridad(item, seguridad)) return false;
    if (palabras.length === 0) return true;
    const bolsa = normalizarTextoBusqueda(
      `${item.name} ${resumenDe(item, resumenes)} ${item.descriptionCorta} ${item.category} ${item.path} ${item.author ?? ''}`,
    );
    return palabras.every(p => bolsa.includes(p));
  });
}

export function contarPorGrupo(
  items: readonly ResumenElemento[],
  resumenes: MapaResumenes = {},
): Record<ClaveGrupo, number> {
  const conteos = Object.fromEntries(
    GRUPOS_CATALOGO.map(g => [g.id, 0]),
  ) as Record<ClaveGrupo, number>;
  for (const item of items) {
    conteos[grupoDe(item, resumenes)] += 1;
  }
  return conteos;
}

export function agruparPorSecciones(
  items: readonly ResumenElemento[],
  resumenes: MapaResumenes = {},
  limitePorSeccion = 8,
): SeccionGrupo[] {
  const cubetas = new Map<ClaveGrupo, ResumenElemento[]>();
  for (const item of items) {
    const clave = grupoDe(item, resumenes);
    const lista = cubetas.get(clave);
    if (lista) lista.push(item);
    else cubetas.set(clave, [item]);
  }

  return Array.from(cubetas.entries())
    .map(([clave, lista]) => ({
      grupo: infoGrupo(clave),
      total: lista.length,
      visibles: lista.slice(0, Math.max(0, limitePorSeccion)),
    }))
    .sort(
      (a, b) =>
        b.total - a.total ||
        (ORDEN_GRUPOS.get(a.grupo.id) ?? 99) - (ORDEN_GRUPOS.get(b.grupo.id) ?? 99),
    );
}
