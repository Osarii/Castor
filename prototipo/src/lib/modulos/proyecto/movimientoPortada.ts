import { a, bucleLineal, cancelar, desde, puedeAnimar } from '$lib/ui/movimiento';

export function entradaFasePortada(nodo: HTMLElement, estado: { abierta: boolean; animar: boolean; indice: number }) {
  return {
    update(siguiente: typeof estado) {
      const entrada = !estado.abierta && siguiente.abierta;
      estado = siguiente;
      if (entrada && estado.animar) desde(nodo, { y: -3, opacidad: 0 }, { dur: .18, retraso: estado.indice * .035, curva: 'power3.out' });
      if (!estado.abierta) cancelar(nodo);
    },
    destroy: () => cancelar(nodo),
  };
}

export function hoverFasePortada(nodo: HTMLElement) {
  const superficie = nodo.querySelector<HTMLElement>('.superficie-fase')!;
  const flecha = nodo.querySelector<HTMLElement>('.abrir-fase')!;
  function cambiar(activa: boolean) {
    a(superficie, { opacidad: activa ? 1 : 0, y: activa && puedeAnimar(nodo) ? -1 : 0 }, { dur: .14, curva: 'power3.out' });
    a(flecha, { opacidad: activa ? 1 : 0 }, { dur: .14, curva: 'power3.out' });
  }
  const entrar = (e: PointerEvent) => { if (e.pointerType !== 'touch') cambiar(true); };
  const salir = () => cambiar(false);
  nodo.addEventListener('pointerenter', entrar);
  nodo.addEventListener('pointerleave', salir);
  return { destroy() {
    nodo.removeEventListener('pointerenter', entrar);
    nodo.removeEventListener('pointerleave', salir);
    cancelar(superficie); cancelar(flecha);
  } };
}

export function pulsoFasePortada(nodo: HTMLElement, activo: boolean) {
  let bucle: Animation | undefined;
  function actualizar(siguiente: boolean) {
    activo = siguiente;
    bucle?.cancel();
    bucle = undefined;
    if (!activo || nodo.ownerDocument.hidden || !puedeAnimar(nodo)) return;
    // Un seno muestreado conserva velocidad cero en cada extremo del latido.
    bucle = bucleLineal(nodo, Array.from({ length: 25 }, (_, i) => ({
      offset: i / 24, opacity: .8 + .2 * Math.cos(i / 24 * Math.PI * 2),
    })), 1.8);
  }
  const visibilidad = () => actualizar(activo);
  nodo.ownerDocument.addEventListener('visibilitychange', visibilidad);
  actualizar(activo);
  return { update: actualizar, destroy() {
    bucle?.cancel();
    nodo.ownerDocument.removeEventListener('visibilitychange', visibilidad);
  } };
}

export function avancePortada(nodo: HTMLElement, estado: { abierta: boolean; valor: number; animar: boolean }) {
  const vertical = nodo.parentElement?.classList.contains('trayecto');
  function actualizar(siguiente: typeof estado) {
    const escala = vertical ? 'escalaY' : 'escalaX';
    a(nodo, { [escala]: siguiente.abierta ? siguiente.valor : 0 }, {
      dur: siguiente.abierta && siguiente.animar ? .45 : 0, curva: 'power3.out',
    });
    estado = siguiente;
  }
  actualizar(estado);
  return { update: actualizar, destroy: () => cancelar(nodo) };
}
