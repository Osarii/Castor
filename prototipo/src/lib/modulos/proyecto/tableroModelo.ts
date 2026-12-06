import type { EstadoTarjeta } from '$lib/estado/tareasModelo';
import type { TareaObjetivo } from '$lib/modulos/persistente/contrato';

export const filtrosTablero = {
  necesita: ['te necesita', 'te necesitan'],
  trabajando: ['trabajando', 'trabajando'],
  hecha: ['terminada', 'terminadas'],
  dormida: ['en pausa', 'en pausa'],
} as const;

export type FiltroTablero = keyof typeof filtrosTablero;

export function contarTareas(tareas: readonly { estado: EstadoTarjeta }[]) {
  const conteos = { necesita: 0, trabajando: 0, hecha: 0, error: 0, dormida: 0 };
  for (const { estado } of tareas) conteos[estado]++;
  return conteos;
}

export function filtrarTareas<T extends { estado: EstadoTarjeta }>(tareas: T[], filtro: FiltroTablero | null) {
  return filtro ? tareas.filter(tarea => tarea.estado === filtro) : tareas;
}

export function paginaTablero<T>(tareas: readonly T[], pagina: number) {
  const tamano = 40;
  const cantidad = Math.max(1, Math.ceil(tareas.length / tamano));
  const actual = Math.max(0, Math.min(pagina, cantidad - 1));
  return { actual, cantidad, filas: tareas.slice(actual * tamano, (actual + 1) * tamano) };
}

export function faseViva(fases: readonly Pick<TareaObjetivo, 'estado' | 'revision_manual' | 'intentos'>[], estado: EstadoTarjeta) {
  return fases.findIndex(fase => {
    if (estado === 'trabajando') return fase.estado === 'en_curso';
    if (estado === 'error') return fase.estado === 'fallida_auditoria' || fase.estado === 'fallida' || fase.estado === 'bloqueada' || fase.estado === 'parcial';
    if (estado === 'necesita') return fase.estado === 'auditoria_incompleta' || fase.estado === 'esperando_aprobacion' || fase.estado === 'bloqueada'
      || (fase.estado === 'pendiente' && fase.revision_manual && fase.intentos === 0);
    return false;
  });
}

const motivos: Record<string, string> = {
  AUDIT_BUDGET_EXHAUSTED: 'Se agotó la cuota reservada para revisar los cambios.',
  BUDGET_EXHAUSTED: 'Se agotó la cuota de la tarea.',
  IMPLEMENTER_NO_CHANGES: 'El agente terminó sin guardar cambios.',
  NO_CHANGES: 'No hay cambios para revisar.',
  IMPLEMENTER_FAILED: 'El agente no pudo completar la fase.',
  IMPLEMENTER_NONZERO_EXIT: 'El agente terminó con un error.',
  MANIFEST_INVALID: 'La configuración de la fase no es válida.',
  SUPERVISOR_PLAN_FAILED: 'No se pudo preparar el plan de la fase.',
  SCOPE_VIOLATION: 'La fase cambió archivos fuera del alcance aprobado.',
  OUT_OF_SCOPE: 'La fase cambió archivos fuera del alcance aprobado.',
  PROTECTED_PATH: 'La fase intentó cambiar un archivo protegido.',
  PATH_ESCAPE: 'La fase intentó acceder a una ruta fuera de su carpeta de trabajo.',
  FINDING_OUT_OF_SCOPE: 'La revisión encontró un problema fuera del alcance de la fase.',
  AUDIT_UNPARSEABLE: 'No se pudo interpretar el resultado de la revisión.',
  AUDITOR_DIFF_UNAVAILABLE: 'La revisión no pudo obtener los cambios de la fase.',
  TESTS_EXEC_FAILED: 'No se pudieron ejecutar las pruebas.',
  TESTS_REQUIRED_FOR_PASS: 'La fase necesita pruebas aprobadas para completar la revisión.',
  AUDITOR_BLOCK: 'La revisión encontró un problema que impide continuar.',
  AUDITOR_PASS: 'La revisión de los cambios fue aprobada.',
  TEMPLATE_AUDIT: 'La revisión de la plantilla requiere atención.',
  MAX_REPAIRS_EXCEEDED: 'Se alcanzó el máximo de intentos de corrección.',
  CEREBRO_PREGUNTA: 'El agente necesita una respuesta para continuar.',
  CONFLICTO_INTEGRACION: 'Los cambios de la fase tienen conflictos con la rama base.',
  CANCELLED: 'La fase fue cancelada.',
  INTERRUPTED: 'La corrida se interrumpió antes de terminar.',
  SILENCIO: 'La corrida se detuvo tras un periodo sin actividad.',
};

