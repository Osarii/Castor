import type { RevisionSeguridad, TipoElemento } from './catalogoModelo';
import type {
  ArchivoInstalado,
  ArchivoLocalLeido,
  ArchivoPropuesta,
  ProyectoDestino,
} from './instalacionModelo';

export type TipoReforzado = 'mcps' | 'plugins';
export type FiltroTipoReforzado = 'todos' | TipoReforzado;
export type TransporteMcp = 'stdio' | 'http' | 'sse';

export const PALABRA_CONFIRMACION_ACTIVAR = 'ACTIVAR';

export type ServidorMcpAnalizado = {
  nombre: string;
  archivoOrigen: string;
  transporte: TransporteMcp;
  comando: string | null;
  args: string[];
  url: string | null;
  hostsConectados: string[];
  variablesEntorno: string[];
  cabeceras: string[];
  riesgos: string[];
  permitidoActivar: boolean;
  motivoBloqueo: string | null;
};

export type EjecucionDetectada = {
  servidor: string;
  comando: string;
  args: string[];
  archivoOrigen: string;
  aviso: string | null;
};

export type ConexionDetectada = {
  destino: string;
  protocolo: string;
  motivo: string;
};

export type ComponenteBloqueado = {
  categoria: string;
  detalle: string;
  motivo: string;
};

export type CompatibilidadAgenteReforzado = {
  id: string;
  nombre: string;
  estado: string;
  aplicaMcp: boolean;
  aplicaGuiasTexto: boolean;
  motivo: string;
};

export type AnalisisReforzado = {
  servidoresMcp: ServidorMcpAnalizado[];
  ejecuciones: EjecucionDetectada[];
  conexiones: ConexionDetectada[];
  variablesEntorno: string[];
  componentesBloqueados: ComponenteBloqueado[];
  archivosBloqueados: string[];
  archivosGuiasSeguras: string[];
  tieneContenidoActivable: boolean;
  motivoNoActivable: string | null;
  compatibilidadAgentes: CompatibilidadAgenteReforzado[];
  avisos: string[];
};

export type PropuestaReforzada = {
  version: number;
  propuestaId: string;
  proyectoId: string;
  proyectoNombre: string | null;
  elementoId: string;
  tipo: TipoElemento;
  name: string;
  path: string;
  category: string;
  description: string;
  author: string | null;
  repo: string | null;
  versionElemento: string | null;
  license: string | null;
  skillspector: RevisionSeguridad | null;
  requiereConfirmarPrecaucion: boolean;
  fuenteRepo: string;
  commitSha: string;
  commitFecha: string | null;
  sha256Total: string;
  bytesTotales: number;
  creadaEn: number;
  esActualizacion: boolean;
  hayCambios: boolean;
  commitAnterior: string | null;
  sha256Anterior: string | null;
  archivos: ArchivoPropuesta[];
  archivosEliminados: string[];
  analisis: AnalisisReforzado;
};

export type ElementoReforzado = {
  id: string;
  tipo: TipoElemento;
  name: string;
  path: string;
  category: string;
  description: string;
  author: string | null;
  repo: string | null;
  version: string | null;
  license: string | null;
  skillspector: RevisionSeguridad | null;
  fuenteRepo: string;
  commitSha: string;
  commitFecha: string | null;
  sha256Total: string;
  bytesTotales: number;
  instaladoEn: number;
  actualizadoEn: number;
  activo: boolean;
  dobleConfirmacion: boolean;
  activadoEn: number | null;
  archivos: ArchivoInstalado[];
  analisis: AnalisisReforzado;
};

export type RespuestaReforzados = {
  version: number;
  proyectoId: string;
  proyectoNombre: string | null;
  ubicacion: string;
  total: number;
  totalActivos: number;
  conteos: Record<string, number>;
  compatibilidadAgentes: CompatibilidadAgenteReforzado[];
  elementos: ElementoReforzado[];
};

export type DetalleReforzado = {
  version: number;
  proyectoId: string;
  proyectoNombre: string | null;
  ubicacion: string;
  elemento: ElementoReforzado;
  archivos: ArchivoLocalLeido[];
};

export type SolicitudAprobacionReforzada = {
  proyectoId: string;
  propuestaId: string;
  commitSha: string;
  sha256Total: string;
  archivosRevisados: string[];
  aceptoPrecaucion: boolean;
  aceptoRiesgosEjecucionRed: boolean;
  aprobado: boolean;
};

export type SolicitudActivacionReforzada = {
  proyectoId: string;
  id: string;
  commitSha: string;
  sha256Total: string;
  primeraConfirmacion: boolean;
  segundaConfirmacion: boolean;
  confirmacionTexto: string;
};

export type ContextoReforzadoUi = {
  proyecto: ProyectoDestino | null;
  reforzadosPorId: Record<string, ElementoReforzado>;
  preparandoId: string | null;
  alSolicitarRevision: (id: string, esActualizacion: boolean) => void;
  alSolicitarActivacion: (elemento: ElementoReforzado) => void;
  alDesactivar: (id: string) => void;
  alVerReforzado: (id: string) => void;
};

