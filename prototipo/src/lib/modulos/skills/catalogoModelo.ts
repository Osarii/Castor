import type { FiltroGrupo } from './gruposModelo';

export type TipoElemento =
  | 'skills'
  | 'agents'
  | 'commands'
  | 'mcps'
  | 'plugins'
  | 'settings'
  | 'hooks'
  | 'mods'
  | 'templates'
  | 'loops'
  | 'sandbox';

export type FiltroTipo = 'todos' | TipoElemento;
export type RecomendacionSeguridad = 'SAFE' | 'CAUTION' | 'DO_NOT_INSTALL';
export type FiltroSeguridad = 'todos' | RecomendacionSeguridad | 'sin_revision';

export type RevisionSeguridad = {
  score: number | null;
  severity: string | null;
  recommendation: RecomendacionSeguridad;
  issueCount: number;
  hallazgos?: unknown[];
  autorVerificado?: boolean;
};

export type ContenidoPlugin = {
  elementos: string[];
  resumen: Record<string, number>;
};

export type ArchivoElemento = {
  nombre: string;
  rutaRepo: string;
  candidatosRepo: string[];
  principal: boolean;
};

export type ResumenElemento = {
  id: string;
  tipo: TipoElemento;
  name: string;
  path: string;
  category: string;
  resumenEs?: string;
  grupo?: string;
  descriptionCorta: string;
  author: string | null;
  license: string | null;
  downloads: number;
  skillspector: RevisionSeguridad | null;
  politica: string;
  archivosCantidad: number;
  bytesTotales?: number | null;
};

export type RespuestaCatalogo = {
  version: number;
  fuente: string;
  actualizadoEn: number;
  desdeCache: boolean;
  aviso: string;
  totalCatalogo: number;
  totalFiltrados: number;
  pagina: number;
  totalPaginas: number;
  limite: number;
  conteos: Record<string, number>;
  categorias: string[];
  conteosGrupo?: Record<string, number>;
  bloqueadas?: number;
  items: ResumenElemento[];
};

export type DetalleElemento = {
  versionDatos: number;
  id: string;
  tipo: TipoElemento;
  name: string;
  path: string;
  category: string;
  resumenEs?: string;
  grupo?: string;
  description: string;
  author: string | null;
  repo: string | null;
  repoGithub: [string, string] | null;
  version: string | null;
  license: string | null;
  keywords: string[];
  downloads: number;
  references: string[];
  skillspector: RevisionSeguridad | null;
  installCommand: string | null;
  contains: ContenidoPlugin | null;
  source: string | null;
  politica: string;
  archivos: ArchivoElemento[];
  bytesTotales?: number | null;
};

export type RespuestaArchivo = {
  version: number;
  id: string;
  rutaRepo: string;
  nombre: string;
  fuente: string;
  actualizadoEn: number;
  sha256: string;
  bytes: number;
  contenido: string;
  desdeCache: boolean;
  aviso: string;
};

export type FiltroCatalogo = {
  tipo?: FiltroTipo;
  categoria?: string;
  grupo?: FiltroGrupo;
  mostrarBloqueadas?: boolean;
  seguridad?: FiltroSeguridad;
  texto?: string;
  pagina?: number;
  limite?: number;
};

export const tiposPrincipales: readonly { id: TipoElemento; nombre: string; singular: string }[] = [
  { id: 'skills', nombre: 'Skills', singular: 'Skill' },
  { id: 'agents', nombre: 'Agentes', singular: 'Agente' },
  { id: 'commands', nombre: 'Comandos', singular: 'Comando' },
  { id: 'mcps', nombre: 'MCPs', singular: 'MCP' },
  { id: 'plugins', nombre: 'Plugins', singular: 'Plugin' },
  { id: 'settings', nombre: 'Ajustes', singular: 'Ajuste' },
  { id: 'hooks', nombre: 'Hooks', singular: 'Hook' },
  { id: 'mods', nombre: 'Mods', singular: 'Mod' },
];

export const tiposExtra: readonly { id: TipoElemento; nombre: string; singular: string }[] = [
  { id: 'templates', nombre: 'Plantillas', singular: 'Plantilla' },
  { id: 'loops', nombre: 'Bucles', singular: 'Bucle' },
  { id: 'sandbox', nombre: 'Sandbox', singular: 'Sandbox' },
];

const todosLosTipos = [...tiposPrincipales, ...tiposExtra];

export function nombreTipo(tipo: TipoElemento): string {
  return todosLosTipos.find(t => t.id === tipo)?.nombre ?? tipo;
}

export function nombreTipoSingular(tipo: TipoElemento): string {
  return todosLosTipos.find(t => t.id === tipo)?.singular ?? tipo;
}

export function textoLicencia(licencia: string | null | undefined): string {
  const limpio = licencia?.trim() ?? '';
  return limpio || 'Sin dato';
}

export function textoAutor(autor: string | null | undefined): string {
  const limpio = autor?.trim() ?? '';
  return limpio || 'Sin dato';
}

