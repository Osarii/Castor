import { cubicOut } from 'svelte/easing';
import { slide } from 'svelte/transition';
import { movimientoReducido } from '$lib/estado/accesibilidad.svelte';

/** Anima también el espacio que ocupa; Svelte revierte desde el progreso actual. */
export function desplegar(elemento: Element) {
  return slide(elemento, {
    duration: movimientoReducido() ? 0 : parseFloat(getComputedStyle(elemento).getPropertyValue('--t-acordeon')),
    easing: cubicOut,
  });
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