export const tiposReforzados: readonly { id: TipoReforzado; nombre: string }[] = [
  { id: 'mcps', nombre: 'MCPs' },
  { id: 'plugins', nombre: 'Plugins' },
];

export const NOTA_APROBACION_REFORZADA =
  'Queda apagado por defecto, aislado por proyecto y nunca activa hooks, ajustes ni mods.';

export function esTipoReforzado(tipo: TipoElemento): tipo is TipoReforzado {
  return tipo === 'mcps' || tipo === 'plugins';
}

export function puedePrepararReforzado(
  tipo: TipoElemento,
  skillspector: RevisionSeguridad | null | undefined,
): { permitido: boolean; bloqueado: boolean; requierePrecaucion: boolean; motivo: string } {
  if (!esTipoReforzado(tipo)) {
    return {
      permitido: false,
      bloqueado: false,
      requierePrecaucion: false,
      motivo: 'Solo los MCPs y plugins usan aprobación reforzada.',
    };
  }
  if (skillspector?.recommendation === 'DO_NOT_INSTALL') {
    return {
      permitido: false,
      bloqueado: true,
      requierePrecaucion: false,
      motivo: 'Bloqueado: Skillspector marcó este elemento como DO_NOT_INSTALL.',
    };
  }
  if (skillspector?.recommendation === 'CAUTION') {
    return {
      permitido: true,
      bloqueado: false,
      requierePrecaucion: true,
      motivo: 'Precaución (CAUTION): revisa qué ejecuta, a qué se conecta y todos sus archivos.',
    };
  }
  return {
    permitido: true,
    bloqueado: false,
    requierePrecaucion: false,
    motivo: 'Revisa qué ejecuta y a qué se conecta; se instala apagado por defecto.',
  };
}

export function progresoArchivosReforzado(
  propuesta: PropuestaReforzada,
  revisados: Iterable<string>,
): {
  total: number;
  revisados: number;
  faltantes: string[];
  completo: boolean;
  siguientePendiente: string | null;
} {
  const conjunto = new Set(revisados);
  const faltantes = propuesta.archivos
    .map(a => a.rutaRelativa)
    .filter(r => !conjunto.has(r));
  const total = propuesta.archivos.length;
  return {
    total,
    revisados: total - faltantes.length,
    faltantes,
    completo: total > 0 && faltantes.length === 0,
    siguientePendiente: faltantes[0] ?? null,
  };
}

export function puedeAprobarInstalacionReforzada(
  propuesta: PropuestaReforzada,
  revisados: Iterable<string>,
  aceptoPrecaucion: boolean,
  aceptoRiesgos: boolean,
): { ok: boolean; motivo: string } {
  const progreso = progresoArchivosReforzado(propuesta, revisados);
  if (!progreso.completo) {
    return {
      ok: false,
      motivo: `Revisa los ${progreso.faltantes.length} archivos pendientes antes de instalar.`,
    };
  }
  if (propuesta.requiereConfirmarPrecaucion && !aceptoPrecaucion) {
    return {
      ok: false,
      motivo: 'Confirma que leíste el aviso de precaución (CAUTION).',
    };
  }
  if (!aceptoRiesgos) {
    return {
      ok: false,
      motivo: 'Confirma que revisaste qué ejecuta, a qué se conecta y las reglas de aislamiento.',
    };
  }
  return { ok: true, motivo: '' };
}

export function puedeConfirmarActivacionReforzada(
  elemento: ElementoReforzado,
  paso: 1 | 2,
  confEjecucionRed: boolean,
  confAislamiento: boolean,
  confSegunda: boolean,
  texto: string,
): { ok: boolean; motivo: string } {
  if (!elemento.analisis.tieneContenidoActivable) {
    return {
      ok: false,
      motivo:
        elemento.analisis.motivoNoActivable ??
        'Este elemento no contiene servidores MCP ni guías seguras activables.',
    };
  }
  if (!confEjecucionRed || !confAislamiento) {
    return {
      ok: false,
      motivo: 'Marca las dos casillas de revisión de ejecución, red y aislamiento.',
    };
  }
  if (paso === 1) return { ok: true, motivo: '' };
  if (!confSegunda) {
    return {
      ok: false,
      motivo: 'Marca la segunda confirmación explícita antes de activar.',
    };
  }
  if (texto.trim().toUpperCase() !== PALABRA_CONFIRMACION_ACTIVAR) {
    return {
      ok: false,
      motivo: `Escribe ${PALABRA_CONFIRMACION_ACTIVAR} para completar la segunda confirmación.`,
    };
  }
  return { ok: true, motivo: '' };
}

