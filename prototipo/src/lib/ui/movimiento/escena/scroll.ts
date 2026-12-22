import { movimientoReducido } from '$lib/estado/accesibilidad.svelte';
import { armazonQuieto } from '../curvas';
import type { linea } from '../linea';
import { anunciarTransformacion } from '../motor';
import { capasVisibles, leerRgb, mezclarColores, type Rgb } from './fondoModelo';
import { despertar, dormir, seguidor } from './muelle';
import { progresoEntre, scrollEn, type Cruce } from './scrollModelo';

type Linea = ReturnType<typeof linea>;
type Contenedor = HTMLElement | Window;
const quieta = (el: Element) => movimientoReducido() || armazonQuieto(el);

function contenedorDe(el: HTMLElement): Contenedor {
  for (let padre = el.parentElement; padre && padre !== document.body; padre = padre.parentElement) {
    if (/auto|scroll/.test(getComputedStyle(padre).overflowY)) return padre;
  }
  return window;
}
const posicionDe = (c: Contenedor) => c instanceof Window ? c.scrollY : c.scrollTop;
const altoDe = (c: Contenedor) => c instanceof Window ? c.innerHeight : c.clientHeight;
const origenDe = (c: Contenedor) => c instanceof Window ? 0 : c.getBoundingClientRect().top + c.clientTop;

type Escucha = { mover: (posicion: number) => void; medir: () => void };
type Fuente = { escuchas: Set<Escucha>; cerrar: () => void };
const fuentes = new Map<Contenedor, Fuente>();

/**
 * Un solo oyente por contenedor. La geometría se mide al cambiar el tamaño,
 * así que durante el scroll solo se lee la posición.
 */
function escuchar(contenedor: Contenedor, escucha: Escucha) {
  let fuente = fuentes.get(contenedor);
  if (!fuente) {
    const escuchas = new Set<Escucha>();
    let porMedir = true;
    const tarea = () => {
      if (porMedir) { porMedir = false; escuchas.forEach(e => e.medir()); }
      const posicion = posicionDe(contenedor);
      escuchas.forEach(e => e.mover(posicion));
      return false;
    };
    const alMover = () => despertar(tarea);
    const alCambiar = () => { porMedir = true; despertar(tarea); };
    const tamanos = new ResizeObserver(alCambiar);
    if (contenedor instanceof Window) tamanos.observe(document.body);
    else [contenedor, ...contenedor.children].forEach(nodo => tamanos.observe(nodo));
    contenedor.addEventListener('scroll', alMover, { passive: true });
    window.addEventListener('resize', alCambiar);
    fuentes.set(contenedor, fuente = { escuchas, cerrar() {
      dormir(tarea);
      tamanos.disconnect();
      contenedor.removeEventListener('scroll', alMover);
      window.removeEventListener('resize', alCambiar);
    } });
  }
  const actual = fuente;
  actual.escuchas.add(escucha);
  escucha.medir();
  escucha.mover(posicionDe(contenedor));
  return () => {
    actual.escuchas.delete(escucha);
    if (actual.escuchas.size) return;
    actual.cerrar();
    fuentes.delete(contenedor);
  };
}

/** Posición natural del elemento, sin su transform ni el desplazamiento de sticky. */
function medirNatural(el: HTMLElement, contenedor: Contenedor) {
  const { transform, position } = el.style;
  el.style.transform = 'none';
  if (getComputedStyle(el).position === 'sticky') el.style.position = 'relative';
  const { top, height } = el.getBoundingClientRect();
  el.style.transform = transform;
  el.style.position = position;
  return { arriba: top - origenDe(contenedor) + posicionDe(contenedor), alto: height };
}

export type OpcionesScroll = {
  /** Elemento que marca el recorrido. No debe tener un ancestro que se mueva con transform. */
  disparador: HTMLElement;
  /** Por defecto empieza cuando asoma por abajo y termina cuando sale por arriba. */
  inicio?: Cruce;
  fin?: Cruce;
  /** Segundos que tarda en alcanzar al scroll. Con 0 va pegado. */
  suavizado?: number;
};

