import type { RevisionCopia } from './seguridadBibliotecaModelo';
import type { RevisionSeguridad, TipoElemento } from './catalogoModelo';
import type { ContextoReforzadoUi } from './reforzadoModelo';

export type TipoInstalable = 'skills' | 'agents' | 'commands';
export type FiltroTipoInstalado = 'todos' | TipoInstalable;
export type EstadoCambioArchivo = 'nuevo' | 'modificado' | 'sin_cambios' | 'eliminado';

export type ArchivoPropuesta = {
  nombre: string;
  rutaRelativa: string;
  rutaRepo: string;
  sha256: string;
  bytes: number;
  contenido: string;
  estadoCambio: EstadoCambioArchivo;
};

export type ArchivoInstalado = {
  nombre: string;
  rutaRelativa: string;
  rutaRepo: string;
  sha256: string;
  bytes: number;
};

export type PropuestaInstalacion = {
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
  /** Marca de tiempo Unix en segundos. */
  creadaEn: number;
  esActualizacion: boolean;
  hayCambios: boolean;
  commitAnterior: string | null;
  sha256Anterior: string | null;
  archivos: ArchivoPropuesta[];
  archivosEliminados: string[];
};

export type ElementoInstalado = {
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
  /** Marca de tiempo Unix en segundos. */
  instaladoEn: number;
  /** Marca de tiempo Unix en segundos. */
  actualizadoEn: number;
  archivos: ArchivoInstalado[];
};

export type RespuestaInstalados = {
  version: number;
  proyectoId: string;
  proyectoNombre: string | null;
  ubicacion: string;
  total: number;
  conteos: Record<string, number>;
  elementos: ElementoInstalado[];
  revisiones?: RevisionCopia[];
};

export type SolicitudAprobacion = {
  proyectoId: string;
  propuestaId: string;
  commitSha: string;
  sha256Total: string;
  archivosRevisados: string[];
  aceptoPrecaucion: boolean;
  aprobado: boolean;
};

export type ArchivoLocalLeido = {
  nombre: string;
  rutaRelativa: string;
  rutaRepo: string;
  sha256: string;
  bytes: number;
  contenido: string;
  integro: boolean;
};

export type DetalleInstalado = {
  version: number;
  proyectoId: string;
  proyectoNombre: string | null;
  ubicacion: string;
  elemento: ElementoInstalado;
  archivos: ArchivoLocalLeido[];
};

export type ProyectoDestino = {
  id: string;
  nombre: string;
};

export type ContextoInstalacionUi = {
  proyecto: ProyectoDestino | null;
  instaladosPorId: Record<string, ElementoInstalado>;
  preparandoId: string | null;
  alSolicitarInstalacion: (id: string, esActualizacion: boolean) => void;
  alVerInstalado: (id: string) => void;
  reforzado?: ContextoReforzadoUi;
};

export const tiposInstalables: readonly { id: TipoInstalable; nombre: string }[] = [
  { id: 'skills', nombre: 'Skills' },
  { id: 'agents', nombre: 'Agentes' },
  { id: 'commands', nombre: 'Comandos' },
];

export const NOTA_ALMACENAMIENTO_QUIMERA =
  'Se guarda por proyecto en los datos de Quimera, nunca en ~/.claude, ~/.codex ni ~/.gemini.';

export function esTipoInstalable(tipo: TipoElemento): tipo is TipoInstalable {
  return tipo === 'skills' || tipo === 'agents' || tipo === 'commands';
}