export function etiquetaEstadoAgenteMcp(
  estado: string,
): { texto: string; clase: 'trabajando' | 'necesita' | 'error' | 'hecha' } {
  switch (estado) {
    case 'compatible_aislado':
      return { texto: 'Permitido en aislamiento', clase: 'trabajando' };
    case 'solo_texto_plugin':
      return { texto: 'Solo guías de texto', clase: 'necesita' };
    case 'no_seguro_mcp':
      return { texto: 'MCP bloqueado (no seguro)', clase: 'error' };
    default:
      return { texto: 'Sin contenido activo', clase: 'hecha' };
  }
}

export function etiquetaCategoriaBloqueada(categoria: string): string {
  switch (categoria) {
    case 'hooks':
      return 'Hook bloqueado';
    case 'settings':
      return 'Ajuste bloqueado';
    case 'mods':
      return 'Mod bloqueado';
    case 'permisos':
      return 'Permisos ignorados';
    case 'instalador':
      return 'Instalador ignorado';
    default:
      return 'Bloqueado';
  }
}

function esSha40(valor: unknown): valor is string {
  return typeof valor === 'string' && /^[0-9a-fA-F]{40}$/.test(valor);
}

function esSha64(valor: unknown): valor is string {
  return typeof valor === 'string' && /^[0-9a-fA-F]{64}$/.test(valor);
}

function validarAnalisis(valor: unknown): AnalisisReforzado {
  if (!valor || typeof valor !== 'object') {
    throw new Error('El análisis de ejecución y conexiones no es válido.');
  }
  const a = valor as Record<string, unknown>;
  if (
    !Array.isArray(a.servidoresMcp) ||
    !Array.isArray(a.ejecuciones) ||
    !Array.isArray(a.conexiones) ||
    !Array.isArray(a.variablesEntorno) ||
    !Array.isArray(a.componentesBloqueados) ||
    !Array.isArray(a.archivosBloqueados) ||
    !Array.isArray(a.archivosGuiasSeguras) ||
    typeof a.tieneContenidoActivable !== 'boolean' ||
    !Array.isArray(a.compatibilidadAgentes) ||
    !Array.isArray(a.avisos)
  ) {
    throw new Error('El análisis reforzado recibido está incompleto.');
  }
  return a as unknown as AnalisisReforzado;
}

export function validarPropuestaReforzada(valor: unknown): PropuestaReforzada {
  if (!valor || typeof valor !== 'object') {
    throw new Error('La propuesta reforzada no es válida.');
  }
  const v = valor as Record<string, unknown>;
  if (
    typeof v.propuestaId !== 'string' ||
    typeof v.proyectoId !== 'string' ||
    typeof v.elementoId !== 'string' ||
    typeof v.name !== 'string' ||
    !esSha40(v.commitSha) ||
    !esSha64(v.sha256Total) ||
    !Array.isArray(v.archivos) ||
    v.archivos.length === 0
  ) {
    throw new Error('La propuesta reforzada no cumple el contrato de integridad.');
  }
  validarAnalisis(v.analisis);
  return v as unknown as PropuestaReforzada;
}

export function validarElementoReforzado(valor: unknown): ElementoReforzado {
  if (!valor || typeof valor !== 'object') {
    throw new Error('El elemento reforzado no es válido.');
  }
  const v = valor as Record<string, unknown>;
  if (
    typeof v.id !== 'string' ||
    typeof v.name !== 'string' ||
    !esSha40(v.commitSha) ||
    !esSha64(v.sha256Total) ||
    typeof v.activo !== 'boolean' ||
    typeof v.dobleConfirmacion !== 'boolean' ||
    !Array.isArray(v.archivos)
  ) {
    throw new Error('El registro del MCP o plugin está incompleto.');
  }
  validarAnalisis(v.analisis);
  return v as unknown as ElementoReforzado;
}

export function validarRespuestaReforzados(valor: unknown): RespuestaReforzados {
  if (!valor || typeof valor !== 'object') {
    throw new Error('La lista de MCPs y plugins no es válida.');
  }
  const v = valor as Record<string, unknown>;
  if (
    typeof v.proyectoId !== 'string' ||
    typeof v.ubicacion !== 'string' ||
    typeof v.total !== 'number' ||
    typeof v.totalActivos !== 'number' ||
    !v.conteos ||
    typeof v.conteos !== 'object' ||
    !Array.isArray(v.compatibilidadAgentes) ||
    !Array.isArray(v.elementos)
  ) {
    throw new Error('El formato de «MCPs y plugins» no coincide con el contrato.');
  }
  for (const el of v.elementos) validarElementoReforzado(el);
  return v as unknown as RespuestaReforzados;
}

export function validarDetalleReforzado(valor: unknown): DetalleReforzado {
  if (!valor || typeof valor !== 'object') {
    throw new Error('El detalle del MCP o plugin no es válido.');
  }
  const v = valor as Record<string, unknown>;
  if (
    typeof v.proyectoId !== 'string' ||
    typeof v.ubicacion !== 'string' ||
    !Array.isArray(v.archivos)
  ) {
    throw new Error('El detalle local recibido está incompleto.');
  }
  validarElementoReforzado(v.elemento);
  return v as unknown as DetalleReforzado;
}
