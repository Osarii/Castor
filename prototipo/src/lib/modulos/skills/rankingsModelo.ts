import {
  formatearFechaUnix,
  nombreTipo,
  type ResumenElemento,
  type RevisionSeguridad,
  type TipoElemento,
} from './catalogoModelo';

export type TipoRanking = 'dia' | 'semana' | 'subida' | 'instalados';
export type FiltroTipoRanking = 'todos' | TipoElemento;
export type OrigenEmpresa = 'oficial' | 'comunidad';
export type FiltroOrigenEmpresa = 'todas' | OrigenEmpresa;
export type OrdenEmpresas = 'instalaciones' | 'componentes' | 'recientes' | 'nombre';
export type EstadoComponentesEmpresa =
  | 'completos'
  | 'parciales'
  | 'sin_catalogo'
  | 'no_disponibles';

export type ElementoRanking = {
  posicion: number;
  catalogoId: string | null;
  idFuente: string | null;
  tipo: TipoElemento | null;
  name: string;
  category: string;
  resumenEs?: string;
  grupo?: string;
  path: string;
  downloadsToday: number | null;
  downloadsWeek: number | null;
  downloadsMonth: number | null;
  downloadsTotal: number;
  installersWeek: number | null;
  installersPrevWeek: number | null;
  deltaInstaladores: number | null;
  crecimientoPorcentaje: number | null;
  author: string | null;
  license: string | null;
  skillspector: RevisionSeguridad | null;
  politica: string | null;
  disponibleEnCatalogo: boolean;
};

export type RespuestaRanking = {
  version: number;
  lista: TipoRanking;
  tipo: FiltroTipoRanking;
  fuente: string;
  fechaDato: string | null;
  actualizadoEn: number;
  desdeCache: boolean;
  aviso: string;
  alcanceCifras: string;
  total: number;
  limite: number;
  tiposDisponibles: TipoElemento[];
  bloqueadas?: number;
  items: ElementoRanking[];
};

export type RespuestaRankingsResumen = {
  version: number;
  tipo: FiltroTipoRanking;
  limite: number;
  fuente: string;
  fechaDato: string | null;
  actualizadoEn: number;
  desdeCache: boolean;
  aviso: string;
  alcanceCifras: string;
  tiposDisponibles: TipoElemento[];
  bloqueadas?: number;
  dia: ElementoRanking[];
  semana: ElementoRanking[];
  subida: ElementoRanking[];
  instalados: ElementoRanking[];
};

export type ResumenEmpresa = {
  slug: string;
  name: string;
  description: string;
  website: string | null;
  github: string | null;
  githubUrl: string | null;
  official: boolean;
  componentesOficiales?: number | null;
  componentesComunidad?: number | null;
  origen: OrigenEmpresa;
  installs: number;
  counts: Record<string, number>;
  totalComponentes: number | null;
  componentesDeclarados: number;
  componentesResueltos: number;
  estadoComponentes: EstadoComponentesEmpresa;
  lastAdded: string | null;
};

export type RespuestaEmpresas = {
  version: number;
  origen: FiltroOrigenEmpresa;
  orden: OrdenEmpresas;
  fuente: string;
  fechaDato: string | null;
  actualizadoEn: number;
  desdeCache: boolean;
  aviso: string;
  alcanceCifras: string;
  totalEmpresas: number;
  totalOficiales: number;
  totalComunidad: number;
  totalFiltradas: number;
  items: ResumenEmpresa[];
};

export type DetalleEmpresa = {
  version: number;
  fuente: string;
  fechaDato: string | null;
  actualizadoEn: number;
  desdeCache: boolean;
  aviso: string;
  alcanceCifras: string;
  empresa: ResumenEmpresa;
  componentesDeclarados: string[];
  componentes: ResumenElemento[];
  componentesNoResueltos: string[];
  bloqueadas?: number;
};