export function motivoLegible(motivo: string | null | undefined): string {
  let detalle = motivo?.trim() ?? '';
  if (!detalle) return '';
  let bloqueada = false;
  let fallida = false;
  const codigos: string[] = [];
  // Un resultado puede envolver el mismo código varias veces.
  for (let prefijo; (prefijo = detalle.match(/^([A-Z][A-Z0-9_]*)(?:\s*:\s*|\s*$)/)); ) {
    const codigo = prefijo[1];
    detalle = detalle.slice(prefijo[0].length);
    bloqueada ||= codigo === 'BLOCKED' || codigo === 'BLOQUEO';
    fallida ||= codigo === 'FAILED';
    codigos.push(codigo);
  }
  for (const codigo of codigos.reverse()) {
    if (codigo === 'AUDIT_DIFF_TRUNCADO') {
      const archivo = detalle.match(/el parche de\s+(.+?)\s+tiene\s+\d/i)?.[1]
        ?? detalle.match(/^(.+?)\s+\([\d.,]+ caracteres\):/)?.[1];
      return archivo ? `La revisión no pudo leer todos los cambios: ${archivo} es demasiado grande.`
        : 'La revisión no pudo leer todos los cambios porque superan el tamaño permitido.';
    }
    if (Object.hasOwn(motivos, codigo)) return motivos[codigo];
  }
  if (bloqueada) {
    if (/^presupuesto de invocaciones agotado/i.test(detalle)) return motivos.BUDGET_EXHAUSTED;
    if (/manifiesto no es válido/i.test(detalle)) return motivos.MANIFEST_INVALID;
    return 'La fase quedó bloqueada.';
  }
  return fallida ? 'No se pudo completar la fase.' : 'Hay información adicional sobre esta fase.';
}

export function mostrarCriterio(titulo: string, criterio: string | null | undefined): boolean {
  const normalizar = (texto: string) => texto.normalize('NFD').replace(/\p{M}/gu, '')
    .toLowerCase().replace(/[^\p{L}\p{N}]+/gu, ' ').trim();
  const fase = normalizar((criterio ?? '').replace(/^\s*criterio(?: de aceptación)?\s*:\s*/i, ''));
  const tarea = normalizar(titulo);
  if (!fase || fase === tarea) return false;
  // El título puede contener el mismo pedido, recortado con puntos suspensivos.
  return !(/(?:…|\.{3})\s*$/.test(titulo) && tarea.length >= fase.length * .85 && fase.startsWith(`${tarea} `));
}

export const estadosFase = {
  verificada: ['✓', 'Verificada'],
  en_curso: ['●', 'En curso'],
  esperando_aprobacion: ['◆', 'Espera tu aprobación'],
  fallida: ['✕', 'Fallida'],
  fallida_auditoria: ['✕', 'Fallida por auditoría'],
  auditoria_incompleta: ['◆', 'Auditoría incompleta'],
  pendiente: ['○', 'Pendiente'],
  bloqueada: ['◆', 'Bloqueada'],
  parcial: ['◐', 'Parcial'],
  descartada: ['–', 'Descartada'],
} satisfies Record<TareaObjetivo['estado'], [string, string]>;
