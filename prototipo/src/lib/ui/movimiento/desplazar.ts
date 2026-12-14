import { movimientoReducido } from '$lib/estado/accesibilidad.svelte';
import { porCuadro } from './cuadro';
import { armazonQuieto, ms, type NombreCurva } from './curvas';
import { calcularDestinoVisible, esRuedaDiscreta, pasoDesplazamiento } from './desplazarModelo';

export { calcularDestinoVisible, esRuedaDiscreta, pasoDesplazamiento } from './desplazarModelo';

export type OpcionesDesplazar = {
  top?: number;
  left?: number;
  dur?: number;
  curva?: NombreCurva;
};

export type OpcionesDesplazarHacia = {
  bloque?: 'start' | 'center' | 'nearest';
  margen?: number;
  dur?: number;
  curva?: NombreCurva;
};

const activos = new WeakMap<HTMLElement, () => void>();

function cancelarDesplazamiento(contenedor: HTMLElement) {
  activos.get(contenedor)?.();
}

function buscarContenedorDesplazable(elemento: HTMLElement): HTMLElement | null {
  let actual = elemento.parentElement;
  while (actual) {
    if (typeof getComputedStyle === 'function') {
      const { overflowY } = getComputedStyle(actual);
      if ((overflowY === 'auto' || overflowY === 'scroll' || overflowY === 'overlay')
        && actual.scrollHeight > actual.clientHeight + 1) {
        return actual;
      }
    }
    actual = actual.parentElement;
  }
  return null;
}

/** Desplaza suavemente un contenedor con el reloj compartido del motor. Interrumpible al instante. */
export function desplazarA(contenedor: HTMLElement, opciones: OpcionesDesplazar) {
  cancelarDesplazamiento(contenedor);
  const maxTop = Math.max(0, contenedor.scrollHeight - contenedor.clientHeight);
  const maxLeft = Math.max(0, contenedor.scrollWidth - contenedor.clientWidth);
  const origenTop = contenedor.scrollTop;
  const origenLeft = contenedor.scrollLeft;
  const destinoTop = opciones.top === undefined ? origenTop : Math.max(0, Math.min(maxTop, opciones.top));
  const destinoLeft = opciones.left === undefined ? origenLeft : Math.max(0, Math.min(maxLeft, opciones.left));
  const dur = opciones.dur ?? .36;
  const curva = opciones.curva ?? 'power4.out';

  if (Math.abs(destinoTop - origenTop) < 1 && Math.abs(destinoLeft - origenLeft) < 1) return () => {};
  if (movimientoReducido() || armazonQuieto(contenedor) || dur <= 0) {
    contenedor.scrollTop = destinoTop;
    contenedor.scrollLeft = destinoLeft;
    return () => {};
  }

  let inicio = 0;
  let vigente = true;
  const totalMs = ms(dur);
  const limpiar = () => {
    if (!vigente) return;
    vigente = false;
    cuadro.cancelar();
    contenedor.removeEventListener('wheel', limpiar);
    contenedor.removeEventListener('pointerdown', limpiar);
    contenedor.removeEventListener('touchstart', limpiar);
    if (activos.get(contenedor) === limpiar) activos.delete(contenedor);
  };
  const cuadro = porCuadro(ahora => {
    if (!vigente || !contenedor.isConnected || contenedor.ownerDocument.hidden) { limpiar(); return; }
    inicio ||= ahora;
    const fraccion = Math.min(1, (ahora - inicio) / totalMs);
    contenedor.scrollTop = pasoDesplazamiento(origenTop, destinoTop, fraccion, curva);
    contenedor.scrollLeft = pasoDesplazamiento(origenLeft, destinoLeft, fraccion, curva);
    if (fraccion < 1) cuadro.pedir();
    else limpiar();
  });

  activos.set(contenedor, limpiar);
  contenedor.addEventListener('wheel', limpiar, { passive: true });
  contenedor.addEventListener('pointerdown', limpiar, { passive: true });
  contenedor.addEventListener('touchstart', limpiar, { passive: true });
  cuadro.pedir();
  return limpiar;
}

/** Lleva un elemento a la vista dentro de su contenedor desplazable usando la curva del motor. */
export function desplazarHacia(elemento: HTMLElement | null | undefined, opciones: OpcionesDesplazarHacia = {}) {
  if (!elemento?.isConnected) return () => {};
  const contenedor = buscarContenedorDesplazable(elemento);
  if (!contenedor) {
    elemento.scrollIntoView?.({ block: opciones.bloque ?? 'nearest' });
    return () => {};
  }
  const rectContenedor = contenedor.getBoundingClientRect();
  const rectElemento = elemento.getBoundingClientRect();
  const destino = calcularDestinoVisible(
    {
      scrollTop: contenedor.scrollTop,
      clientHeight: contenedor.clientHeight,
      scrollHeight: contenedor.scrollHeight,
      top: rectContenedor.top,
    },
    { top: rectElemento.top, height: rectElemento.height },
    opciones.bloque ?? 'nearest',
    opciones.margen ?? 12,
  );
  return desplazarA(contenedor, { top: destino, dur: opciones.dur ?? .34, curva: opciones.curva ?? 'power4.out' });
}

