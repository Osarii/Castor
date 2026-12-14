import { a, bucleLineal, cancelar, desde, puedeAnimar } from '$lib/ui/movimiento';

export function entradaFasePortada(nodo: HTMLElement, estado: { abierta: boolean; animar: boolean; indice: number }) {
  return {
    update(siguiente: typeof estado) {
      const entrada = !estado.abierta && siguiente.abierta;
      estado = siguiente;
      if (entrada && estado.animar) {
        desde(nodo, { y: -6, escala: .985, opacidad: 0 }, { dur: .28, retraso: estado.indice * .035, curva: 'power4.out' });
      }
      if (!estado.abierta) cancelar(nodo);
    },
    destroy: () => cancelar(nodo),
  };
}

export function hoverFasePortada(nodo: HTMLElement) {
  const superficie = nodo.querySelector<HTMLElement>('.superficie-fase')!;
  const flecha = nodo.querySelector<HTMLElement>('.abrir-fase')!;
  function cambiar(activa: boolean) {
    const animado = puedeAnimar(nodo);
    a(superficie, { opacidad: activa ? 1 : 0, y: activa && animado ? -1 : 0 }, { dur: .2, curva: 'power4.out' });
    if (activa && animado) {
      desde(flecha, { x: -4 }, { dur: .2, curva: 'power4.out' });
      a(flecha, { opacidad: 1 }, { dur: .2, curva: 'power4.out' });
    } else {
      a(flecha, { opacidad: activa ? 1 : 0 }, { dur: .2, curva: 'power4.out' });
    }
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
    // Un seno muestreado conserva velocidad cero en cada extremo del latido de opacidad y escala.
    bucle = bucleLineal(nodo, Array.from({ length: 25 }, (_, i) => {
      const onda = Math.cos(i / 24 * Math.PI * 2);
      return {
        offset: i / 24,
        opacity: Number((.8 + .2 * onda).toFixed(3)),
        transform: `scale(${(1 + .05 * onda).toFixed(3)})`,
      };
    }), 1.9);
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
      dur: siguiente.abierta && siguiente.animar ? .62 : 0, curva: 'power4.out',
    });
    estado = siguiente;
  }
  actualizar(estado);
  return { update: actualizar, destroy: () => cancelar(nodo) };
}
