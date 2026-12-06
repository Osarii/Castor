import { a, cancelar, desdeRelativo, duraciones, elementos, fotogramas, grupo, type Objetivo, type Opciones } from './motor';
import { movimientoReducido } from '$lib/estado/accesibilidad.svelte';

export type Rect = Pick<DOMRectReadOnly, 'left' | 'top' | 'width' | 'height'>;

export function diferencia(primero: Rect, ultimo: Rect, pivote = 0) {
  if (!primero.width || !primero.height || !ultimo.width || !ultimo.height) return;
  return {
    x: primero.left - ultimo.left + (primero.width - ultimo.width) * pivote,
    y: primero.top - ultimo.top + (primero.height - ultimo.height) * pivote,
    escalaX: primero.width / ultimo.width,
    escalaY: primero.height / ultimo.height,
  };
}

export function desdeRectangulo(el: HTMLElement, primero: Rect | undefined, opciones: Opciones = {}, opacidad?: number) {
  const delta = primero && diferencia(primero, el.getBoundingClientRect());
  return desdeRelativo(el, delta ? { ...delta, opacidad } : { escala: .96, opacidad: opacidad ?? 0 }, {
    dur: duraciones.momento, ...opciones, origen: delta ? '0 0' : undefined,
  });
}

export function haciaRectangulo(el: HTMLElement, destino: Rect | undefined, opciones: Opciones = {}) {
  const base = { left: el.offsetLeft, top: el.offsetTop, width: el.offsetWidth, height: el.offsetHeight };
  const marco = el.offsetParent?.getBoundingClientRect();
  if (marco) { base.left += marco.left; base.top += marco.top; }
  const delta = destino && diferencia(destino, base);
  return a(el, { ...(delta ?? { escala: .97 }), opacidad: 0 }, { dur: duraciones.salida, curva: 'power2.in', ...opciones, origen: delta ? '0 0' : undefined });
}

export function flip(objetivo: Objetivo, cambiar: () => void | Promise<void>, opciones: Opciones & { soloTrasladar?: boolean; eje?: 'y' } = {}) {
  const { soloTrasladar, eje, ...ajustes } = opciones;
  const lista = elementos(objetivo);
  if (movimientoReducido()) {
    lista.forEach(cancelar);
    return { terminado: Promise.resolve(cambiar()), matar() {} };
  }
  const antes = lista.map(el => el.getBoundingClientRect());
  lista.forEach(cancelar);
  const animar = () => {
    const ultimos = lista.map(el => el.isConnected ? el.getBoundingClientRect() : undefined);
    return grupo(lista.flatMap((el, i) => {
      const ultimo = ultimos[i];
      if (!ultimo) return [];
      if (eje === 'y') {
        const y = antes[i].top - ultimo.top;
        return y ? [fotogramas(el, [{ transform: `translateY(${y}px)` }, { transform: 'translateY(0)' }],
          ajustes.dur ?? duraciones.control, ajustes.curva ?? 'resorte')] : [];
      }
      const delta = diferencia(antes[i], ultimo);
      if (delta && soloTrasladar) { delta.escalaX = 1; delta.escalaY = 1; }
      if (!delta || (!delta.x && !delta.y && delta.escalaX === 1 && delta.escalaY === 1)) return [];
      return [desdeRelativo(el, delta, { dur: duraciones.control, curva: 'resorte', ...ajustes, origen: soloTrasladar ? undefined : '0 0' })];
    }));
  };
  const cambio = cambiar();
  if (!cambio) return animar();
  let movimiento: ReturnType<typeof animar> | undefined, cancelada = false;
  return {
    terminado: cambio.then(() => { if (!cancelada) return (movimiento = animar()).terminado; }),
    matar() { cancelada = true; movimiento?.matar(); },
  };
}
