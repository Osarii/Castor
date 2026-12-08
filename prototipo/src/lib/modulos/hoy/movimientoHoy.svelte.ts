import { tick, untrack } from 'svelte';
import { movimientoReducido } from '$lib/estado/accesibilidad.svelte';
import { desde, fotogramas } from '$lib/ui/movimiento';
import { claveFilaHoy, trasladosDeHoy, type FilaHoy } from './colaHoyModelo';

export function observarFilasHoy(
  leer: () => { filas: FilaHoy[]; estados: ReadonlyMap<string, ReadonlyMap<string, string>> },
  contenedor: () => HTMLElement | undefined,
) {
  type Posicion = { fila: FilaHoy; y: number };
  let anteriores: FilaHoy[] = [];
  let pendientes = new Map<string, Posicion>();

  $effect.pre(() => {
    const { filas, estados } = leer();
    const quieto = movimientoReducido();
    const previas = anteriores;
    anteriores = filas;

    return untrack(() => {
      const cuerpo = contenedor();
      if (!cuerpo?.isConnected) return;
      const claves = new Set(filas.map(claveFilaHoy));
      const nodos = () => new Map([...cuerpo.querySelectorAll<HTMLElement>('[data-clave-hoy]')]
        .map(fila => [fila.dataset.claveHoy!, fila]));
      const activos = nodos();
      const enfocada = previas.find(fila => {
        const clave = claveFilaHoy(fila);
        return !claves.has(clave) && activos.get(clave)?.contains(document.activeElement);
      });
      const foco = document.activeElement;
      if (quieto) pendientes.clear();
      const origenes = new Map(pendientes);
      const borde = cuerpo.getBoundingClientRect();
      if (!quieto) for (const fila of previas) {
        const clave = claveFilaHoy(fila);
        if (fila.grupo !== 'curso' || claves.has(clave)) continue;
        const rect = activos.get(clave)?.getBoundingClientRect();
        if (rect && rect.bottom > borde.top && rect.top < borde.bottom) {
          origenes.set(clave, { fila, y: rect.top - borde.top + cuerpo.scrollTop });
        }
      }
      const { movidas, esperandoFecha } = trasladosDeHoy([...origenes.values()].map(p => p.fila), filas, estados);
      pendientes = new Map(esperandoFecha.map(fila => [claveFilaHoy(fila), origenes.get(claveFilaHoy(fila))!]));
      if (!movidas.size && !enfocada) return;

      let vigente = true;
      void tick().then(() => {
        if (!vigente || !cuerpo.isConnected) return;
        const actuales = nodos();
        if (enfocada && !foco?.isConnected && document.activeElement === document.body) {
          const destino = filas.find(fila => movidas.get(claveFilaHoy(fila)) === enfocada)
            ?? filas.find(fila => fila.tarea === enfocada.tarea);
          const boton = destino && actuales.get(claveFilaHoy(destino))?.querySelector<HTMLButtonElement>('button[data-fila]');
          (boton || cuerpo).focus({ preventScroll: true });
        }
        for (const [destino, origen] of movidas) {
          const nodo = actuales.get(destino);
          const posicion = origenes.get(claveFilaHoy(origen));
          if (!nodo || !posicion) continue;
          const cuerpoY = cuerpo.getBoundingClientRect().top;
          const y = posicion.y - (nodo.getBoundingClientRect().top - cuerpoY + cuerpo.scrollTop);
          if (y) desde(nodo, { y }, { dur: .14, curva: 'power2.out' });
          const destello = nodo.querySelector<HTMLElement>('[data-destello-hoy]');
          if (destello) fotogramas(destello, [{ opacity: 1 }, { opacity: 0 }], .25);
        }
      });
      return () => { vigente = false; };
    });
  });
}
