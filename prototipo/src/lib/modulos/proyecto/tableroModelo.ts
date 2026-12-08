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

export { motivoLegible } from '../persistente/textoHumanoModelo';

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