export type FiltroRanking = {
  mostrarBloqueadas?: boolean;
  lista?: TipoRanking;
  tipo?: FiltroTipoRanking;
  limite?: number;
};

export type FiltroEmpresas = {
  origen?: FiltroOrigenEmpresa;
  texto?: string;
  orden?: OrdenEmpresas;
  limite?: number;
};

export type InfoListaRanking = {
  id: TipoRanking;
  nombre: string;
  descripcion: string;
  metricaPrincipal: string;
};

export type MetadatosFuente = {
  fuente: string;
  nombreFuente: string;
  fechaTexto: string;
  desdeCache: boolean;
  alcanceCifras: string;
};

export type InsigniaOrigenEmpresa = {
  clase: 'trabajando' | 'hecha';
  etiqueta: string;
  detalle: string;
};

export type ResumenEstadoComponentes = {
  disponibles: boolean;
  etiqueta: string;
  detalle: string;
};

export type ConteoTipoEmpresa = {
  tipo: string;
  nombre: string;
  cantidad: number;
};

export const NOTA_ALCANCE_CIFRAS =
  'Cifras de instalaciones registradas en el catálogo de aitmpl.com, no globales.';

export const listasRanking: readonly InfoListaRanking[] = [
  {
    id: 'dia',
    nombre: 'Top del día',
    descripcion: 'Elementos con más descargas registradas hoy en aitmpl.com.',
    metricaPrincipal: 'Descargas hoy',
  },
  {
    id: 'semana',
    nombre: 'Top de la semana',
    descripcion: 'Elementos con mayor actividad acumulada durante los últimos 7 días.',
    metricaPrincipal: 'Descargas semana',
  },
  {
    id: 'subida',
    nombre: 'En subida',
    descripcion: 'Elementos con mayor crecimiento semanal de instalaciones respecto a la semana previa.',
    metricaPrincipal: 'Crecimiento semanal',
  },
  {
    id: 'instalados',
    nombre: 'Más instalados',
    descripcion: 'Elementos con mayor total histórico de descargas en este catálogo.',
    metricaPrincipal: 'Total en catálogo',
  },
];

export const filtrosOrigenEmpresa: readonly { id: FiltroOrigenEmpresa; nombre: string }[] = [
  { id: 'todas', nombre: 'Todas' },
  { id: 'oficial', nombre: 'Oficiales' },
  { id: 'comunidad', nombre: 'Comunidad' },
];

export const ordenesEmpresa: readonly { id: OrdenEmpresas; nombre: string }[] = [
  { id: 'instalaciones', nombre: 'Más instaladas' },
  { id: 'componentes', nombre: 'Más componentes' },
  { id: 'recientes', nombre: 'Más recientes' },
  { id: 'nombre', nombre: 'Nombre A–Z' },
];

const TIPOS_RANKING_VALIDOS = new Set<string>(['dia', 'semana', 'subida', 'instalados']);
const ESTADOS_COMPONENTES_VALIDOS = new Set<string>([
  'completos',
  'parciales',
  'sin_catalogo',
  'no_disponibles',
]);
const ORIGENES_VALIDOS = new Set<string>(['todas', 'oficial', 'comunidad']);
const ORDENES_VALIDOS = new Set<string>(['instalaciones', 'componentes', 'recientes', 'nombre']);
const TIPOS_CONOCIDOS = new Set<string>([
  'skills', 'agents', 'commands', 'mcps', 'plugins', 'settings', 'hooks', 'mods', 'templates', 'loops', 'sandbox',
]);

export function nombreListaRanking(lista: TipoRanking): string {
  return listasRanking.find(l => l.id === lista)?.nombre ?? lista;
}

export function formatearNumero(valor: number | null | undefined): string {
  if (typeof valor !== 'number' || !Number.isFinite(valor)) return 'Sin dato';
  return new Intl.NumberFormat('es-CR').format(Math.trunc(valor));
}

