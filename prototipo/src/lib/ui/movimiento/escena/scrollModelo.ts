/** Punto del elemento y punto de la ventana que coinciden. 0 es arriba y 1 es abajo. */
export type Cruce = readonly [elemento: number, ventana: number];

export function scrollEn([elemento, ventana]: Cruce, arriba: number, alto: number, altoVentana: number) {
  return arriba + alto * elemento - altoVentana * ventana;
}

export function progresoEntre(posicion: number, inicio: number, fin: number) {
  if (fin <= inicio) return posicion >= inicio ? 1 : 0;
  return Math.max(0, Math.min(1, (posicion - inicio) / (fin - inicio)));
}
