import type { NombreCurva } from '../curvas';
import { cancelar, fotogramas, grupo, type Movimiento } from '../motor';
import type { Rect } from '../flip';

/**
 * Pose que hace coincidir `final` con `inicial` sin deformar: escala pareja y recorte de lo que sobra.
 */
export function poseDesde(inicial: Rect, final: Rect, radio = 0) {
  if (!inicial.width || !inicial.height || !final.width || !final.height) return;
  const escala = Math.max(inicial.width / final.width, inicial.height / final.height);
  const x = inicial.left + inicial.width / 2 - final.left - final.width / 2;
  const y = inicial.top + inicial.height / 2 - final.top - final.height / 2;
  const lados = Math.max(0, (final.width - inicial.width / escala) / 2);
  const bordes = Math.max(0, (final.height - inicial.height / escala) / 2);
  return {
    transform: `translate(${x}px, ${y}px) scale(${escala})`,
    clipPath: `inset(${bordes}px ${lados}px ${bordes}px ${lados}px round ${radio / escala}px)`,
  };
}

type OpcionesViaje = { dur?: number; curva?: NombreCurva; radioInicial?: number; radioFinal?: number };

/** Una miniatura se convierte en la imagen de la página siguiente. `origen` es su caja antes del cambio. */
export function viajarDesde(el: HTMLElement, origen: Rect, { dur = .9, curva = 'expo.inOut', radioInicial = 0, radioFinal = 0 }: OpcionesViaje = {}): Movimiento {
  cancelar(el);
  const inicio = poseDesde(origen, el.getBoundingClientRect(), radioInicial);
  if (!inicio) return grupo([]);
  return fotogramas(el, [inicio, { transform: 'translate(0px, 0px) scale(1)', clipPath: `inset(0px 0px 0px 0px round ${radioFinal}px)` }], dur, curva);
}

const recortes = {
  abajo: 'inset(100% 0% 0% 0%)', arriba: 'inset(0% 0% 100% 0%)', izquierda: 'inset(0% 100% 0% 0%)', derecha: 'inset(0% 0% 0% 100%)',
};

/** Descubre un marco desde un lado mientras su imagen interior se asienta. */
export function desvelar(marco: HTMLElement, { desde = 'abajo', dur = 1.2, curva = 'expo.inOut', escala = 1.2, retraso = 0 }:
  { desde?: keyof typeof recortes; dur?: number; curva?: NombreCurva; escala?: number; retraso?: number } = {}): Movimiento {
  const interior = marco.firstElementChild as HTMLElement | null;
  return grupo([
    fotogramas(marco, [{ clipPath: recortes[desde] }, { clipPath: 'inset(0% 0% 0% 0%)' }], dur, curva, retraso),
    ...(interior ? [fotogramas(interior, [{ transform: `scale(${escala})` }, { transform: 'scale(1)' }], dur * 1.15, curva, retraso)] : []),
  ]);
}
