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

export function faseViva(fases: readonly Pick<TareaObjetivo, 'estado' | 'revision_manual' | 'intentos'>[], estado: EstadoTarjeta) {
  return fases.findIndex(fase => {
    if (estado === 'trabajando') return fase.estado === 'en_curso';
    if (estado === 'error') return fase.estado === 'fallida' || fase.estado === 'bloqueada' || fase.estado === 'parcial';
    if (estado === 'necesita') return fase.estado === 'esperando_aprobacion' || fase.estado === 'bloqueada'
      || (fase.estado === 'pendiente' && fase.revision_manual && fase.intentos === 0);
    return false;
  });
}

export const estadosFase = {
  verificada: ['✓', 'Verificada'],
  en_curso: ['●', 'En curso'],
  esperando_aprobacion: ['◆', 'Espera tu aprobación'],
  fallida: ['✕', 'Fallida'],
  pendiente: ['○', 'Pendiente'],
  bloqueada: ['◆', 'Bloqueada'],
  parcial: ['◐', 'Parcial'],
  descartada: ['–', 'Descartada'],
} satisfies Record<TareaObjetivo['estado'], [string, string]>;
