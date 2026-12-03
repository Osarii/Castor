import type { TipoElemento } from './catalogoModelo';
import type { CompatibilidadAgenteReforzado } from './reforzadoModelo';

export type AgenteSoportadoUso = {
  id: string;
  nombre: string;
  estado: string;
  entrega: string;
  restricciones: string;
  notaReal: string;
};

export type ResumenElementoActivo = {
  id: string;
  tipo: TipoElemento;
  name: string;
  commitSha: string;
  sha256Total: string;
  rutasAportes: string[];
  camposIgnorados: string[];
  integro: boolean;
};

export type EstadoUsoAgentes = {
  version: number;
  proyectoId: string;
  carpetaAportes: string;
  activo: boolean;
  totalActivos: number;
  totalArchivosAportados: number;
  bytesContexto: number;
  limiteContexto: number;
  conteos: Record<string, number>;
  elementos: ResumenElementoActivo[];
  problemasIntegridad: string[];
  agentesSoportados: AgenteSoportadoUso[];
  reglas: string[];
  pendientePruebaReal: boolean;
  skillsLocalesActivas?: number;
  reforzadosActivos?: number;
  servidoresMcpActivos?: number;
  agentesMcp?: CompatibilidadAgenteReforzado[];
};

export function etiquetaEstadoAgente(
  estado: string,
): { texto: string; clase: 'trabajando' | 'necesita' | 'error' | 'hecha' } {
  switch (estado) {
    case 'simulado_verificado':
      return { texto: 'Simulado verificado', clase: 'trabajando' };
    case 'no_soportado':
      return { texto: 'No sirve', clase: 'error' };
    default:
      return { texto: 'Sin verificar', clase: 'hecha' };
  }
}

export function porcentajeContexto(bytes: number, limite: number): number {
  if (!Number.isFinite(bytes) || !Number.isFinite(limite) || limite <= 0) return 0;
  return Math.max(0, Math.min(100, Math.round((bytes / limite) * 100)));
}

export function elementosConCamposIgnorados(estado: EstadoUsoAgentes): ResumenElementoActivo[] {
  return estado.elementos.filter(el => el.integro && el.camposIgnorados.length > 0);
}

function validarAgente(valor: unknown): AgenteSoportadoUso {
  if (!valor || typeof valor !== 'object') {
    throw new Error('Un agente compatible devuelto no es válido.');
  }
  const v = valor as Record<string, unknown>;
  if (
    typeof v.id !== 'string' ||
    typeof v.nombre !== 'string' ||
    typeof v.estado !== 'string' ||
    typeof v.entrega !== 'string' ||
    typeof v.restricciones !== 'string' ||
    typeof v.notaReal !== 'string'
  ) {
    throw new Error('Faltan datos en la compatibilidad de agentes.');
  }
  return v as unknown as AgenteSoportadoUso;
}

function validarElementoActivo(valor: unknown): ResumenElementoActivo {
  if (!valor || typeof valor !== 'object') {
    throw new Error('Un elemento activo para agentes no es válido.');
  }
  const v = valor as Record<string, unknown>;
  if (
    typeof v.id !== 'string' ||
    typeof v.tipo !== 'string' ||
    typeof v.name !== 'string' ||
    typeof v.commitSha !== 'string' ||
    typeof v.sha256Total !== 'string' ||
    !Array.isArray(v.rutasAportes) ||
    !Array.isArray(v.camposIgnorados) ||
    typeof v.integro !== 'boolean'
  ) {
    throw new Error('El resumen de elemento activo está incompleto.');
  }
  return v as unknown as ResumenElementoActivo;
}

export function validarEstadoUsoAgentes(valor: unknown): EstadoUsoAgentes {
  if (!valor || typeof valor !== 'object') {
    throw new Error('El estado de uso en agentes no es válido.');
  }
  const v = valor as Record<string, unknown>;
  if (
    typeof v.proyectoId !== 'string' ||
    typeof v.carpetaAportes !== 'string' ||
    typeof v.activo !== 'boolean' ||
    typeof v.totalActivos !== 'number' ||
    typeof v.totalArchivosAportados !== 'number' ||
    typeof v.bytesContexto !== 'number' ||
    typeof v.limiteContexto !== 'number' ||
    !v.conteos ||
    typeof v.conteos !== 'object' ||
    !Array.isArray(v.elementos) ||
    !Array.isArray(v.problemasIntegridad) ||
    !Array.isArray(v.agentesSoportados) ||
    !Array.isArray(v.reglas) ||
    typeof v.pendientePruebaReal !== 'boolean'
  ) {
    throw new Error('El contrato de estado de agentes no es válido.');
  }
  for (const el of v.elementos) validarElementoActivo(el);
  for (const ag of v.agentesSoportados) validarAgente(ag);
  return v as unknown as EstadoUsoAgentes;
}
