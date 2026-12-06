import { movimientoReducido } from '$lib/estado/accesibilidad.svelte';
import { ms } from './curvas';
import { cifraEnMomento, tiemposMomento } from './movimientoModelo';

const formato = new Intl.NumberFormat('es-CR');

/** Las cifras requieren texto. La entrada visual del grupo sigue en el compositor. */
export function contar(nodo: HTMLElement, { valor, entrada }: { valor: number; entrada: boolean }) {
  const inicio = performance.now();
  let cuadro = 0;
  const mostrar = (cifra: number) => { nodo.textContent = formato.format(cifra); };
  const actualizar = (ahora: number) => {
    const progreso = (ahora - inicio - ms(tiemposMomento.contenido.inicio)) / ms(tiemposMomento.contenido.dur);
    if (progreso >= 1 || movimientoReducido()) mostrar(valor);
    else {
      mostrar(cifraEnMomento(valor, progreso));
      cuadro = requestAnimationFrame(actualizar);
    }
  };
  if (movimientoReducido() || !entrada) mostrar(valor);
  else actualizar(inicio);
  return {
    update(siguiente: { valor: number; entrada: boolean }) {
      if (siguiente.valor === valor && siguiente.entrada === entrada) return;
      cancelAnimationFrame(cuadro); valor = siguiente.valor; entrada = siguiente.entrada; mostrar(valor);
    },
    destroy() { cancelAnimationFrame(cuadro); },
  };
}
