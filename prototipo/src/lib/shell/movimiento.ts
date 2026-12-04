/** Deja pintar el marco antes de montar contenido; cancelar también evita montar ventanas ya cerradas. */
export function despuesDePintar(montar: () => void): () => void {
  let cuadro = requestAnimationFrame(() => { cuadro = requestAnimationFrame(montar); });
  return () => cancelAnimationFrame(cuadro);
}

/** La vista nativa queda cubierta mientras la superficie HTML está abierta. */
export function cubrirSalida(nodo: HTMLElement, visible: boolean) {
  function update(abierta: boolean) {
    nodo.toggleAttribute('data-superpuesta', abierta);
  }
  update(visible);
  return { update, destroy() { update(false); } };
}