/** Une el scroll con una línea de tiempo o con una función que recibe el avance de 0 a 1. */
export function vincularScroll(destino: Linea | ((progreso: number) => void),
  { disparador, inicio = [0, 1], fin = [1, 0], suavizado = .4 }: OpcionesScroll) {
  const quieto = quieta(disparador);
  if (typeof destino !== 'function') {
    // Sin movimiento, la línea muestra directamente su resultado.
    if (quieto) { destino.reproducir(); return { destroy: destino.matar }; }
    destino.preparar();
  }
  const escribir = typeof destino === 'function' ? destino : (p: number) => { destino.progreso = p; };
  const contenedor = contenedorDe(disparador);
  const perseguir = seguidor([0], escribir, { respuesta: quieto ? 0 : suavizado, precision: .0002 });
  let desde = 0, hasta = 1, primera = true;
  const soltar = escuchar(contenedor, {
    medir() {
      const { arriba, alto } = medirNatural(disparador, contenedor), ventana = altoDe(contenedor);
      desde = scrollEn(inicio, arriba, alto, ventana);
      hasta = scrollEn(fin, arriba, alto, ventana);
    },
    mover(posicion) {
      const progreso = progresoEntre(posicion, desde, hasta);
      if (primera) { primera = false; perseguir.fijar(progreso); } else perseguir.ir(progreso);
    },
  });
  return { destroy() { soltar(); perseguir.matar(); if (typeof destino !== 'function') destino.matar(); } };
}

/** Ejecuta la acción la primera vez que el elemento entra en la ventana. */
export function alEntrar(el: Element, accion: () => void, { margen = .15 }: { margen?: number } = {}) {
  const observador = new IntersectionObserver(entradas => {
    if (!entradas.some(e => e.isIntersecting)) return;
    observador.disconnect();
    accion();
  }, { rootMargin: `0px 0px -${margen * 100}% 0px` });
  observador.observe(el);
  return { destroy: () => observador.disconnect() };
}

/** Mueve el elemento a otro ritmo que la página. Lo mide su padre, que debe recortar lo que sobra. */
export function paralaje(el: HTMLElement, { distancia = 80, suavizado = .4 }: { distancia?: number; suavizado?: number } = {}) {
  if (quieta(el) || !el.parentElement) return { destroy() {} };
  const liberar = anunciarTransformacion(el);
  const vinculo = vincularScroll(p => { el.style.transform = `translate3d(0, ${((p - .5) * 2 * distancia).toFixed(2)}px, 0)`; },
    { disparador: el.parentElement, suavizado });
  return { destroy() { vinculo.destroy(); liberar(); el.style.transform = ''; } };
}

/**
 * Convierte el scroll vertical en un recorrido horizontal.
 * Estructura: seccion > marco (fijo) > pista. El teclado también lleva a la tarjeta enfocada.
 */
