import { movimientoReducido } from '$lib/estado/accesibilidad.svelte';

/* Movimiento coreografiado sin dependencias: curvas tipo GSAP sobre la Web Animations API.
   Solo se anima transform y opacity; nada queda vivo al terminar ni se usa will-change. */

export type Curva = (t: number) => number;
const DOS_PI = Math.PI * 2;

export const curvas = {
  expoOut: (t: number) => t >= 1 ? 1 : 1 - 2 ** (-10 * t),
  expoInOut: (t: number) => t <= 0 ? 0 : t >= 1 ? 1 : t < .5 ? 2 ** (20 * t - 10) / 2 : (2 - 2 ** (-20 * t + 10)) / 2,
  backOut: (t: number, c = 1.7) => 1 + (c + 1) * (t - 1) ** 3 + c * (t - 1) ** 2,
  elasticOut: (t: number, amplitud = 1, periodo = .4) => {
    if (t <= 0 || t >= 1) return t <= 0 ? 0 : 1;
    const a = Math.max(1, amplitud), s = periodo / DOS_PI * Math.asin(1 / a);
    return a * 2 ** (-10 * t) * Math.sin((t - s) * DOS_PI / periodo) + 1;
  },
} satisfies Record<string, Curva>;

export type NombreCurva = 'expo.out' | 'expo.inOut' | 'back.out' | 'elastic.out' | 'resorte';
const funciones: Record<NombreCurva, Curva> = {
  'expo.out': curvas.expoOut,
  'expo.inOut': curvas.expoInOut,
  'back.out': (t) => curvas.backOut(t, 1.4),
  'elastic.out': (t) => curvas.elasticOut(t, 1, .45),
  // Resorte corto: un solo rebote leve, para controles pequeños.
  resorte: (t) => curvas.elasticOut(t, 1, .7),
};
// Aproximaciones para motores sin linear(); conservan el carácter de cada curva.
const respaldo: Record<NombreCurva, string> = {
  'expo.out': 'cubic-bezier(.16,1,.3,1)', 'expo.inOut': 'cubic-bezier(.87,0,.13,1)',
  'back.out': 'cubic-bezier(.34,1.45,.64,1)', 'elastic.out': 'cubic-bezier(.34,1.56,.64,1)', resorte: 'cubic-bezier(.34,1.4,.64,1)',
};

/** Convierte una curva JS en `linear(...)` muestreado; se calcula una vez por curva. */
export function linealCss(curva: Curva, puntos = 48) {
  const valores: string[] = [];
  for (let i = 0; i <= puntos; i++) valores.push(String(Math.round(curva(i / puntos) * 10000) / 10000));
  return `linear(${valores.join(',')})`;
}

const cache = new Map<NombreCurva, string>();
let conLineal: boolean | undefined;
export function curvaCss(nombre: NombreCurva) {
  conLineal ??= typeof CSS !== 'undefined' && !!CSS.supports?.('animation-timing-function', 'linear(0, 1)');
  if (!conLineal) return respaldo[nombre];
  let css = cache.get(nombre);
  if (!css) cache.set(nombre, css = linealCss(funciones[nombre], nombre.startsWith('elastic') || nombre === 'resorte' ? 64 : 40));
  return css;
}

export function puedeAnimar(nodo?: Element) {
  return !movimientoReducido() && typeof nodo?.animate === 'function';
}

/** Pastilla de segmentado: FLIP con transform y un resorte; el ancho cambia sin animarse. */
export function pastilla(grupo: HTMLElement, clave: unknown) {
  const marca = document.createElement('span');
  marca.className = 'pastilla-segmento';
  marca.setAttribute('aria-hidden', 'true');
  grupo.prepend(marca);
  grupo.classList.add('con-pastilla');
  let actual: { x: number; ancho: number } | null = null;
  let animacion: Animation | undefined;
  function medir() {
    const boton = grupo.querySelector<HTMLElement>('button[aria-pressed="true"]');
    return boton ? { x: boton.offsetLeft, ancho: boton.offsetWidth } : null;
  }
  function colocar(animar: boolean) {
    const destino = medir();
    marca.hidden = !destino;
    if (!destino) { actual = null; return; }
    const origen = actual;
    actual = destino;
    animacion?.cancel();
    marca.style.width = `${destino.ancho}px`;
    marca.style.transform = `translateX(${destino.x}px)`;
    if (!animar || !origen || (origen.x === destino.x && origen.ancho === destino.ancho) || !puedeAnimar(marca)) return;
    animacion = marca.animate([
      { transform: `translateX(${origen.x}px) scaleX(${origen.ancho / destino.ancho})` },
      { transform: `translateX(${destino.x}px) scaleX(1)` },
    ], { duration: 720, easing: curvaCss('elastic.out') });
  }
  colocar(false);
  const observador = new ResizeObserver(() => colocar(false));
  observador.observe(grupo);
  return {
    update(nueva: unknown) { if (nueva !== clave) { clave = nueva; colocar(true); } },
    destroy() { animacion?.cancel(); observador.disconnect(); marca.remove(); grupo.classList.remove('con-pastilla'); },
  };
}

let origen: { caja: DOMRect; cuando: number } | null = null;

/** Guarda de dónde sale la vista que se va a abrir (el panel pulsado). */
export function recordarOrigen(nodo: Element | null | undefined) {
  origen = nodo ? { caja: nodo.getBoundingClientRect(), cuando: performance.now() } : null;
}

/** La vista nueva crece desde el panel pulsado hasta su lugar, como el zoom de macOS.
    Solo transform y opacity; si el origen es viejo o no hay, aparece sin más. */
export function expandirDesde(nodo: HTMLElement) {
  const desde = origen;
  origen = null;
  if (!desde || performance.now() - desde.cuando > 800 || !puedeAnimar(nodo)) return {};
  const hasta = nodo.getBoundingClientRect();
  if (!hasta.width || !hasta.height) return {};
  const sx = desde.caja.width / hasta.width, sy = desde.caja.height / hasta.height;
  const dx = desde.caja.left - hasta.left, dy = desde.caja.top - hasta.top;
  const animacion = nodo.animate([
    { transformOrigin: '0 0', transform: `translate(${dx}px,${dy}px) scale(${sx},${sy})`, opacity: .4 },
    { transformOrigin: '0 0', transform: 'none', opacity: 1, offset: .55 },
    { transformOrigin: '0 0', transform: 'none', opacity: 1 },
  ], { duration: 460, easing: curvaCss('expo.out') });
  return { destroy() { animacion.cancel(); } };
}
