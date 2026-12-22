// La figura imposible de Quimera, dibujada como vigas. Reemplaza las esferas de puntos.
// Cada viga ocupa la cara exterior de un lado y la interior del siguiente; al mover la arista
// entre ambas caras la viga rueda sobre sí misma y termina en el lado contiguo: un ciclo sin costura.

export type Gesto = 'reposo' | 'rodar' | 'pasos' | 'relevo' | 'pulsos' | 'abrir' | 'retroceso' | 'compactar' | 'armar' | 'rota';
export interface Viga { puntos: [number, number][]; alfa: number }

/** Gestos que separan unas vigas y otras no: al moverse una puede quedar sobre su vecina. */
export const encima = (gesto: Gesto) => gesto === 'relevo' || gesto === 'pulsos' || gesto === 'rota' || gesto === 'armar';

const TAU = Math.PI * 2;
/** Medidas del logo, relativas a la apotema exterior. */
export const INTERIOR = 118 / 186, ARISTA = 148 / 186;
const CICLO = 2600, RODADA = .72;
/** En reposo las vigas ruedan más despacio que al pensar. */
export const CICLO_REPOSO = 6000;
/** Momento de la rodada en que la figura es exactamente el logo: ahí empieza, y ahí queda si no hay movimiento. */
const FASE_LOGO = RODADA * (.5 - Math.sin(Math.asin(1 - 2 * (ARISTA - INTERIOR) / (1 - INTERIOR)) / 3));

const mezclar = (a: number, b: number, k: number) => a + (b - a) * k;
const suave = (k: number) => k * k * (3 - 2 * k);
const acotar = (k: number) => Math.min(1, Math.max(0, k));
/** Llega con un rebote leve y se detiene. */
const asentar = (k: number) => 1 - Math.exp(-6 * k) * Math.cos(k * 9) * (1 - k);

type Recta = [indice: number, distancia: number];

/** Corte de dos lados del polígono, cada uno a su distancia del centro. */
function corte(lados: number, giro: number, [i, a]: Recta, [j, b]: Recta): [number, number] {
  const p = giro + TAU / lados * i, q = giro + TAU / lados * j;
  const d = Math.cos(p) * Math.sin(q) - Math.cos(q) * Math.sin(p);
  return [(a * Math.sin(q) - b * Math.sin(p)) / d, (Math.cos(p) * b - Math.cos(q) * a) / d];
}

/** Viga que empieza en el lado `i` con la arista en `arista` (entre INTERIOR y 1). */
export function viga(lados: number, giro: number, i: number, arista = ARISTA, interior = INTERIOR, exterior = 1): [number, number][] {
  const c = (a: Recta, b: Recta) => corte(lados, giro, a, b);
  return [
    c([i, exterior], [i - 1, arista]), c([i, exterior], [i + 1, exterior]), c([i, arista], [i + 1, exterior]), c([i, arista], [i + 1, arista]),
    c([i + 1, arista], [i + 2, interior]), c([i + 1, interior], [i + 2, interior]), c([i, arista], [i + 1, interior]), c([i, arista], [i - 1, arista]),
  ];
}

/** Tramo recto entre dos rodadas: cada junta gira sobre su vértice interior y cede la esquina a la otra viga. */
function girarJunta(lados: number, giro: number, i: number, k: number, interior: number): [number, number][] {
  const c = (a: Recta, b: Recta) => corte(lados, giro, a, b);
  const junta = (j: number) => {
    const punta = c([j, 1], [j + 1, 1]);
    const [desde, hasta, avance] = k < .5 ? [c([j, 1], [j + 1, interior]), punta, k * 2] : [punta, c([j, interior], [j + 1, 1]), k * 2 - 1];
    const movil: [number, number] = [mezclar(desde[0], hasta[0], avance), mezclar(desde[1], hasta[1], avance)];
    return { punta, movil, dentro: c([j, interior], [j + 1, interior]) };
  };
  const antes = junta(i - 1), despues = junta(i);
  return k < .5 ? [antes.dentro, antes.movil, antes.punta, despues.movil, despues.dentro]
    : [antes.dentro, antes.movil, despues.punta, despues.movil, despues.dentro];
}