export function formatearFechaDato(
  fechaIso: string | null | undefined,
  actualizadoEnUnix: number,
): string {
  const limpia = (fechaIso?.trim() ?? '').replace(/([+-]\d{2}:\d{2})Z$/i, '$1');
  if (limpia) {
    const ms = Date.parse(limpia);
    if (Number.isFinite(ms)) {
      const d = new Date(ms);
      if (limpia.length <= 10) {
        return d.toLocaleDateString('es-CR', { dateStyle: 'medium', timeZone: 'UTC' });
      }
      return `${d.toLocaleDateString('es-CR', { dateStyle: 'medium', timeZone: 'UTC' })} · ${d.toLocaleTimeString('es-CR', { timeStyle: 'short', timeZone: 'UTC' })} UTC`;
    }
    return limpia;
  }
  return formatearFechaUnix(actualizadoEnUnix);
}

export function etiquetaFuente(url: string): string {
  const limpia = url.trim();
  if (!limpia) return 'Fuente desconocida';
  try {
    const parsed = new URL(limpia);
    return `${parsed.host}${parsed.pathname === '/' ? '' : parsed.pathname}`;
  } catch {
    return limpia;
  }
}

export function resumirFuenteFecha(datos: {
  fuente: string;
  fechaDato: string | null;
  actualizadoEn: number;
  desdeCache: boolean;
  alcanceCifras?: string;
}): MetadatosFuente {
  return {
    fuente: datos.fuente,
    nombreFuente: etiquetaFuente(datos.fuente),
    fechaTexto: formatearFechaDato(datos.fechaDato, datos.actualizadoEn),
    desdeCache: datos.desdeCache,
    alcanceCifras: datos.alcanceCifras?.trim() || NOTA_ALCANCE_CIFRAS,
  };
}

export function formatearVariacionSemanal(
  delta: number | null | undefined,
  porcentaje: number | null | undefined,
): string {
  if (typeof delta !== 'number' || !Number.isFinite(delta)) return 'Sin dato previo';
  if (delta === 0) return 'Sin cambio';
  const signo = delta > 0 ? '+' : '';
  const base = `${signo}${formatearNumero(delta)}`;
  if (typeof porcentaje === 'number' && Number.isFinite(porcentaje)) {
    const signoPct = porcentaje > 0 ? '+' : '';
    return `${base} (${signoPct}${Math.round(porcentaje)} %)`;
  }
  return base;
}

export function metricaPrincipalRanking(
  item: ElementoRanking,
  lista: TipoRanking,
): { valor: string; etiqueta: string } {
  switch (lista) {
    case 'dia':
      return { valor: formatearNumero(item.downloadsToday), etiqueta: 'hoy' };
    case 'semana':
      return { valor: formatearNumero(item.downloadsWeek), etiqueta: 'esta semana' };
    case 'subida':
      return {
        valor: formatearVariacionSemanal(item.deltaInstaladores, item.crecimientoPorcentaje),
        etiqueta: 'esta semana',
      };
    case 'instalados':
      return { valor: formatearNumero(item.downloadsTotal), etiqueta: 'en catálogo' };
  }
}

export function insigniaOrigenEmpresa(official: boolean, oficiales?: number | null, comunidad?: number | null): InsigniaOrigenEmpresa {
  if (oficiales !== undefined && oficiales !== null) {
    return {
      clase: official ? 'trabajando' : 'hecha',
      etiqueta: comunidad ? 'Oficiales y comunidad' : official ? 'Incluye oficiales' : 'Comunidad',
      detalle: `${formatearNumero(oficiales)} componentes oficiales${comunidad !== undefined && comunidad !== null ? ` y ${formatearNumero(comunidad)} de la comunidad` : '; resto sin atribución disponible'}. El origen corresponde a los componentes, no a toda la colección.`,
    };
  }
  if (official) {
    return {
      clase: 'trabajando',
      etiqueta: 'Oficial',
      detalle: 'Publicado o mantenido oficialmente por la empresa.',
    };
  }
  return {
    clase: 'hecha',
    etiqueta: 'Comunidad',
    detalle: 'Recopilado o mantenido por la comunidad, no oficial.',
  };
}