export function puedeInstalarElemento(
  tipo: TipoElemento,
  skillspector: RevisionSeguridad | null | undefined,
): { permitido: boolean; bloqueado: boolean; requierePrecaucion: boolean; motivo: string } {
  if (!esTipoInstalable(tipo)) {
    if (tipo === 'mcps' || tipo === 'plugins') {
      return {
        permitido: false,
        bloqueado: false,
        requierePrecaucion: false,
        motivo: 'Requiere aprobación reforzada (L5); no se instala como texto en esta vista.',
      };
    }
    return {
      permitido: false,
      bloqueado: false,
      requierePrecaucion: false,
      motivo: 'Solo lectura: este tipo no se instala en Quimera.',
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
      motivo: 'Precaución (CAUTION): revisa todos los archivos antes de aprobar.',
    };
  }
  return {
    permitido: true,
    bloqueado: false,
    requierePrecaucion: false,
    motivo: 'Archivos de texto revisables antes de instalar.',
  };
}

export function etiquetaEstadoCambio(estado: EstadoCambioArchivo): string {
  switch (estado) {
    case 'nuevo':
      return 'Nuevo';
    case 'modificado':
      return 'Modificado';
    case 'eliminado':
      return 'Eliminado';
    default:
      return 'Sin cambios';
  }
}

export function claseEstadoCambio(
  estado: EstadoCambioArchivo,
): 'trabajando' | 'necesita' | 'hecha' | 'error' {
  switch (estado) {
    case 'nuevo':
      return 'trabajando';
    case 'modificado':
      return 'necesita';
    case 'eliminado':
      return 'error';
    default:
      return 'hecha';
  }
}

export function progresoRevisionArchivos(
  propuesta: PropuestaInstalacion,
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
    .filter(ruta => !conjunto.has(ruta));
  const total = propuesta.archivos.length;
  return {
    total,
    revisados: total - faltantes.length,
    faltantes,
    completo: total > 0 && faltantes.length === 0,
    siguientePendiente: faltantes[0] ?? null,
  };
}

export function puedeAprobarPropuesta(
  propuesta: PropuestaInstalacion,
  revisados: Iterable<string>,
  aceptoPrecaucion: boolean,
): { ok: boolean; motivo: string } {
  const progreso = progresoRevisionArchivos(propuesta, revisados);
  if (!progreso.completo) {
    return {
      ok: false,
      motivo: `Revisa los ${progreso.faltantes.length} archivos pendientes antes de aprobar.`,
    };
  }
  if (propuesta.requiereConfirmarPrecaucion && !aceptoPrecaucion) {
    return {
      ok: false,
      motivo: 'Confirma que leíste el aviso de precaución (CAUTION) para continuar.',
    };
  }
  return { ok: true, motivo: '' };
}

export function validarProyectoIdCliente(proyectoId: string): string {
  const limpio = proyectoId.trim();
  if (
    !limpio ||
    limpio.length > 128 ||
    limpio.startsWith('.') ||
    limpio.includes('..') ||
    !/^[A-Za-z0-9_.-]+$/.test(limpio)
  ) {
    throw new Error('Selecciona un proyecto válido antes de continuar.');
  }
  return limpio;
}

export function resolverProyectoDestino(
  lista: readonly ProyectoDestino[],
  proyectoNavId: string | null | undefined,
  seleccionManualId: string | null | undefined,
): ProyectoDestino | null {
  if (!lista.length) return null;
  if (seleccionManualId) {
    const manual = lista.find(p => p.id === seleccionManualId);
    if (manual) return manual;
  }
  if (proyectoNavId) {
    const activo = lista.find(p => p.id === proyectoNavId);
    if (activo) return activo;
  }
  return lista[0];
}

export function formatearCommitCorto(sha: string | null | undefined): string {
  const limpio = sha?.trim() ?? '';
  return limpio ? limpio.slice(0, 7) : 'Sin commit';
}

export function formatearShaCorto(sha: string | null | undefined): string {
  const limpio = sha?.trim() ?? '';
  return limpio ? limpio.slice(0, 12) : 'Sin huella';
}

function esSha40(valor: unknown): valor is string {
  return typeof valor === 'string' && /^[0-9a-fA-F]{40}$/.test(valor);
}

