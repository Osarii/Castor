import { conPlazo } from '../util/conPlazo';

export const PLAZO_VISTA = 8_000;
export const REINTENTAR_VISTA = Symbol('reintentar vista');

export function vigilarEsqueleto(alVencer: () => void, plazo = PLAZO_VISTA) {
  const reloj = setTimeout(alVencer, plazo);
  return () => clearTimeout(reloj);
}

export function abrirVistaDiferida<T>(importar: () => Promise<T>, plazo = PLAZO_VISTA) {
  return conPlazo(Promise.resolve().then(importar), 'La vista tardó demasiado en abrirse.', plazo);
}
