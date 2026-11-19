import type { Dispositivo, Proyecto } from '$lib/tipos';

export type FilaNav =
  | { id: string; tipo: 'disp'; d: Dispositivo; cuenta: number; plegado: boolean }
  | { id: string; tipo: 'proy'; p: Proyecto };

/**
 * Agrupa proyectos por dispositivo.
 * Si el `dispositivo_id` del proyecto no está en la lista de dispositivos de la cuenta,
 * genera una entrada con el nombre del proyecto (`dispositivo`) y estado fuera de línea.
 */
export function agruparPorDispositivo(
  dispositivosLista: Dispositivo[],
  proyectosLista: Proyecto[],
  plegados: string[] = []
): FilaNav[] {
  const conocidos = new Set(dispositivosLista.map((d) => d.id));
  const extrasMap = new Map<string, Dispositivo>();

  for (const p of proyectosLista) {
    const dispId = p.dispositivo_id ?? p.dispositivo;
    if (!conocidos.has(dispId) && !extrasMap.has(dispId)) {
      extrasMap.set(dispId, {
        id: dispId,
        nombre: p.dispositivo || dispId,
        sistema: p.dispositivo?.toLowerCase().includes('mac') ? 'mac' : 'windows',
        detalle: 'Fuera de línea',
        enLinea: false,
      });
    }
  }

  const todos = [...dispositivosLista, ...extrasMap.values()];
  const out: FilaNav[] = [];

  for (const d of todos) {
    const suyos = proyectosLista.filter((p) => {
      const dispId = p.dispositivo_id ?? p.dispositivo;
      return dispId === d.id || p.dispositivo === d.id || p.dispositivo_id === d.id;
    });
    const plegado = plegados.includes(d.id);
    out.push({ id: 'disp-' + d.id, tipo: 'disp', d, cuenta: suyos.length, plegado });
    if (!plegado) {
      for (const p of suyos) {
        out.push({ id: p.id, tipo: 'proy', p });
      }
    }
  }

  return out;
}