function esSha64(valor: unknown): valor is string {
  return typeof valor === 'string' && /^[0-9a-fA-F]{64}$/.test(valor);
}

export function validarPropuestaInstalacion(valor: unknown): PropuestaInstalacion {
  if (!valor || typeof valor !== 'object') {
    throw new Error('La propuesta de instalación no es válida.');
  }
  const v = valor as Record<string, unknown>;
  if (
    typeof v.propuestaId !== 'string' ||
    typeof v.proyectoId !== 'string' ||
    typeof v.elementoId !== 'string' ||
    typeof v.name !== 'string' ||
    !esSha40(v.commitSha) ||
    !esSha64(v.sha256Total) ||
    typeof v.requiereConfirmarPrecaucion !== 'boolean' ||
    typeof v.esActualizacion !== 'boolean' ||
    typeof v.hayCambios !== 'boolean' ||
    !Array.isArray(v.archivos) ||
    v.archivos.length === 0 ||
    !Array.isArray(v.archivosEliminados)
  ) {
    throw new Error('La propuesta recibida no cumple el contrato de integridad.');
  }
  for (const arch of v.archivos) {
    if (!arch || typeof arch !== 'object') {
      throw new Error('Un archivo de la propuesta no es válido.');
    }
    const a = arch as Record<string, unknown>;
    if (
      typeof a.rutaRelativa !== 'string' ||
      typeof a.contenido !== 'string' ||
      !esSha64(a.sha256) ||
      typeof a.bytes !== 'number'
    ) {
      throw new Error('Un archivo de la propuesta no incluye contenido o huella válida.');
    }
  }
  return v as unknown as PropuestaInstalacion;
}

export function validarElementoInstalado(valor: unknown): ElementoInstalado {
  if (!valor || typeof valor !== 'object') {
    throw new Error('El elemento instalado no es válido.');
  }
  const v = valor as Record<string, unknown>;
  if (
    typeof v.id !== 'string' ||
    typeof v.name !== 'string' ||
    !esSha40(v.commitSha) ||
    !esSha64(v.sha256Total) ||
    !Array.isArray(v.archivos)
  ) {
    throw new Error('El registro del elemento instalado está incompleto.');
  }
  return v as unknown as ElementoInstalado;
}

export function validarRespuestaInstalados(valor: unknown): RespuestaInstalados {
  if (!valor || typeof valor !== 'object') {
    throw new Error('La lista de instalados no es válida.');
  }
  const v = valor as Record<string, unknown>;
  if (
    typeof v.proyectoId !== 'string' ||
    typeof v.ubicacion !== 'string' ||
    typeof v.total !== 'number' ||
    !v.conteos ||
    typeof v.conteos !== 'object' ||
    !Array.isArray(v.elementos)
  ) {
    throw new Error('El formato de «Mis instalados» no coincide con el contrato.');
  }
  for (const el of v.elementos) validarElementoInstalado(el);
  return v as unknown as RespuestaInstalados;
}

export function validarDetalleInstalado(valor: unknown): DetalleInstalado {
  if (!valor || typeof valor !== 'object') {
    throw new Error('El detalle del elemento instalado no es válido.');
  }
  const v = valor as Record<string, unknown>;
  if (
    typeof v.proyectoId !== 'string' ||
    typeof v.ubicacion !== 'string' ||
    !Array.isArray(v.archivos)
  ) {
    throw new Error('El detalle local recibido está incompleto.');
  }
  validarElementoInstalado(v.elemento);
  for (const arch of v.archivos) {
    if (!arch || typeof arch !== 'object') {
      throw new Error('Un archivo local leído no es válido.');
    }
    const a = arch as Record<string, unknown>;
    if (
      typeof a.rutaRelativa !== 'string' ||
      typeof a.contenido !== 'string' ||
      typeof a.integro !== 'boolean'
    ) {
      throw new Error('Un archivo local leído está incompleto.');
    }
  }
  return v as unknown as DetalleInstalado;
}
