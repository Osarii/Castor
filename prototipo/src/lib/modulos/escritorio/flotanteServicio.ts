import { tick } from 'svelte';

/** La geometría se actualiza por cambios de la cápsula, nunca al alternar el acordeón. */
export function seguirCapsula(ancla: HTMLElement, capa: HTMLElement) {
  const capsula = ancla.parentElement!;
  const barra = ancla.closest('.barra-escritorio')!;
  const medir = () => {
    const rect = capsula.getBoundingClientRect();
    const ancho = Math.min(rect.width, Math.max(0, innerWidth - 16));
    const fondo = Math.max(8, innerHeight - rect.top + 6);
    Object.assign(capa.style, {
      left: `${Math.max(8, Math.min(rect.left, innerWidth - ancho - 8))}px`,
      bottom: `${fondo}px`, width: `${ancho}px`,
      maxHeight: `max(0px, calc(100dvh - ${fondo + 8}px - var(--borde-barra-superior,72px)))`,
    });
  };
  medir();
  capa.showPopover?.();
  const observer = new ResizeObserver(medir);
  observer.observe(barra); observer.observe(capsula);
  const scroll = (e: Event) => { if (e.target instanceof Element && e.target.contains(ancla)) medir(); };
  window.addEventListener('resize', medir);
  window.addEventListener('scroll', scroll, true);
  return () => {
    observer.disconnect();
    window.removeEventListener('resize', medir);
    window.removeEventListener('scroll', scroll, true);
  };
}

export function entrarFlotante(e: KeyboardEvent, abierta: boolean, id: string) {
  if (!abierta || !['ArrowUp', 'ArrowDown'].includes(e.key)) return;
  e.preventDefault();
  document.getElementById(id)?.querySelector<HTMLElement>('button:not(:disabled)')?.focus({ preventScroll: true });
}
/** Mantiene oculta la webview hasta acabar la salida; tolera inversión y ausencia de transición. */
export function esperarSalida(capa: HTMLElement, terminar: () => void) {
  let vigente = true;
  void tick().then(async () => {
    if (!vigente) return;
    await Promise.allSettled(capa.getAnimations().map(a => a.finished));
    if (vigente) terminar();
  });
  return () => { vigente = false; };
}

