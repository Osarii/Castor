import { puedeAnimar } from './curvas';
import { cancelar, desde, duraciones, fotograma, fotogramas, llevar, type Movimiento } from './motor';

export function progreso(nodo: HTMLElement, avance: { valor: number; id: string; valores: Map<string, number>; entrada?: boolean }) {
  function actualizar({ valor, id, valores, entrada }: typeof avance) {
    const anterior = valores.get(id) ?? (entrada === false ? valor : 0);
    if (id !== avance.id || !nodo.style.transform) {
      cancelar(nodo);
      nodo.style.transform = `scaleX(${anterior})`;
    }
    avance = { valor, id, valores, entrada };
    valores.set(id, valor);
    if (anterior !== valor) llevar(nodo, { transform: `scaleX(${valor})` }, .6);
  }
  actualizar(avance);
  return { update: actualizar, destroy: () => cancelar(nodo) };
}

export function relleno(boton: HTMLButtonElement) {
  const barra = boton.querySelector<HTMLElement>('[data-relleno]');
  const textos = boton.querySelectorAll<HTMLElement>('[data-etiqueta-rodante]');
  if (!barra || textos.length !== 2) return;
  const [original, copia] = textos;
  const punteroFino = matchMedia('(any-hover: hover) and (any-pointer: fine)');
  let dentro = punteroFino.matches && boton.matches(':hover');
  let activo = false;
  function actualizar() {
    const siguiente = !boton.matches(':disabled,[aria-disabled="true"]') &&
      (dentro || boton.matches(':focus-visible'));
    if (siguiente === activo) return;
    activo = siguiente;
    const dur = activo ? duraciones.control : duraciones.pulso;
    llevar(barra!, { transform: `scaleX(${activo ? 1 : 0})` }, dur);
    llevar(original, { transform: `translateY(${activo ? -120 : 0}%)` }, dur);
    llevar(copia, { transform: `translateY(${activo ? 0 : 120}%)` }, dur);
  }
  const entrar = (e: PointerEvent) => { dentro = e.pointerType !== 'touch' && punteroFino.matches; actualizar(); };
  const salir = () => { dentro = false; actualizar(); };
  const cambios = new MutationObserver(actualizar);
  cambios.observe(boton, { attributes: true, attributeFilter: ['disabled', 'aria-disabled'] });
  boton.addEventListener('pointerenter', entrar);
  boton.addEventListener('pointerleave', salir);
  boton.addEventListener('focus', actualizar);
  boton.addEventListener('blur', actualizar);
  actualizar();
  return {
    destroy() {
      cambios.disconnect();
      boton.removeEventListener('pointerenter', entrar);
      boton.removeEventListener('pointerleave', salir);
      boton.removeEventListener('focus', actualizar);
      boton.removeEventListener('blur', actualizar);
      [barra, original, copia].forEach(cancelar);
    },
  };
}

export function geometriaOnda(rect: Pick<DOMRect, 'left' | 'top' | 'width' | 'height'>, e: Pick<MouseEvent, 'detail' | 'clientX' | 'clientY'> & { type?: string }) {
  const puntero = e.detail || e.type === 'pointerdown';
  const x = puntero ? e.clientX - rect.left : rect.width / 2;
  const y = puntero ? e.clientY - rect.top : rect.height / 2;
  const radio = Math.hypot(Math.max(x, rect.width - x), Math.max(y, rect.height - y));
  return { x, y, radio };
}

export function pulsacionPrimaria(raiz: Document) {
  const controles = ':is(button:is(.primario,.primaria-vista,.primary,.control-vista),summary.control-vista):not(:disabled,[aria-disabled="true"])';
  const filas = 'button:is([data-fila],.fila-vista,.fila-escritorio,.pulsar-fila,.tarjeta-nodo):not(:disabled,[aria-disabled="true"])';
  let retirar: (() => void) | undefined;
  function pulsar(e: PointerEvent) {
    const boton = e.target instanceof Element ? e.target.closest<HTMLElement>(controles) : null;
    if (!boton) {
      const fila = e.target instanceof Element ? e.target.closest<HTMLElement>(filas) : null;
      if (fila) desde(fila, { escala: .98 }, { dur: .16 });
      return;
    }
    retirar?.();
    if (!puedeAnimar(boton)) return;
    desde(boton, { escala: .97 }, { dur: duraciones.pulso });
    const { x, y, radio } = geometriaOnda(boton.getBoundingClientRect(), e);
    const onda = raiz.createElement('span');
    onda.className = 'onda-pulsacion';
    onda.setAttribute('aria-hidden', 'true');
    Object.assign(onda.style, {
      left: `${x - radio - boton.clientLeft}px`, top: `${y - radio - boton.clientTop}px`,
      width: `${radio * 2}px`, height: `${radio * 2}px`,
    });
    boton.classList.toggle('onda-referencia', getComputedStyle(boton).position === 'static');
    boton.classList.add('onda-activa');
    boton.append(onda);
    const movimiento = fotogramas(onda, [fotograma({ escala: 0, opacidad: .25 }), fotograma({ escala: 1, opacidad: 0 })], duraciones.control);
    const limpiar = retirar = () => {
      if (retirar !== limpiar) return;
      retirar = undefined;
      movimiento.matar();
      onda.remove();
      boton.classList.remove('onda-activa', 'onda-referencia');
    };
    void movimiento.terminado.then(limpiar);
  }
  const puntero = (e: PointerEvent) => { if (e.button === 0 && e.isPrimary) pulsar(e); };
  raiz.addEventListener('pointerdown', puntero, true);
  return () => {
    retirar?.();
    raiz.removeEventListener('pointerdown', puntero, true);
  };
}

export function rebotarConfirmacion(nodo: HTMLElement): Movimiento {
  cancelar(nodo);
  return fotogramas(nodo, [{ escala: 1 }, { escala: 1.2 }, { escala: .95 }, { escala: 1 }].map(vars => fotograma(vars)), duraciones.confirmar, 'back.out');
}
