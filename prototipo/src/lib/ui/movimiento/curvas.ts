import { movimientoReducido } from '$lib/estado/accesibilidad.svelte';
import { curvaDe, linealCss, type CurvaFija, type NombreCurva } from './curvasModelo';
import { leerCurva } from './familiasCurvas';

export { curvaDe, curvas, funciones, linealCss, ms, TEMPO, type Curva, type CurvaFija, type NombreCurva } from './curvasModelo';

// Aproximaciones para motores sin linear(); conservan el carácter de cada curva.
const respaldo: Record<CurvaFija, string> = {
  'expo.out': 'cubic-bezier(.25,1,.5,1)', 'expo.inOut': 'cubic-bezier(.87,0,.13,1)',
  'back.out': 'cubic-bezier(.34,1.45,.64,1)', 'elastic.out': 'cubic-bezier(.34,1.56,.64,1)',
  resorte: 'cubic-bezier(.22,.75,.32,1)',
  'resorte.suave': 'cubic-bezier(.22,1,.36,1)',
  'resorte.vivo': 'cubic-bezier(.2,1.08,.36,1)',
  seleccion: 'cubic-bezier(.22,1,.36,1)',
  'power2.out': 'cubic-bezier(.215,.61,.355,1)',
  'power3.out': 'cubic-bezier(.25,1,.5,1)',
  'power4.out': 'cubic-bezier(.16,1,.3,1)',
  'power2.in': 'cubic-bezier(.5,0,.75,0)',
};

function respaldoDe(nombre: NombreCurva) {
  if (Object.hasOwn(respaldo, nombre)) return respaldo[nombre as CurvaFija];
  return nombre.includes('.inOut') ? 'cubic-bezier(.65,0,.35,1)' : nombre.includes('.in') ? respaldo['power2.in'] : respaldo['power3.out'];
}

const cache = new Map<NombreCurva, string>();
let conLineal: boolean | undefined;
export function curvaCss(nombre: NombreCurva) {
  if (nombre === 'expo.out') return respaldo[nombre];
  const familia = Object.hasOwn(respaldo, nombre) ? undefined : leerCurva(nombre);
  if (familia?.css) return familia.css;
  conLineal ??= typeof CSS !== 'undefined' && !!CSS.supports?.('animation-timing-function', 'linear(0, 1)');
  if (!conLineal) return respaldoDe(nombre);
  let css = cache.get(nombre);
  if (!css) cache.set(nombre, css = linealCss(curvaDe(nombre), familia?.puntos ?? (nombre.startsWith('elastic') || nombre.startsWith('resorte') ? 64 : 48)));
  return css;
}

export function armazonQuieto(nodo?: Element) {
  return nodo?.ownerDocument?.documentElement?.hasAttribute('data-vista-previa-interactiva') ?? false;
}

export function puedeAnimar(nodo?: Element, soloFundido = false) {
  return typeof nodo?.animate === 'function' && !armazonQuieto(nodo) && (soloFundido || !movimientoReducido());
}
