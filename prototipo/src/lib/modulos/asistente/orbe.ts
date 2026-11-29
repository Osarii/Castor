import type { Estado } from './modelo';

export function mostrarResplandor(abierto: boolean, foco: boolean, visible: boolean, estado: Estado) {
  return abierto && foco && visible && ['leyendo', 'pensando', 'comprobando', 'ejecutando'].includes(estado);
}

export function leerPreferencias(texto: string | null) {
  let v: Record<string, unknown> = {};
  try { const dato = JSON.parse(texto ?? '{}'); if (dato && typeof dato === 'object') v = dato; } catch {}
  return { reacciones: v.reacciones !== false, oculto: v.oculto === true };
}
export type Hecho = { id: string; proyecto: string; titulo: string; estado: string };
export function reaccionAnterior(anteriores: Map<string, string>, hechos: Hecho[]): Hecho | undefined {
  let nuevo: Hecho | undefined;
  for (const h of hechos) {
    if (anteriores.get(h.id) !== h.estado && ['necesita', 'verificada', 'fallida', 'completada'].includes(h.estado)) nuevo ??= h;
    anteriores.set(h.id, h.estado);
  }
  const ids = new Set(hechos.map(h => h.id));
  for (const id of anteriores.keys()) if (!ids.has(id)) anteriores.delete(id);
  return nuevo;
}

/** Cede un turno para mostrar progreso y atender Cancelar, sin esperar al dibujo. */
export async function aplicarAcciones<T>(acciones: readonly T[], vigente: () => boolean, aplicar: (a: T, indice: number) => void, progreso: (a: T, indice: number) => void) {
  for (const [i, a] of acciones.entries()) {
    if (!vigente()) return false;
    progreso(a, i);
    await new Promise<void>(resolver => setTimeout(resolver, 0));
    if (!vigente()) return false;
    aplicar(a, i);
  }
  return true;
}