export function descripcionPolitica(politica: string, bloqueado: boolean): string {
  if (bloqueado) {
    return 'Bloqueado por la revisión de seguridad (DO_NOT_INSTALL). Solo lectura para inspección.';
  }
  switch (politica) {
    case 'inspeccionable_texto':
      return 'Archivos de texto instalables en todo Quimera. Revisa todos sus archivos antes de aprobar la instalación.';
    case 'requiere_aprobacion_reforzada':
      return 'Aprobación reforzada: muestra qué ejecuta y a qué se conecta, queda apagado por defecto y exige segunda confirmación dentro del aislamiento.';
    default:
      return 'Solo lectura: modifica permisos o ejecuta código específico de Claude Code; no se instala en Quimera.';
  }
}

export type InsigniaSeguridad = {
  clase: 'trabajando' | 'necesita' | 'error' | 'hecha';
  etiqueta: string;
  detalle: string;
  bloqueado: boolean;
};

export function insigniaSeguridad(rev: RevisionSeguridad | null | undefined): InsigniaSeguridad {
  if (!rev) {
    return {
      clase: 'hecha',
      etiqueta: 'Sin revisión',
      detalle: 'El catálogo no incluye resultado de Skillspector para este elemento.',
      bloqueado: false,
    };
  }
  if (rev.recommendation === 'DO_NOT_INSTALL') {
    return {
      clase: 'error',
      etiqueta: 'Bloqueado · No instalar',
      detalle: 'Skillspector recomienda no instalar este elemento. Quimera bloquea su instalación.',
      bloqueado: true,
    };
  }
  if (rev.recommendation === 'CAUTION') {
    return {
      clase: 'necesita',
      etiqueta: 'Precaución',
      detalle: 'Skillspector marcó hallazgos que requieren revisar los archivos con cuidado.',
      bloqueado: false,
    };
  }
  return {
    clase: 'trabajando',
    etiqueta: 'Revisado (SAFE)',
    detalle: 'Skillspector no marcó bloqueos. Revisión de terceros, no es una garantía.',
    bloqueado: false,
  };
}

export function formatearBytes(bytes: number): string {
  if (!Number.isFinite(bytes) || bytes < 0) return '0 B';
  if (bytes < 1024) return `${bytes} B`;
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KiB`;
  return `${(bytes / (1024 * 1024)).toFixed(2)} MiB`;
}

export function formatearFechaUnix(segundos: number): string {
  if (!Number.isFinite(segundos) || segundos <= 0) return 'Sin fecha';
  const d = new Date(segundos * 1000);
  return `${d.toLocaleDateString('es-CR', { dateStyle: 'medium' })} · ${d.toLocaleTimeString('es-CR', { timeStyle: 'short' })}`;
}

export function formatearFechaCortaUnix(segundos: number): string {
  if (!Number.isFinite(segundos) || segundos <= 0) return 'Sin fecha';
  return new Date(segundos * 1000).toLocaleDateString('es-CR');
}

export function validarRespuestaCatalogo(valor: unknown): RespuestaCatalogo {
  if (!valor || typeof valor !== 'object') {
    throw new Error('La respuesta del catálogo no es válida.');
  }
  const v = valor as Record<string, unknown>;
  if (
    typeof v.fuente !== 'string' ||
    typeof v.actualizadoEn !== 'number' ||
    typeof v.desdeCache !== 'boolean' ||
    typeof v.totalCatalogo !== 'number' ||
    typeof v.totalFiltrados !== 'number' ||
    typeof v.pagina !== 'number' ||
    typeof v.totalPaginas !== 'number' ||
    !Array.isArray(v.items) ||
    !Array.isArray(v.categorias) ||
    !v.conteos ||
    typeof v.conteos !== 'object'
  ) {
    throw new Error('El formato del catálogo recibido no coincide con el contrato.');
  }
  return v as unknown as RespuestaCatalogo;
}

export function validarDetalleElemento(valor: unknown): DetalleElemento {
  if (!valor || typeof valor !== 'object') {
    throw new Error('El detalle del elemento no es válido.');
  }
  const v = valor as Record<string, unknown>;
  if (
    typeof v.id !== 'string' ||
    typeof v.name !== 'string' ||
    typeof v.path !== 'string' ||
    !Array.isArray(v.archivos)
  ) {
    throw new Error('El detalle recibido está incompleto.');
  }
  return v as unknown as DetalleElemento;
}

export function validarRespuestaArchivo(valor: unknown): RespuestaArchivo {
  if (!valor || typeof valor !== 'object') {
    throw new Error('La respuesta del archivo no es válida.');
  }
  const v = valor as Record<string, unknown>;
  if (
    typeof v.rutaRepo !== 'string' ||
    typeof v.contenido !== 'string' ||
    typeof v.sha256 !== 'string' ||
    typeof v.bytes !== 'number'
  ) {
    throw new Error('El contenido del archivo recibido no es válido.');
  }
  return v as unknown as RespuestaArchivo;
}