export function mensajeComponentesEmpresa(
  estado: EstadoComponentesEmpresa,
  declarados: number,
  resueltos: number,
): ResumenEstadoComponentes {
  switch (estado) {
    case 'completos':
      return {
        disponibles: true,
        etiqueta: `${resueltos} componentes identificados`,
        detalle: 'Todos los componentes declarados para esta empresa están disponibles en el catálogo.',
      };
    case 'parciales':
      return {
        disponibles: true,
        etiqueta: `${resueltos} de ${declarados} identificados`,
        detalle: 'Solo se muestran los componentes que coinciden de forma inequívoca con el catálogo.',
      };
    case 'sin_catalogo':
      return {
        disponibles: false,
        etiqueta: `${declarados} referencias declaradas`,
        detalle: 'Carga el catálogo completo para resolver el detalle de los componentes declarados.',
      };
    case 'no_disponibles':
      return {
        disponibles: false,
        etiqueta: 'Componentes no detallados',
        detalle:
          declarados > 0
            ? 'Ninguna referencia declarada coincide de forma inequívoca con el catálogo actual.'
            : 'La fuente no especifica qué componentes pertenecen a esta empresa.',
      };
  }
}

export function resumenConteosEmpresa(counts: Record<string, number>): ConteoTipoEmpresa[] {
  return Object.entries(counts)
    .filter(([, cantidad]) => typeof cantidad === 'number' && Number.isFinite(cantidad) && cantidad > 0)
    .map(([tipo, cantidad]) => ({
      tipo,
      nombre: TIPOS_CONOCIDOS.has(tipo) ? nombreTipo(tipo as TipoElemento) : tipo,
      cantidad,
    }))
    .sort((a, b) => b.cantidad - a.cantidad || a.nombre.localeCompare(b.nombre, 'es'));
}

export function urlExternaSegura(url: string | null | undefined): string | null {
  const limpia = url?.trim() ?? '';
  if (!limpia || limpia.length > 240) return null;
  try {
    const parsed = new URL(limpia);
    if (parsed.protocol !== 'https:' && parsed.protocol !== 'http:') return null;
    if (parsed.username || parsed.password) return null;
    return parsed.toString();
  } catch {
    return null;
  }
}

export function separarEmpresasPorOrigen(empresas: readonly ResumenEmpresa[]): {
  oficiales: ResumenEmpresa[];
  comunidad: ResumenEmpresa[];
} {
  const oficiales: ResumenEmpresa[] = [];
  const comunidad: ResumenEmpresa[] = [];
  for (const emp of empresas) {
    if (emp.official) oficiales.push(emp);
    else comunidad.push(emp);
  }
  return { oficiales, comunidad };
}

export function filtrarYOrdenarEmpresas(
  empresas: readonly ResumenEmpresa[],
  filtro: Pick<FiltroEmpresas, 'origen' | 'texto' | 'orden'> = {},
): ResumenEmpresa[] {
  const origen = filtro.origen ?? 'todas';
  const orden = filtro.orden ?? 'instalaciones';
  const palabras = (filtro.texto ?? '')
    .trim()
    .toLowerCase()
    .split(/\s+/)
    .filter(Boolean)
    .slice(0, 12);

  const lista = empresas.filter(emp => {
    if (origen === 'oficial' && !emp.official) return false;
    if (origen === 'comunidad' && emp.official && !emp.componentesComunidad) return false;
    if (palabras.length === 0) return true;
    const base = `${emp.name} ${emp.slug} ${emp.description}`.toLowerCase();
    return palabras.every(p => base.includes(p));
  });

  return lista.sort((a, b) => {
    switch (orden) {
      case 'componentes':
        return (
          (b.totalComponentes ?? 0) - (a.totalComponentes ?? 0) ||
          b.installs - a.installs ||
          a.name.localeCompare(b.name, 'es')
        );
      case 'recientes':
        return (
          (b.lastAdded ?? '').localeCompare(a.lastAdded ?? '') ||
          b.installs - a.installs ||
          a.name.localeCompare(b.name, 'es')
        );
      case 'nombre':
        return a.name.localeCompare(b.name, 'es') || a.slug.localeCompare(b.slug, 'es');
      default:
        return (
          b.installs - a.installs ||
          Number(b.official) - Number(a.official) ||
          a.name.localeCompare(b.name, 'es')
        );
    }
  });
}

