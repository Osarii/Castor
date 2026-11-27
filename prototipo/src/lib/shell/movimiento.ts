export function caida(distancia: number, alcance = 90): number {
  const d = Math.min(Math.abs(distancia) / alcance, 1);
  return 1 - 3 * d * d + 2 * d * d * d;
}

export const CUADROS_RESTAURAR: Keyframe[] = [
  { transform:'translate3d(0, 18px, 0) scale(.97)', opacity:0 },
  { transform:'translate3d(0, 0, 0) scale(1)', opacity:1 },
];

export function cuadrosVentana(ventana: DOMRect, boton: DOMRect, visible: DOMRect): Keyframe[] {
  const centroX = Math.max(visible.left, Math.min(boton.left + boton.width / 2, visible.right));
  const centroY = boton.top + boton.height / 2;
  const dx = centroX - (ventana.left + ventana.width / 2);
  const dy = centroY - (ventana.top + ventana.height / 2);
  const escala = Math.min(.22, boton.width / ventana.width, boton.height / ventana.height);
  return [
    { offset:0, transform:'translate3d(0, 0, 0) scale(1)', opacity:1 },
    { offset:.7, opacity:.9 },
    { offset:1, transform:`translate3d(${dx}px, ${dy}px, 0) scale(${escala})`, opacity:0 },
  ];
}
