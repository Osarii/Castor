// Cálculo puro de nodos, aristas y encuadre del lienzo (sin estado ni DOM: fácil de probar).
import type { Node } from '@xyflow/svelte';
import type { Proyecto } from '$lib/tipos';

export const ANCHO_PROYECTO = 300;
/** Margen del encuadre: a la izquierda deja sitio a la barra flotante. */
export const MARGEN = { left: '290px', right: '70px', top: '80px', bottom: '96px' } as const;

export const idTarjeta = (proyecto: string) => 'pc-' + proyecto;
export const proyectoDeTarjeta = (id: string) => id.slice(3);

/** Una tarjeta por proyecto; sus detalles se ven al abrirlo en su propio lienzo (VistaProyecto). */
export function construir(lista: Proyecto[], nuevos: Set<string>): Node[] {
  return lista.map((p) => ({
    id: idTarjeta(p.id), type: 'proyecto', position: { x: p.x, y: p.y },
    data: { p }, class: nuevos.has(p.id) ? 'entra' : '',
  }));
}

/** Rectángulo a encuadrar: todas las tarjetas. */
export function limites(lista: Proyecto[]) {
  const xs = lista.map((x) => x.x), ys = lista.map((x) => x.y);
  const x0 = Math.min(...xs), y0 = Math.min(...ys) - 50;
  return { x: x0, y: y0, width: Math.max(...xs) + ANCHO_PROYECTO - x0, height: Math.max(...ys) + 50 - y0 };
}