export function ordenarRankingLocal(
  items: readonly ElementoRanking[],
  lista: TipoRanking,
): ElementoRanking[] {
  const copia = [...items].sort((a, b) => {
    switch (lista) {
      case 'dia':
        return (
          (b.downloadsToday ?? 0) - (a.downloadsToday ?? 0) ||
          (b.downloadsWeek ?? 0) - (a.downloadsWeek ?? 0) ||
          b.downloadsTotal - a.downloadsTotal ||
          a.name.localeCompare(b.name, 'es')
        );
      case 'semana':
        return (
          (b.downloadsWeek ?? 0) - (a.downloadsWeek ?? 0) ||
          (b.installersWeek ?? 0) - (a.installersWeek ?? 0) ||
          b.downloadsTotal - a.downloadsTotal ||
          a.name.localeCompare(b.name, 'es')
        );
      case 'subida':
        return (
          (b.deltaInstaladores ?? 0) - (a.deltaInstaladores ?? 0) ||
          (b.installersWeek ?? 0) - (a.installersWeek ?? 0) ||
          b.downloadsTotal - a.downloadsTotal ||
          a.name.localeCompare(b.name, 'es')
        );
      case 'instalados':
        return (
          b.downloadsTotal - a.downloadsTotal ||
          (b.downloadsMonth ?? 0) - (a.downloadsMonth ?? 0) ||
          a.name.localeCompare(b.name, 'es')
        );
    }
  });
  return copia.map((item, idx) => ({ ...item, posicion: idx + 1 }));
}

function esObjeto(valor: unknown): valor is Record<string, unknown> {
  return !!valor && typeof valor === 'object' && !Array.isArray(valor);
}

function esElementoRanking(valor: unknown): valor is ElementoRanking {
  if (!esObjeto(valor)) return false;
  return (
    typeof valor.posicion === 'number' &&
    typeof valor.name === 'string' &&
    typeof valor.path === 'string' &&
    typeof valor.category === 'string' &&
    typeof valor.downloadsTotal === 'number' &&
    Number.isFinite(valor.downloadsTotal) &&
    valor.downloadsTotal >= 0 &&
    typeof valor.disponibleEnCatalogo === 'boolean' &&
    (valor.catalogoId === null || typeof valor.catalogoId === 'string') &&
    (valor.tipo === null || (typeof valor.tipo === 'string' && TIPOS_CONOCIDOS.has(valor.tipo)))
  );
}

function esResumenEmpresa(valor: unknown): valor is ResumenEmpresa {
  if (!esObjeto(valor)) return false;
  return (
    typeof valor.slug === 'string' &&
    valor.slug.length > 0 &&
    typeof valor.name === 'string' &&
    typeof valor.description === 'string' &&
    typeof valor.official === 'boolean' &&
    [valor.componentesOficiales, valor.componentesComunidad].every(n => n === undefined || n === null || (typeof n === 'number' && Number.isSafeInteger(n) && n >= 0)) &&
    (valor.origen === 'oficial' || valor.origen === 'comunidad') &&
    typeof valor.installs === 'number' &&
    Number.isFinite(valor.installs) &&
    valor.installs >= 0 &&
    esObjeto(valor.counts) &&
    typeof valor.componentesDeclarados === 'number' &&
    typeof valor.componentesResueltos === 'number' &&
    typeof valor.estadoComponentes === 'string' &&
    ESTADOS_COMPONENTES_VALIDOS.has(valor.estadoComponentes)
  );
}

