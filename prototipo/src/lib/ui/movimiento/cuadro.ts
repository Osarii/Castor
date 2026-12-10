/** Agrupa solicitudes en una sola escritura por cuadro. */
export function porCuadro(actualizar: FrameRequestCallback) {
  let id: number | undefined;
  function cancelar() {
    if (id !== undefined) cancelAnimationFrame(id);
    id = undefined;
  }
  return {
    pedir() {
      id ??= requestAnimationFrame(ahora => { id = undefined; actualizar(ahora); });
    },
    aplicar() { cancelar(); actualizar(performance.now()); },
    cancelar,
  };
}

export function despuesDePintar(accion: () => void) {
  const segundo = porCuadro(accion);
  const primero = porCuadro(segundo.pedir);
  primero.pedir();
  return () => { primero.cancelar(); segundo.cancelar(); };
}
