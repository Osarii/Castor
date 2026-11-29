/** Deja pintar el marco antes de montar contenido; cancelar también evita montar ventanas ya cerradas. */
export function despuesDePintar(montar: () => void): () => void {
  let cuadro = requestAnimationFrame(() => { cuadro = requestAnimationFrame(montar); });
  return () => cancelAnimationFrame(cuadro);
}

export function cuadrosVentana(ventana: DOMRect, boton: DOMRect, visible: DOMRect): Keyframe[] {
  const centroX = Math.max(visible.left, Math.min(boton.left + boton.width / 2, visible.right));
  const centroY = boton.top + boton.height / 2;
  const dx = centroX - (ventana.left + ventana.width / 2);
  const dy = centroY - (ventana.top + ventana.height / 2);
  const escala = Math.min(.22, boton.width / ventana.width, boton.height / ventana.height);
  return [
    { transform:'translate3d(0, 0, 0) scale(1)' },
    { transform:`translate3d(${dx}px, ${dy}px, 0) scale(${escala})` },
  ];
}

/** Entrada desde la mitad del camino al botón: se lee como que vuelve de la barra sin escalar desde diminuta. */
export function cuadrosRestaurar(ventana: DOMRect, boton: DOMRect): Keyframe[] {
  const dx = (boton.left + boton.width / 2 - ventana.left - ventana.width / 2) * .45;
  const dy = (boton.top + boton.height / 2 - ventana.top - ventana.height / 2) * .45;
  return [
    { transform:`translate3d(${dx}px, ${dy}px, 0) scale(.6)` },
    { transform:'translate3d(0, 0, 0) scale(1)' },
  ];
}
