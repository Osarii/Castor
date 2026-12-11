export const tokensFamilia = {
  acento: '--acento-texto', exito: '--ok', activo: '--traza-en-curso',
  atencion: '--atn', error: '--rojo', informacion: '--informacion', neutro: '--txt2',
} as const;
export type FamiliaColor = keyof typeof tokensFamilia;

export const estadosPorFamilia = {
  acento: [],
  exito: ['verificada', 'integrada', 'verificado', 'verificadas', 'integradas', 'hecha', 'terminado', 'terminada', 'ok', 'verified', 'passed', 'done', 'success', 'cerrado'],
  activo: ['en_curso', 'trabajando', 'running', 'curso', 'en_vivo', 'analizando', 'planificando', 'ejecutando', 'construyendo', 'probando', 'instalando', 'corriendo', 'en_marcha', 'en_ejecucion'],
  atencion: ['detenida', 'interrumpida', 'requiere_atencion', 'esperando_aprobacion', 'espera_aprobacion', 'espera_tu_aprobacion', 'bloqueada', 'bloqueado', 'blocked', 'esperando_operador', 'auditoria_incompleta', 'parcial', 'necesita', 'espera', 'pausado', 'sin_sesion', 'falta_llave', 'por_integrar', 'esperando_cuota', 'esperando_tu_decision', 'te_necesita', 'requiere_revision', 'revision_manual', 'en_pausa', 'requiere_operador'],
  error: ['fallida', 'fallidas', 'fallida_auditoria', 'error', 'failed', 'con_error', 'fallido', 'fallida_por_auditoria'],
  informacion: ['informacion', 'version_nueva', 'consejo'],
  neutro: ['pendiente', 'pendientes', 'queued', 'descartada', 'descartadas', 'dormida', 'cached', 'cancelado', 'en_reposo', 'disponible', 'sin_fases_todavia', 'recibido', 'revision', 'propuesta', 'aceptado', 'abierto', 'inactivo', 'tomado'],
} as const satisfies Record<FamiliaColor, readonly string[]>;

function normalizar(estado: string) {
  return estado.replace(/\s*\([^)]*\)$/, '').replace(/([a-z])([A-Z])/g, '$1_$2').normalize('NFD').replace(/\p{M}/gu, '').toLowerCase().replace(/[\s-]+/g, '_');
}
const familias = new Map<string, FamiliaColor>(Object.entries(estadosPorFamilia)
  .flatMap(([familia, estados]) => estados.map(estado => [estado, familia as FamiliaColor] as const)));

export function familiaDeEstado(estado: string): FamiliaColor {
  return familias.get(normalizar(estado)) ?? 'neutro';
}

export function colorEstado(estado: string) {
  return `var(${tokensFamilia[familiaDeEstado(estado)]})`;
}
