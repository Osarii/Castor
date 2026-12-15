import { MediaQuery } from 'svelte/reactivity';
import { movimientoReducido } from '$lib/estado/accesibilidad.svelte';
import { giroContinuo } from './motor';

/** Acción para trazos SVG: el motor rota y la visibilidad gobierna la pausa. */
export function girarIndicador(nodo: SVGElement, opciones: {
  segundos: number; inverso?: boolean; visible?: () => boolean;
}) {
  const reducido = new MediaQuery('(prefers-reduced-motion: reduce)');
  let enPantalla = $state(false);
  let ventanaVisible = $state(!document.hidden);
  const observador = new IntersectionObserver(([entrada]) => { enPantalla = entrada.isIntersecting; });
  observador.observe(nodo.ownerSVGElement ?? nodo);
  const leer = () => { ventanaVisible = !document.hidden; };
  document.addEventListener('visibilitychange', leer);
  let giro = $state.raw<Animation>();

  $effect(() => {
    if (reducido.current || movimientoReducido()) return;
    const animacion = giroContinuo(nodo, opciones.segundos, opciones.inverso ?? false, 0);
    giro = animacion;
    return () => { giro = undefined; animacion?.cancel(); };
  });
  $effect(() => {
    if (enPantalla && ventanaVisible && (opciones.visible?.() ?? true)) giro?.play();
    else giro?.pause();
  });

  return { destroy() {
    giro?.cancel();
    observador.disconnect();
    document.removeEventListener('visibilitychange', leer);
  } };
}
