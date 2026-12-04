import { cubicOut } from 'svelte/easing';
import type { TransitionConfig } from 'svelte/transition';
import { movimientoReducido } from '$lib/estado/accesibilidad.svelte';

/** Los tokens pueden expresarse en ms o segundos; nunca se consulta estilo por cuadro. */
export function tiempoMovimiento(estilo: CSSStyleDeclaration, token = '--t-medio') {
  const valor = estilo.getPropertyValue(token).trim();
  return movimientoReducido() ? 0 : (parseFloat(valor) || 0) * (valor.endsWith('ms') ? 1 : 1000);
}

/** cubicOut equivale a --e-out; se mide el estilo solo al comenzar, nunca por cuadro. */
export function suave(elemento: Element, opciones: { soloOpacidad?: boolean; lista?: number } = {}) {
  let configuracion: TransitionConfig | undefined;
  // Las acciones conectan y abren el portal antes de medir su estilo y crear la animación.
  return () => {
    const estilo = getComputedStyle(elemento);
    if (!configuracion) {
      const transformacion = estilo.transform === 'none' ? '' : estilo.transform;
      const fondo = opciones.soloOpacidad || elemento.matches('.modal-fondo,.modal-telon,.hoja-fondo,.velo,.fondo,.scrim');
      configuracion = {
        css: (t: number) => fondo ? `opacity:${t}` : `opacity:${t};transform:${transformacion} translateY(${(1 - t) * 4}px) scale(${.98 + t * .02})`,
        easing: cubicOut,
      };
    }
    // shortcut: las listas largas cambian al instante; perfilar antes de animar más de ocho filas.
    configuracion.duration = elemento.closest?.('.ventana-escritorio.salida,.ventana-escritorio.minimizada') ||
      opciones.lista !== undefined && opciones.lista > 8 ? 0 : tiempoMovimiento(estilo);
    return configuracion;
  };
}

/** Mantiene el modal nativo durante la salida de Svelte, incluido Escape. */
export function modalNativo(nodo: HTMLDialogElement) {
  nodo.showModal();
  return { destroy() { nodo.close(); } };
}

/** Conserva details/summary nativos y su foco; solo retiene el contenido durante la salida. */
export function plegable(nodo: HTMLDetailsElement, opciones?: { popover?: boolean }) {
  let animaciones: Animation[] = [];
  let restaurar: (() => void)[] = [];
  let destino = nodo.open;
  let revision = 0;
  function cancelar() {
    revision++;
    animaciones.forEach(a => a.cancel()); animaciones = [];
    restaurar.forEach(f => f()); restaurar = [];
  }
  function sincronizar() {
    if (!animaciones.length) destino = nodo.open;
  }
  async function alternar(evento: MouseEvent) {
    const resumen = nodo.querySelector('summary');
    if (!(evento.target instanceof Element) || evento.target.closest('summary') !== resumen ||
      evento.target.closest('a,button,input,select,textarea') || evento.defaultPrevented) return;
    const hijos = Array.from(nodo.children).filter((h): h is HTMLElement => h instanceof HTMLElement && h !== resumen);
    const estilo = getComputedStyle(nodo);
    const duracion = tiempoMovimiento(estilo, '--t-rapido');
    const abrir = animaciones.length ? !destino : !nodo.open;
    // Lee el estado visual antes de cancelar para invertir desde el punto actual.
    const estados = hijos.map(h => getComputedStyle(h).opacity);
    cancelar(); destino = abrir;
    evento.preventDefault();
    if (!duracion || !hijos.length || hijos.length > 8 || !nodo.animate) { nodo.open = abrir; return; }
    const actual = revision;
    const estabaAbierto = nodo.open;
    const curva = estilo.getPropertyValue('--e-out').trim() || 'ease-out';
    nodo.open = true;
    if (!abrir && nodo.contains(document.activeElement) && document.activeElement !== resumen) resumen?.focus();
    try {
      for (const [i, hijo] of hijos.entries()) {
        const inert = hijo.inert;
        const opacidad = getComputedStyle(hijo).opacity;
        hijo.inert = !abrir || inert;
        restaurar.push(() => hijo.inert = inert);
        animaciones.push(hijo.animate([
          { opacity: estabaAbierto ? estados[i] : '0' }, { opacity: abrir ? opacidad : '0' },
        ], { duration: duracion, easing: curva, fill: 'both' }));
      }
    } catch {
      cancelar();
      nodo.open = abrir;
      return;
    }
    await Promise.all(animaciones.map(a => a.finished.catch(() => {})));
    if (actual !== revision) return;
    nodo.open = abrir;
    cancelar();
  }
  function cerrar() {
    cancelar();
    destino = false;
    nodo.open = false;
  }
  function pulsarFuera(evento: PointerEvent) {
    if (nodo.open && !evento.composedPath().includes(nodo)) cerrar();
  }
  function perderFoco(evento: FocusEvent) {
    if (nodo.open && evento.relatedTarget instanceof Node && !nodo.contains(evento.relatedTarget)) cerrar();
  }
  function escapar(evento: KeyboardEvent) {
    if (evento.key !== 'Escape' || !nodo.open) return;
    evento.preventDefault();
    evento.stopPropagation();
    nodo.querySelector('summary')?.focus();
    cerrar();
  }
  nodo.addEventListener('click', alternar);
  nodo.addEventListener('toggle', sincronizar);
  if (opciones?.popover) {
    window.addEventListener('pointerdown', pulsarFuera, true);
    nodo.addEventListener('focusout', perderFoco);
    nodo.addEventListener('keydown', escapar);
  }
  return { destroy() {
    cancelar();
    nodo.removeEventListener('click', alternar);
    nodo.removeEventListener('toggle', sincronizar);
    if (opciones?.popover) {
      window.removeEventListener('pointerdown', pulsarFuera, true);
      nodo.removeEventListener('focusout', perderFoco);
      nodo.removeEventListener('keydown', escapar);
    }
  } };
}
