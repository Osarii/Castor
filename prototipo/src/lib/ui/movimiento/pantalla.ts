import { movimientoReducido } from '$lib/estado/accesibilidad.svelte';
import { desde, type Movimiento } from './motor';

/**
 * Entrada de una pantalla de asistente, desde el lado hacia el que se navega.
 * `visible` es el paso actual y `numero` el que muestra este nodo: si coinciden, entra.
 */
export function pantalla(nodo: HTMLElement, estado: { numero: number; visible: number }) {
  let { visible } = estado;
  let movimiento: Movimiento | undefined;
  return {
    update(siguiente: typeof estado) {
      if (siguiente.visible === visible) return;
      const sentido = siguiente.visible > visible ? 1 : -1;
      visible = siguiente.visible;
      movimiento?.matar();
      if (siguiente.numero !== visible) return;
      if (nodo.parentElement) nodo.parentElement.scrollTop = 0;
      movimiento = desde(nodo, movimientoReducido() ? { opacidad: 0 } : { x: 18 * sentido, opacidad: 0 },
        { dur: .22, fundirReducido: true });
    },
    destroy() { movimiento?.matar(); },
  };
}
