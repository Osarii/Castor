import { cubicOut } from 'svelte/easing';
import { movimientoReducido } from '$lib/estado/accesibilidad.svelte';

/** El layout cambia al montar/desmontar; el plegado visual no vuelve a medirlo. */
export function desplegar(elemento: HTMLElement) {
  const grupo = elemento.parentElement!.parentElement!;
  const cabecera = grupo.querySelector<HTMLElement>('.plegar-barra')!;
  const superficie = grupo.querySelector<HTMLElement>('.superficie-plegado')!;
  const alto = elemento.offsetHeight;
  const total = grupo.offsetHeight;
  // Evitar que la transición de hover persiga cada posición del plegado.
  cabecera.style.transition = 'none';
  return {
    duration: movimientoReducido() ? 0 : parseFloat(getComputedStyle(elemento).getPropertyValue('--t-acordeon')),
    easing: cubicOut,
    css: (t: number) => `opacity:${t};transform:scaleY(${t});transform-origin:bottom`,
    // Svelte entrega el mismo progreso al invertir; solo dos escrituras, sin lecturas por cuadro.
    tick: (t: number) => {
      cabecera.style.transform = t === 1 ? '' : `translateY(${alto * (1 - t)}px)`;
      superficie.style.transform = t === 1 ? '' : `scaleY(${total ? (total - alto * (1 - t)) / total : 1})`;
    },
  };
}

export function terminarDespliegue(elemento: HTMLElement) {
  const grupo = elemento.parentElement!.parentElement!;
  grupo.querySelector<HTMLElement>('.plegar-barra')!.style.transition = '';
  for (const selector of ['.plegar-barra', '.superficie-plegado']) {
    grupo.querySelector<HTMLElement>(selector)!.style.transform = '';
  }
}

/** cubicOut equivale a --e-out; se mide el estilo solo al comenzar, nunca por cuadro. */
export function suave(elemento: Element) {
  const estilo = getComputedStyle(elemento);
  const transformacion = estilo.transform === 'none' ? '' : estilo.transform;
  const fondo = elemento.matches('.modal-fondo,.modal-telon');
  return {
    duration: movimientoReducido() ? 0 : parseFloat(estilo.getPropertyValue('--t-medio')),
    css: (t: number) => fondo ? `opacity:${t}` : `opacity:${t};transform:${transformacion} translateY(${(1 - t) * 4}px) scale(${.98 + t * .02})`,
    easing: cubicOut,
  };
}
