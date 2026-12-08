export { anunciarTransformacion as prepararArrastre } from './motor';

/** Agrupa las muestras del puntero en una sola escritura por cuadro. */
export function porCuadro(actualizar: () => void) {
  let id: number | undefined;
  function cancelar() {
    if (id !== undefined) cancelAnimationFrame(id);
    id = undefined;
  }
  return {
    pedir() {
      id ??= requestAnimationFrame(() => { id = undefined; actualizar(); });
    },
    aplicar() { cancelar(); actualizar(); },
    cancelar,
  };
}

export function despuesDePintar(accion: () => void) {
  const segundo = porCuadro(accion);
  const primero = porCuadro(segundo.pedir);
  primero.pedir();
  return () => { primero.cancelar(); segundo.cancelar(); };
}