export function seccionHorizontal(seccion: HTMLElement, { suavizado = .4 }: { suavizado?: number } = {}) {
  const marco = seccion.firstElementChild as HTMLElement | null, pista = marco?.firstElementChild as HTMLElement | null;
  if (!marco || !pista) return { destroy() {} };
  const contenedor = contenedorDe(seccion), liberar = anunciarTransformacion(pista);
  marco.style.cssText += ';position:sticky;top:0;overflow:clip';
  let exceso = 0, avance = 0;
  const pintar = () => { pista.style.transform = `translate3d(${(-avance * exceso).toFixed(2)}px, 0, 0)`; };
  const medir = () => {
    exceso = Math.max(0, pista.scrollWidth - marco.clientWidth);
    marco.style.height = `${altoDe(contenedor)}px`;
    seccion.style.height = `${altoDe(contenedor) + exceso}px`;
    pintar();
  };
  medir();
  const tamanos = new ResizeObserver(medir);
  tamanos.observe(pista);
  window.addEventListener('resize', medir);
  const vinculo = vincularScroll(p => { avance = p; pintar(); }, { disparador: seccion, inicio: [0, 0], fin: [1, 1], suavizado });
  const alEnfocar = (evento: FocusEvent) => {
    const foco = evento.target as HTMLElement;
    if (!foco.matches(':focus-visible')) return;
    const caja = foco.getBoundingClientRect(), centro = caja.left + caja.width / 2 - pista.getBoundingClientRect().left;
    const destino = Math.max(0, Math.min(exceso, centro - marco.clientWidth / 2));
    contenedor.scrollTo({ top: medirNatural(seccion, contenedor).arriba + destino });
  };
  seccion.addEventListener('focusin', alEnfocar);
  return { destroy() {
    vinculo.destroy(); tamanos.disconnect(); liberar();
    window.removeEventListener('resize', medir);
    seccion.removeEventListener('focusin', alEnfocar);
    seccion.style.height = marco.style.height = pista.style.transform = '';
  } };
}

/** Las tarjetas se quedan arriba y ceden el frente a la siguiente. */
export function tarjetasApiladas(lista: HTMLElement, { arriba = 80, encoger = .06, suavizado = .25 } = {}) {
  const tarjetas = [...lista.children] as HTMLElement[], contenedor = contenedorDe(lista), quieto = quieta(lista);
  for (const tarjeta of tarjetas) { tarjeta.style.position = 'sticky'; tarjeta.style.top = `${arriba}px`; tarjeta.style.transformOrigin = '50% 0'; }
  if (quieto) return { destroy() {} };
  const liberar = tarjetas.map(anunciarTransformacion);
  const seguidores = tarjetas.slice(0, -1).map(tarjeta => seguidor([1], escala => {
    tarjeta.style.transform = `scale(${escala.toFixed(4)})`;
  }, { respuesta: suavizado, precision: .0002 }));
  let tramos: { desde: number; hasta: number }[] = [];
  const soltar = escuchar(contenedor, {
    medir() {
      const ventana = altoDe(contenedor);
      tramos = tarjetas.slice(1).map(siguiente => {
        const natural = medirNatural(siguiente, contenedor).arriba;
        return { desde: natural - ventana, hasta: natural - arriba };
      });
    },
    mover: posicion => seguidores.forEach((s, i) => s.ir(1 - encoger * progresoEntre(posicion, tramos[i].desde, tramos[i].hasta))),
  });
  return { destroy() { soltar(); seguidores.forEach(s => s.matar()); liberar.forEach(fn => fn()); } };
}

/** Avisa la velocidad del scroll en píxeles por segundo, suavizada y hasta que vuelve a cero. */
export function velocidadScroll(el: HTMLElement, escribir: (velocidad: number) => void) {
  const contenedor = contenedorDe(el);
  const seguir = seguidor([0], escribir, { respuesta: .35, precision: 1 });
  let anterior = posicionDe(contenedor), ultimo = 0, restante = 0;
  // Si no llega otro evento, el destino vuelve a cero.
  const frenar = (segundos: number) => {
    restante -= segundos;
    if (restante > 0) return true;
    seguir.ir(0);
    return false;
  };
  const soltar = escuchar(contenedor, { medir() {}, mover(posicion) {
    const ahora = performance.now(), lapso = Math.max(8, ahora - ultimo);
    if (lapso < 100) seguir.ir((posicion - anterior) / lapso * 1000);
    anterior = posicion;
    ultimo = ahora;
    restante = .08;
    despertar(frenar);
  } });
  return { destroy() { soltar(); seguir.matar(); dormir(frenar); } };
}

