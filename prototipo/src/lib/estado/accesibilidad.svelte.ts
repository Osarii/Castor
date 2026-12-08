import {
  ACCESIBILIDAD_PREDETERMINADA, CLAVE_ACCESIBILIDAD, leerAccesibilidad,
  normalizarAccesibilidad, type PreferenciasAccesibilidad,
} from './accesibilidad';

function cargar() {
  try { return leerAccesibilidad(localStorage.getItem(CLAVE_ACCESIBILIDAD)); }
  catch { return { ...ACCESIBILIDAD_PREDETERMINADA }; }
}

export const accesibilidad = $state(cargar());
export const almacenamientoAccesibilidad = $state({ disponible: true });
let iniciado = false;
const consultaMovimiento = typeof matchMedia === 'function' ? matchMedia('(prefers-reduced-motion: reduce)') : null;

const consultaTransparencia = typeof matchMedia === 'function' ? matchMedia('(prefers-reduced-transparency: reduce)') : null;

export function movimientoReducido(): boolean {
  return accesibilidad.reducirMovimiento ||
    (consultaMovimiento?.matches ?? false);
}

function aplicar() {
  if (typeof document === 'undefined') return;
  const raiz = document.documentElement;
  raiz.style.setProperty('--escala-texto', String(accesibilidad.texto / 100));
  raiz.dataset.escalaTexto = String(accesibilidad.texto);
  raiz.dataset.daltonismo = accesibilidad.colores;
  raiz.dataset.estimulacion = accesibilidad.reducirMovimiento ? 'reducida' : 'normal';
  raiz.toggleAttribute?.('data-solido', consultaTransparencia?.matches ?? false);
  if (movimientoReducido()) document.getAnimations?.().forEach(animacion => {
    if (Number.isFinite(animacion.effect?.getComputedTiming().endTime) && animacion.playbackRate) animacion.finish();
    else animacion.cancel();
  });
}

/** Se aplica antes del montaje; no depende de abrir Ajustes en cada sesión. */
export function iniciarAccesibilidad() {
  if (typeof window === 'undefined' || iniciado) return;
  iniciado = true;
  aplicar();
  consultaMovimiento?.addEventListener('change', aplicar);
  consultaTransparencia?.addEventListener('change', aplicar);
  window.addEventListener('storage', event => {
    if (event.key !== CLAVE_ACCESIBILIDAD && event.key !== null) return;
    Object.assign(accesibilidad, leerAccesibilidad(event.key === null ? null : event.newValue));
    aplicar();
  });
}

export function actualizarAccesibilidad(cambio: Partial<PreferenciasAccesibilidad>) {
  Object.assign(accesibilidad, normalizarAccesibilidad({ ...accesibilidad, ...cambio }));
  aplicar();
  try {
    localStorage.setItem(CLAVE_ACCESIBILIDAD, JSON.stringify({
      texto: accesibilidad.texto, colores: accesibilidad.colores,
      reducirMovimiento: accesibilidad.reducirMovimiento,
    }));
    almacenamientoAccesibilidad.disponible = true;
  } catch { almacenamientoAccesibilidad.disponible = false; }
}

export function restablecerAccesibilidad() {
  actualizarAccesibilidad({ ...ACCESIBILIDAD_PREDETERMINADA });
}
