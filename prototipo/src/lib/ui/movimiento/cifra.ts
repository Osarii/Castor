import { movimientoReducido } from '$lib/estado/accesibilidad.svelte';
import { armazonQuieto, ms } from './curvas';
import { cifraEnMomento, tiemposMomento } from './movimientoModelo';

const formato = new Intl.NumberFormat('es-CR');

/** Las cifras requieren texto. La entrada visual del grupo sigue en el compositor. */
export function contar(nodo: HTMLElement, { valor, entrada, cambios }: { valor: number; entrada: boolean; cambios?: boolean }) {
  const quieta = () => movimientoReducido() || armazonQuieto(nodo);
  let cuadro = 0;
  let mostrada = 0;
  const mostrar = (cifra: number) => { mostrada = cifra; nodo.textContent = formato.format(cifra); };
  const animar = (origen: number, retraso: number, duracion: number) => {
    const inicio = performance.now() + ms(retraso);
    const actualizar = (ahora: number) => {
      const progreso = (ahora - inicio) / ms(duracion);
      if (progreso >= 1 || quieta()) mostrar(valor);
      else {
        mostrar(origen + cifraEnMomento(valor - origen, progreso));
        cuadro = requestAnimationFrame(actualizar);
      }
    };
    actualizar(performance.now());
  };
  if (quieta() || !entrada) mostrar(valor);
  else animar(0, tiemposMomento.contenido.inicio, tiemposMomento.contenido.dur);
  return {
    update(siguiente: { valor: number; entrada: boolean }) {
      if (siguiente.valor === valor && siguiente.entrada === entrada) return;
      cancelAnimationFrame(cuadro);
      valor = siguiente.valor; entrada = siguiente.entrada;
      if (cambios && !quieta()) animar(mostrada, 0, .14);
      else mostrar(valor);
    },
    destroy() { cancelAnimationFrame(cuadro); },
  };
}