function puedeDesplazarEnDireccion(elemento: HTMLElement, deltaY: number) {
  if (deltaY < 0) return elemento.scrollTop > .5;
  if (deltaY > 0) return elemento.scrollTop + elemento.clientHeight < elemento.scrollHeight - .5;
  return false;
}

function buscarDesplazableEn(origen: EventTarget | null, limite: HTMLElement, deltaY: number): HTMLElement | null {
  let actual = origen instanceof Element ? origen : null;
  while (actual) {
    if (actual instanceof HTMLElement) {
      if (actual.matches('.terminal-panel, .internet .pagina, iframe, [data-scroll-nativo]')) return null;
      if (actual !== limite && actual.hasAttribute('data-scroll-suave')) return null;
      if (typeof getComputedStyle === 'function') {
        const { overflowY, overscrollBehaviorY } = getComputedStyle(actual);
        if ((overflowY === 'auto' || overflowY === 'scroll' || overflowY === 'overlay')
          && actual.scrollHeight > actual.clientHeight + 1) {
          if (actual === limite || puedeDesplazarEnDireccion(actual, deltaY)) return actual;
          if (overscrollBehaviorY === 'contain' || overscrollBehaviorY === 'none') return null;
        }
      }
    }
    if (actual === limite) break;
    actual = actual.parentElement;
  }
  return null;
}

/**
 * Acción Svelte para suavizar saltos discretos de rueda de ratón en contenedores principales
 * sin interferir con la inercia nativa del trackpad ni con el teclado.
 */
export function scrollSuave(contenedor: HTMLElement, opciones?: { delegar?: boolean }) {
  const delegar = opciones?.delegar === true;
  if (!delegar) contenedor.dataset.scrollSuave = '';
  let blanco: HTMLElement = contenedor;
  let objetivo = contenedor.scrollTop;
  let activo = false;
  let ultimoMs = 0;

  const detener = () => {
    activo = false;
    cuadro.cancelar();
  };

  const cuadro = porCuadro(ahora => {
    if (!activo || !blanco.isConnected || blanco.ownerDocument.hidden) { detener(); return; }
    const dt = ultimoMs ? Math.min(48, Math.max(4, ahora - ultimoMs)) : 16.67;
    ultimoMs = ahora;
    const actual = blanco.scrollTop;
    const diferencia = objetivo - actual;
    if (Math.abs(diferencia) < .5) {
      blanco.scrollTop = objetivo;
      detener();
      return;
    }
    // Amortiguamiento exponencial independiente de la tasa de refresco (60/120 Hz).
    const factor = 1 - Math.exp(-0.0115 * dt);
    blanco.scrollTop = actual + diferencia * factor;
    cuadro.pedir();
  });

  function alGirar(evento: WheelEvent) {
    if (evento.defaultPrevented) return;
    if (movimientoReducido() || armazonQuieto(contenedor) || !esRuedaDiscreta(evento)) {
      detener();
      return;
    }
    const destino = delegar ? buscarDesplazableEn(evento.target, contenedor, evento.deltaY) : contenedor;
    if (!destino) return;
    const max = Math.max(0, destino.scrollHeight - destino.clientHeight);
    if (max <= 0) return;
    const paso = evento.deltaMode === 1 ? evento.deltaY * 32 : evento.deltaMode === 2 ? evento.deltaY * destino.clientHeight * .85 : evento.deltaY;
    if (destino !== blanco) {
      detener();
      blanco = destino;
    }
    const base = activo ? objetivo : blanco.scrollTop;
    const siguiente = Math.max(0, Math.min(max, base + paso));
    if (Math.abs(siguiente - base) < .5) return;
    evento.preventDefault();
    cancelarDesplazamiento(blanco);
    objetivo = siguiente;
    if (!activo) {
      activo = true;
      ultimoMs = 0;
      cuadro.pedir();
    }
  }

  contenedor.addEventListener('wheel', alGirar, { passive: false });
  contenedor.addEventListener('pointerdown', detener, { passive: true });
  contenedor.addEventListener('touchstart', detener, { passive: true });
  return {
    destroy() {
      detener();
      cancelarDesplazamiento(blanco);
      if (!delegar) delete contenedor.dataset.scrollSuave;
      contenedor.removeEventListener('wheel', alGirar);
      contenedor.removeEventListener('pointerdown', detener);
      contenedor.removeEventListener('touchstart', detener);
    },
  };
}
