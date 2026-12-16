import { porCuadro } from './cuadro';
import { cuadrosBrilloLinea, normalizarBrilloLinea, type OpcionesBrilloLinea } from './brilloLineaModelo';
import { funciones, ms, puedeAnimar } from './curvas';
import { bucleLineal, cancelar, desde, duraciones, fotograma, fotogramas, llevar, type Movimiento } from './motor';

export function progreso(nodo: HTMLElement, avance: { valor: number; id: string; valores: Map<string, number>; entrada?: boolean; duracion?: number }) {
  function actualizar({ valor, id, valores, entrada, duracion }: typeof avance) {
    const anterior = valores.get(id) ?? (entrada === false ? valor : 0);
    if (id !== avance.id || !nodo.style.transform) {
      cancelar(nodo);
      nodo.style.transform = `scaleX(${anterior})`;
    }
    avance = { valor, id, valores, entrada, duracion };
    valores.set(id, valor);
    if (anterior !== valor) llevar(nodo, { transform: `scaleX(${valor})` }, duracion ?? .68, 'power4.out');
  }
  actualizar(avance);
  return { update: actualizar, destroy: () => cancelar(nodo) };
}

/**
 * Barrido indeterminado estilo GSAP para barras de carga y progreso de fases activas.
 * Estira suavemente el haz al cruzar el centro y se pausa automáticamente cuando el documento queda oculto.
 */
export function barridoCarga(
  nodo: HTMLElement,
  opciones: { activo?: boolean; segundos?: number; recorrido?: number } = {},
) {
  let ciclo: Animation | undefined;
  let actual = { activo: opciones.activo ?? true, segundos: opciones.segundos ?? 1.55, recorrido: opciones.recorrido ?? 340 };

  const sincronizar = () => {
    if (!ciclo) return;
    if (nodo.ownerDocument.hidden) ciclo.pause();
    else ciclo.play();
  };

  function iniciar() {
    ciclo?.cancel();
    ciclo = undefined;
    if (!actual.activo || !puedeAnimar(nodo)) return;
    const fin = actual.recorrido;
    const pasos = 20;
    const cuadros = Array.from({ length: pasos + 1 }, (_, i) => {
      const t = i / pasos;
      // Curva en S suave con aceleración natural al entrar y desaceleración al salir.
      const e = t < .5 ? 2 * t * t : 1 - (-2 * t + 2) ** 2 / 2;
      const x = -110 + (fin + 110) * e;
      const estiramiento = .85 + .55 * Math.sin(Math.PI * t);
      const opacidad = Math.min(1, .35 + .65 * Math.sin(Math.PI * t) ** .65);
      return { offset: t, transform: `translateX(${x.toFixed(1)}%) scaleX(${estiramiento.toFixed(3)})`, opacity: Number(opacidad.toFixed(3)) };
    });
    ciclo = bucleLineal(nodo, cuadros, actual.segundos);
    sincronizar();
  }

  nodo.ownerDocument.addEventListener('visibilitychange', sincronizar);
  iniciar();
  return {
    update(siguiente: { activo?: boolean; segundos?: number; recorrido?: number } = {}) {
      const proximo = { activo: siguiente.activo ?? true, segundos: siguiente.segundos ?? 1.55, recorrido: siguiente.recorrido ?? 340 };
      if (proximo.activo === actual.activo && proximo.segundos === actual.segundos && proximo.recorrido === actual.recorrido) return;
      actual = proximo;
      iniciar();
    },
    destroy() {
      ciclo?.cancel();
      nodo.ownerDocument.removeEventListener('visibilitychange', sincronizar);
    },
  };
}

export function arcoCuota(nodo: HTMLElement, grados: number) {
  const giro = (valor: number) => `rotate(${valor}deg)`;
  nodo.style.transform = giro(grados);
  return {
    update(valor: number) {
      if (valor === grados) return;
      grados = valor;
      llevar(nodo, { transform: giro(valor) }, .16);
    },
    destroy: () => cancelar(nodo),
  };
}

/** Anima suavemente el `stroke-dashoffset` de un anillo SVG de progreso con el reloj compartido del motor. */
export function anilloProgreso(
  nodo: SVGGeometryElement,
  opciones: { porcentaje: number; circunferencia: number; duracion?: number },
) {
  let circunferencia = opciones.circunferencia;
  const limitar = (valor: number) => Math.max(0, Math.min(100, valor));
  let actual = limitar(opciones.porcentaje);
  let objetivo = actual;
  let origen = actual;
  let inicio = 0;
  let durMs = ms(opciones.duracion ?? .48);

  const aplicar = (valor: number) => {
    actual = valor;
    nodo.style.strokeDasharray = String(circunferencia);
    nodo.style.strokeDashoffset = String(circunferencia * (1 - valor / 100));
  };

  const cuadro = porCuadro(ahora => {
    if (!nodo.isConnected || nodo.ownerDocument.hidden || !puedeAnimar(nodo)) {
      aplicar(objetivo);
      return;
    }
    inicio ||= ahora;
    const fraccion = durMs > 0 ? Math.min(1, (ahora - inicio) / durMs) : 1;
    aplicar(origen + (objetivo - origen) * funciones['power4.out'](fraccion));
    if (fraccion < 1) cuadro.pedir();
  });

  if (puedeAnimar(nodo) && actual > 0) {
    origen = 0;
    aplicar(0);
    cuadro.pedir();
  } else {
    aplicar(actual);
  }

  return {
    update(siguiente: { porcentaje: number; circunferencia: number; duracion?: number }) {
      const nuevo = limitar(siguiente.porcentaje);
      circunferencia = siguiente.circunferencia;
      durMs = ms(siguiente.duracion ?? .48);
      if (Math.abs(nuevo - objetivo) < 0.01) {
        aplicar(actual);
        return;
      }
      cuadro.cancelar();
      objetivo = nuevo;
      if (!puedeAnimar(nodo)) {
        aplicar(objetivo);
        return;
      }
      origen = actual;
      inicio = 0;
      cuadro.pedir();
    },
    destroy() {
      cuadro.cancelar();
    },
  };
}