export function validarRespuestaRanking(valor: unknown): RespuestaRanking {
  if (!esObjeto(valor)) throw new Error('La respuesta de rankings no es válida.');
  if (
    typeof valor.lista !== 'string' ||
    !TIPOS_RANKING_VALIDOS.has(valor.lista) ||
    typeof valor.fuente !== 'string' ||
    !valor.fuente.trim() ||
    typeof valor.actualizadoEn !== 'number' ||
    typeof valor.desdeCache !== 'boolean' ||
    typeof valor.total !== 'number' ||
    typeof valor.limite !== 'number' ||
    !Array.isArray(valor.tiposDisponibles) ||
    !Array.isArray(valor.items) ||
    !valor.items.every(esElementoRanking)
  ) {
    throw new Error('El formato del ranking recibido no coincide con el contrato.');
  }
  return valor as unknown as RespuestaRanking;
}

export function validarRespuestaRankingsResumen(valor: unknown): RespuestaRankingsResumen {
  if (!esObjeto(valor)) throw new Error('El resumen de rankings no es válido.');
  if (
    typeof valor.fuente !== 'string' ||
    !valor.fuente.trim() ||
    typeof valor.actualizadoEn !== 'number' ||
    typeof valor.desdeCache !== 'boolean' ||
    !Array.isArray(valor.tiposDisponibles) ||
    !Array.isArray(valor.dia) ||
    !Array.isArray(valor.semana) ||
    !Array.isArray(valor.subida) ||
    !Array.isArray(valor.instalados) ||
    !valor.dia.every(esElementoRanking) ||
    !valor.semana.every(esElementoRanking) ||
    !valor.subida.every(esElementoRanking) ||
    !valor.instalados.every(esElementoRanking)
  ) {
    throw new Error('El formato del resumen de rankings no coincide con el contrato.');
  }
  return valor as unknown as RespuestaRankingsResumen;
}

export function validarRespuestaEmpresas(valor: unknown): RespuestaEmpresas {
  if (!esObjeto(valor)) throw new Error('La respuesta de empresas no es válida.');
  if (
    typeof valor.fuente !== 'string' ||
    !valor.fuente.trim() ||
    typeof valor.actualizadoEn !== 'number' ||
    typeof valor.desdeCache !== 'boolean' ||
    typeof valor.origen !== 'string' ||
    !ORIGENES_VALIDOS.has(valor.origen) ||
    typeof valor.orden !== 'string' ||
    !ORDENES_VALIDOS.has(valor.orden) ||
    typeof valor.totalEmpresas !== 'number' ||
    typeof valor.totalOficiales !== 'number' ||
    typeof valor.totalComunidad !== 'number' ||
    typeof valor.totalFiltradas !== 'number' ||
    !Array.isArray(valor.items) ||
    !valor.items.every(esResumenEmpresa)
  ) {
    throw new Error('El formato de empresas recibido no coincide con el contrato.');
  }
  return valor as unknown as RespuestaEmpresas;
}

export function validarDetalleEmpresa(valor: unknown): DetalleEmpresa {
  if (!esObjeto(valor)) throw new Error('El detalle de la empresa no es válido.');
  if (
    typeof valor.fuente !== 'string' ||
    !valor.fuente.trim() ||
    typeof valor.actualizadoEn !== 'number' ||
    typeof valor.desdeCache !== 'boolean' ||
    !esResumenEmpresa(valor.empresa) ||
    !Array.isArray(valor.componentesDeclarados) ||
    !Array.isArray(valor.componentes) ||
    !Array.isArray(valor.componentesNoResueltos)
  ) {
    throw new Error('El detalle de la empresa está incompleto.');
  }
  return valor as unknown as DetalleEmpresa;
}