/** Inclina un poco el elemento según la velocidad del scroll y lo endereza al frenar. */
export function estirarPorVelocidad(el: HTMLElement, { grados = 4 }: { grados?: number } = {}) {
  if (quieta(el)) return { destroy() {} };
  const liberar = anunciarTransformacion(el);
  const medidor = velocidadScroll(el, v => {
    el.style.transform = v ? `skewY(${(Math.tanh(v / 3000) * grados).toFixed(3)}deg)` : '';
  });
  return { destroy() { medidor.destroy(); liberar(); el.style.transform = ''; } };
}

/**
 * Cambia el fondo según la sección que entra. Cada sección declara `data-fondo` y, si hace falta, `data-tinta`.
 * Los fondos son capas fijas que solo cambian de opacidad; la tinta se hereda desde la raíz.
 */
export function fondoPorSeccion(raiz: HTMLElement, { suavizado = .35, desde = .8, hasta = .35 } = {}) {
  const secciones = [...raiz.querySelectorAll<HTMLElement>('[data-fondo]')];
  if (!secciones.length) return { destroy() {} };
  const contenedor = contenedorDe(raiz), quieto = quieta(raiz);
  const { color: colorPropio, isolation } = raiz.style;
  const tintaBase = getComputedStyle(raiz).color;
  const capas = secciones.map((seccion, i) => {
    const capa = document.createElement('div');
    capa.setAttribute('aria-hidden', 'true');
    capa.style.cssText = `position:fixed;inset:0;z-index:-1;pointer-events:none;opacity:${i ? 0 : 1}`;
    capa.style.backgroundColor = seccion.dataset.fondo!;
    // El navegador convierte cualquier formato de color a rgb.
    capa.style.color = seccion.dataset.tinta ?? tintaBase;
    return capa;
  });
  raiz.style.isolation = 'isolate';
  raiz.prepend(...capas);
  const tintas = capas.map(capa => leerRgb(getComputedStyle(capa).color) ?? [0, 0, 0] as Rgb);
  let tinta = '';
  const pintar = (...avances: number[]) => {
    const visibles = capasVisibles(avances);
    capas.forEach((capa, i) => {
      capa.style.opacity = avances[i].toFixed(3);
      capa.style.visibility = visibles[i] ? 'visible' : 'hidden';
    });
  };
  // La tinta no va pegada al scroll: a medio camino tendría el mismo tono que el fondo.
  // Cambia en un gesto corto al cruzar la mitad, así que siempre se detiene en un tono legible.
  const entintar = seguidor(capas.map((_, i) => i ? 0 : 1), (...avances) => {
    const nueva = mezclarColores(tintas, avances);
    if (nueva !== tinta) raiz.style.color = tinta = nueva;
  }, { respuesta: quieto ? 0 : .22, precision: .01 });
  const seguir = seguidor(capas.map((_, i) => i ? 0 : 1), pintar, { respuesta: quieto ? 0 : suavizado, precision: .002 });
  let tramos: { inicio: number; fin: number }[] = [], primera = true;
  const soltar = escuchar(contenedor, {
    medir() {
      const ventana = altoDe(contenedor);
      tramos = secciones.map(seccion => {
        const { arriba, alto } = medirNatural(seccion, contenedor);
        return { inicio: scrollEn([0, desde], arriba, alto, ventana), fin: scrollEn([0, hasta], arriba, alto, ventana) };
      });
    },
    mover(posicion) {
      const avances = tramos.map(({ inicio, fin }, i) => {
        const avance = i ? progresoEntre(posicion, inicio, fin) : 1;
        // Sin movimiento, el color cambia de una vez a mitad del tramo.
        return quieto ? Math.round(avance) : avance;
      });
      const cruzadas = avances.map(Math.round);
      if (primera) { primera = false; seguir.fijar(...avances); entintar.fijar(...cruzadas); }
      else { seguir.ir(...avances); entintar.ir(...cruzadas); }
    },
  });
  return { destroy() {
    soltar(); seguir.matar(); entintar.matar();
    capas.forEach(capa => capa.remove());
    raiz.style.color = colorPropio;
    raiz.style.isolation = isolation;
  } };
}
