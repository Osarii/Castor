/** Deja pintar el marco antes de montar contenido; cancelar también evita montar ventanas ya cerradas. */
export function despuesDePintar(montar: () => void): () => void {
  let cuadro = requestAnimationFrame(() => { cuadro = requestAnimationFrame(montar); });
  return () => cancelAnimationFrame(cuadro);
}