function rodada(lados: number, giro: number, i: number, u: number, interior: number) {
  if (u < RODADA) return viga(lados, giro, i, mezclar(interior, 1, suave(u / RODADA)), interior);
  return girarJunta(lados, giro, i + 1, suave((u - RODADA) / (1 - RODADA)), interior);
}

/** En tamaños de línea de texto la figura engorda para que se lea. */
export function interiorPara(tamano: number) { return tamano >= 64 ? INTERIOR : tamano >= 28 ? .54 : .44; }

function alejar(puntos: [number, number][], angulo: number, distancia: number): [number, number][] {
  const x = Math.cos(angulo) * distancia, y = Math.sin(angulo) * distancia;
  return puntos.map(([a, b]) => [a + x, b + y]);
}

/** Vigas en coordenadas donde 1 es la apotema exterior. `t` en milisegundos. */
export function vigasDe(gesto: Gesto, t: number, interior = INTERIOR, lados = 6): Viga[] {
  const arriba = -Math.PI / 2, lado = TAU / lados;
  const arista = mezclar(interior, 1, (ARISTA - INTERIOR) / (1 - INTERIOR));
  const vuelta = Math.floor(t / CICLO), u = (t % CICLO) / CICLO;
  return Array.from({ length: lados }, (_, i) => {
    let alfa = i % 2 ? .5 : 1, giro = arriba, fuera = 0, puntos: [number, number][] | undefined;
    // Dirección media entre los dos lados que toca la viga.
    const hacia = () => giro + lado * (i + .5);
    if (gesto === 'reposo') {
      giro += t / 24_000 * TAU;
      const avance = t / CICLO_REPOSO + FASE_LOGO, ciclo = Math.floor(avance);
      puntos = rodada(lados, giro, i + ciclo, avance - ciclo, interior);
    }
    else if (gesto === 'rodar') {
      // Al cerrar cada ciclo la viga ya está en el lado siguiente: la cuenta de vueltas lo conserva.
      giro += t / 18_000 * TAU;
      puntos = rodada(lados, giro, i + vuelta, u, interior);
    } else if (gesto === 'pasos' || gesto === 'retroceso') {
      const ritmo = 1100, paso = Math.floor(t / ritmo) + asentar(acotar((t % ritmo) / 700));
      giro += (gesto === 'pasos' ? 1 : -1) * paso * lado;
    } else if (gesto === 'relevo') {
      const turno = (t / 210) % lados, d = Math.min(Math.abs(turno - i), lados - Math.abs(turno - i));
      const k = suave(acotar(1 - d / 1.4));
      alfa = .38 + .62 * k; fuera = .1 * k;
    } else if (gesto === 'pulsos') {
      const k = .5 + .5 * Math.sin(t / 170 + i * 2.4) * Math.cos(t / 410 + i);
      fuera = .16 * k; alfa = .5 + .5 * k;
    } else if (gesto === 'abrir') fuera = .16 * suave(.5 - .5 * Math.cos(t / 2400 * TAU));
    else if (gesto === 'compactar') {
      const k = suave(.5 - .5 * Math.cos(t / 1900 * TAU));
      giro += k * lado;
      const s = 1 - .24 * k;
      puntos = viga(lados, giro, i, mezclar(arista, .66, k), mezclar(interior, .3, k)).map(([x, y]) => [x * s, y * s]);
    } else if (gesto === 'armar') {
      const k = asentar(acotar((t - i * 70) / 700));
      fuera = .3 * (1 - k); alfa *= acotar((t - i * 70) / 200);
    } else if (gesto === 'rota' && i === 0) { fuera = .2; alfa = .5; }
    puntos ??= viga(lados, giro, i, arista, interior);
    return { puntos: fuera ? alejar(puntos, hacia(), fuera) : puntos, alfa };
  });
}

const relojes = new Map<string, { t: number; ultimo: number }>();
/** Tiempo compartido por las figuras con el mismo gesto; no salta al volver de estar oculta. */
export function reloj(clave: string, ahora: number, velocidad: number) {
  const r = relojes.get(clave) ?? { t: 0, ultimo: ahora };
  relojes.set(clave, r);
  r.t += Math.min(100, Math.max(0, ahora - r.ultimo)) * velocidad;
  r.ultimo = Math.max(r.ultimo, ahora);
  return r.t;
}
