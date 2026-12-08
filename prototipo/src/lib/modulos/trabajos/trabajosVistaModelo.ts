import type { ModoAgrupacion } from '$lib/estado/trabajos.svelte';
import type { Trabajo } from '$lib/tipos';
import type { EstadoHaz } from '$lib/ui/hazBordeModelo';

export function estadoVisualTrabajo(trabajo: Pick<Trabajo, 'estado' | 'estadoDb' | 'esperandoFde' | 'reparacionesUsadas'>): EstadoHaz {
  if (trabajo.estado === 'cerrado' || trabajo.estadoDb === 'terminado') return 'terminado';
  if (trabajo.estado === 'pausado' && (trabajo.reparacionesUsadas ?? 0) >= 3) return 'error';
  if (trabajo.esperandoFde || trabajo.estado === 'pausado') return 'necesita';
  return trabajo.estado === 'en_curso' ? 'curso' : 'inactivo';
}

export function agruparTrabajos<T extends { sector: string; fijado?: boolean }>(lista: readonly T[], modo: ModoAgrupacion) {
  if (modo === 'ninguno') return [{ titulo: 'Todos los trabajos', items: lista }];
  if (modo === 'estado') return [
    { titulo: 'Fijados', items: lista.filter(t => t.fijado) },
    { titulo: 'Trabajos', items: lista.filter(t => !t.fijado) },
  ].filter(grupo => grupo.items.length);
  const mapa = new Map<string, T[]>();
  for (const trabajo of lista) {
    const grupo = mapa.get(trabajo.sector);
    if (grupo) grupo.push(trabajo);
    else mapa.set(trabajo.sector, [trabajo]);
  }
  return [...mapa].map(([titulo, items]) => ({ titulo, items }));
}
