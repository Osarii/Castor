import type { Punto } from './caminoModelo';

const area = (p: readonly Punto[]) => p.reduce((s, [x, y], i) => {
  const [a, b] = p[(i + 1) % p.length];
  return s + x * b - a * y;
}, 0) / 2;
const centro = (p: readonly Punto[]): Punto => [p.reduce((s, q) => s + q[0], 0) / p.length, p.reduce((s, q) => s + q[1], 0) / p.length];

/** Agrega puntos en los lados más largos hasta llegar a la cantidad pedida. La silueta no cambia. */
export function completarPuntos(forma: readonly Punto[], cantidad: number): Punto[] {
  const lista = [...forma];
  while (lista.length < cantidad) {
    let mayor = 0, donde = 0;
    lista.forEach((p, i) => {
      const q = lista[(i + 1) % lista.length], largo = Math.hypot(q[0] - p[0], q[1] - p[1]);
      if (largo > mayor + 1e-9) { mayor = largo; donde = i; }
    });
    const p = lista[donde], q = lista[(donde + 1) % lista.length];
    lista.splice(donde + 1, 0, [(p[0] + q[0]) / 2, (p[1] + q[1]) / 2]);
  }
  return lista;
}

/**
 * Convierte un polígono cerrado en otro. Devuelve una función de 0 a 1 que entrega los puntos.
 * Empareja los vértices para que ninguno cruce la figura. En los extremos la silueta es la original.
 */
export function transformarForma(desde: readonly Punto[], hasta: readonly Punto[]) {
  if (desde.length < 3 || hasta.length < 3) throw new Error('Una forma necesita al menos tres puntos');
  const n = Math.max(desde.length, hasta.length);
  const a = completarPuntos(desde, n);
  const crudos = completarPuntos(hasta, n);
  // Las dos deben girar hacia el mismo lado; si no, la forma se da vuelta a mitad de camino.
  const b = area(a) * area(crudos) < 0 ? crudos.reverse() : crudos;
  const ca = centro(a), cb = centro(b);
  let mejor = 0, menor = Infinity;
  for (let giro = 0; giro < n; giro++) {
    const costo = a.reduce((s, [x, y], i) => {
      const [u, v] = b[(i + giro) % n];
      return s + (x - ca[0] - u + cb[0]) ** 2 + (y - ca[1] - v + cb[1]) ** 2;
    }, 0);
    if (costo < menor) { menor = costo; mejor = giro; }
  }
  const pares = a.map((p, i) => [p, b[(i + mejor) % n]] as const);
  return (k: number): [number, number][] => pares.map(([p, q]) => [p[0] + (q[0] - p[0]) * k, p[1] + (q[1] - p[1]) * k]);
}
