export type Rgb = readonly [number, number, number];

export function leerRgb(css: string): Rgb | undefined {
  const partes = /^rgba?\(\s*([\d.]+)[,\s]+([\d.]+)[,\s]+([\d.]+)/.exec(css);
  return partes ? [Number(partes[1]), Number(partes[2]), Number(partes[3])] : undefined;
}

/** Mezcla los colores en orden: cada uno cubre a los anteriores según su avance de 0 a 1. */
export function mezclarColores(colores: readonly Rgb[], avances: readonly number[]) {
  const mezcla = [...colores[0]];
  for (let i = 1; i < colores.length; i++) {
    // Pasos de 1/32: no se distinguen y evitan repintar texto por diferencias invisibles.
    const t = Math.round(avances[i] * 32) / 32;
    for (let c = 0; c < 3; c++) mezcla[c] += (colores[i][c] - mezcla[c]) * t;
  }
  return `rgb(${mezcla.map(Math.round).join(', ')})`;
}

/** Una capa se dibuja solo si se ve algo de ella: tiene opacidad y ninguna posterior la tapa. */
export function capasVisibles(avances: readonly number[]) {
  const ultimaOpaca = avances.reduce((ultima, avance, i) => avance >= 1 ? i : ultima, -1);
  return avances.map((avance, i) => avance > 0 && i >= ultimaOpaca);
}