/** Jared (2026-12-08): los botones principales no se animan al pasar el mouse; el hover es un cambio de color inmediato en CSS. */
export function relleno(_boton: HTMLButtonElement) {
  return {};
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

export function superficieHover(nodo: HTMLElement) {
  const capa = nodo.ownerDocument.createElement('span');
  capa.className = 'superficie-hover';
  capa.setAttribute('aria-hidden', 'true');
  nodo.prepend(capa);
  const cambiar = (activo: boolean) => llevar(capa, { opacity: activo ? 1 : 0 }, .12);
  const entrar = (e: PointerEvent) => { if (e.pointerType !== 'touch') cambiar(true); };
  const salir = () => cambiar(false);
  nodo.addEventListener('pointerenter', entrar);
  nodo.addEventListener('pointerleave', salir);
  return { destroy() {
    cancelar(capa);
    capa.remove();
    nodo.removeEventListener('pointerenter', entrar);
    nodo.removeEventListener('pointerleave', salir);
  } };
}

export function superficieTarjeta(nodo: HTMLElement) {
  const capa = nodo.ownerDocument.createElement('span');
  capa.className = 'superficie-hover';
  capa.setAttribute('aria-hidden', 'true');
  nodo.prepend(capa);

  let activa: Element | undefined;
  let flecha: HTMLElement | null | undefined;
  function mostrar(boton?: Element) {
    if (boton === activa) return;
    if (flecha) llevar(flecha, { opacity: 0 }, .14, 'power2.out');
    activa = boton;
    flecha = boton?.querySelector<HTMLElement>('.flecha-tarjeta');
    if (flecha) llevar(flecha, { opacity: 1 }, .14, 'power2.out');
    llevar(capa, { opacity: boton ? 1 : 0 }, .14, 'power2.out');
  }
  function cambiar(e: PointerEvent) {
    if (e.pointerType === 'touch') return;
    const destino = e.type === 'pointerover' ? e.target : e.relatedTarget;
    const boton = destino instanceof Element && nodo.contains(destino) ? destino.closest('.abrir-tarjeta:not(:disabled)') : null;
    mostrar(boton ?? undefined);
  }
  nodo.addEventListener('pointerover', cambiar);
  nodo.addEventListener('pointerout', cambiar);
  return { destroy() {
    cancelar(capa);
    if (flecha) cancelar(flecha);
    capa.remove();
    nodo.removeEventListener('pointerover', cambiar);
    nodo.removeEventListener('pointerout', cambiar);
  } };
}

export function fundirSeleccion(nodo: HTMLElement, elegida: boolean) {
  let movimiento: Movimiento | undefined;
  return {
    update(siguiente: boolean) {
      if (siguiente === elegida) return;
      elegida = siguiente;
      movimiento?.matar();
      if (!nodo.ownerDocument.activeElement?.matches(':focus-visible')) {
        movimiento = desde(nodo, { opacidad: .85 }, { dur: .14, curva: 'power2.out' });
      }
    },
    destroy: () => movimiento?.matar(),
  };
}

/**
 * Brillo suave que recorre horizontalmente una línea de estado activa usando `bucleLineal`.
 * Solo anima `transform` y `opacity`, se pausa si el documento está oculto y respeta movimiento reducido.
 */
export function brilloLinea(
  nodo: HTMLElement,
  opciones: OpcionesBrilloLinea = {},
) {
  let ciclo: Animation | undefined;
  let actual = normalizarBrilloLinea(opciones);

  const sincronizar = () => {
    if (!ciclo) return;
    if (nodo.ownerDocument.hidden) ciclo.pause();
    else ciclo.play();
  };

  function iniciar() {
    ciclo?.cancel();
    ciclo = undefined;
    if (!actual.activo || !puedeAnimar(nodo)) {
      nodo.style.opacity = '0';
      return;
    }
    nodo.style.opacity = '';
    ciclo = bucleLineal(nodo, cuadrosBrilloLinea(), actual.segundos);
    sincronizar();
  }

  nodo.ownerDocument.addEventListener('visibilitychange', sincronizar);
  iniciar();
  return {
    update(siguiente: OpcionesBrilloLinea = {}) {
      const proximo = normalizarBrilloLinea(siguiente);
      if (proximo.activo === actual.activo && proximo.segundos === actual.segundos) return;
      actual = proximo;
      iniciar();
    },
    destroy() {
      ciclo?.cancel();
      nodo.ownerDocument.removeEventListener('visibilitychange', sincronizar);
    },
  };
}
