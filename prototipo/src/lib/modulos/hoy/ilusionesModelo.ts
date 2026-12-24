// Las ilusiones de la figura de Quimera. Siempre conservan el color de cada fase.
import { INTERIOR, viga } from '$lib/ui/orbe/figura';
import { avanceEntre } from '$lib/ui/movimiento/caminoModelo';
import type { TonoLado } from './portadaHoyModelo';

type P = [number, number];
/** Un pedazo del dibujo, de atrás hacia adelante. `sombra` oscurece la cara y `orla` es el grosor del corte. */
export interface Cara { puntos: P[]; tono: TonoLado; sombra: number; alfa: number; orla: number }
export type Ilusion = 'cubos' | 'tunel';

const TAU = Math.PI * 2, ARRIBA = -Math.PI / 2;
/** Una cara de costado y las figuras alternas del túnel comparten la misma sombra. */
const SOMBRA = .34;
const suave = (k: number) => k * k * (3 - 2 * k);
const girar = (p: readonly P[], g: number, s = 1, x = 0, y = 0): P[] => {
  const c = Math.cos(g) * s, d = Math.sin(g) * s;
  return p.map(([a, b]) => [x + a * c - b * d, y + a * d + b * c]);
};

export const DURACION_ANGULO = 2400;
const ALTURAS = [-1.15, .75, -.35, 1.25, -.75, .4], DISTANCIA = 5.2;

/** Desde un solo ángulo: los pedazos flotan a distinta distancia y solo al llegar de frente forman la figura. `ms` va hasta DURACION_ANGULO. */
export function carasAngulo(lados: readonly TonoLado[], ms: number): Cara[] {
  const n = lados.length, k = avanceEntre(ms, 0, DURACION_ANGULO, 'power2.inOut');
  // Parte a media vuelta, cuando los pedazos se ven más separados.
  const giro = (.42 + .58 * k) * TAU, inclina = Math.sin((.42 + .58 * k) * Math.PI) * .3;
  const cg = Math.cos(giro), sg = Math.sin(giro), ci = Math.cos(inclina), si = Math.sin(inclina);
  const ver = (x: number, y: number, z: number) => {
    const x1 = x * cg + z * sg, z1 = -x * sg + z * cg, y2 = y * ci - z1 * si, z2 = y * si + z1 * ci;
    const e = DISTANCIA / (DISTANCIA + z2) * (1 - 1.25 * inclina);
    return { p: [x1 * e, y2 * e] as P, z: z2 };
  };
  const alfa = Math.min(1, ms / 260);
  return lados.map((tono, i) => {
    const base = viga(n, ARRIBA, i), z = ALTURAS[i % ALTURAS.length];
    // Cada pedazo crece con su distancia: por eso de frente todos calzan.
    const tapa = (z: number) => base.map(([x, y]) => ver(x * (DISTANCIA + z) / DISTANCIA, y * (DISTANCIA + z) / DISTANCIA, z));
    const a = tapa(z), b = tapa(z + .22), media = (v: { z: number }[]) => v.reduce((s, q) => s + q.z, 0) / v.length;
    const za = media(a), zb = media(b), [frente, fondo] = za <= zb ? [a, b] : [b, a];
    const costado = (puntos: P[]): Cara => ({ puntos, tono, sombra: SOMBRA, alfa, orla: 0 });
    return { z: Math.max(za, zb), caras: [
      costado(fondo.map(q => q.p)),
      ...base.map((_, j) => { const s = (j + 1) % base.length; return costado([a[j].p, a[s].p, b[s].p, b[j].p]); }),
      { puntos: frente.map(q => q.p), tono, sombra: 0, alfa, orla: 1 },
    ] };
  }).sort((x, y) => y.z - x.z).flatMap(v => v.caras);
}

const R = .2, X = R * Math.sqrt(3) / 2;
/** Cubos dentro del hueco, de atrás hacia adelante. */
const celdas = Array.from({ length: 121 }, (_, i) => [Math.floor(i / 11) - 5, i % 11 - 5])
  .map(([a, b]) => ({ x: X * (a - b), y: 1.5 * R * (a + b) }))
  .filter(c => Math.hypot(c.x, c.y) < 1.25).sort((p, q) => p.y - q.y);

/** Hueco de la figura: ahí se recortan los cubos. */
export function hueco(lados: number, interior = INTERIOR): P[] {
  const radio = interior * .955 / Math.cos(Math.PI / lados);
  return Array.from({ length: lados }, (_, i): P => {
    const a = ARRIBA + TAU / lados * (i + .5);
    return [Math.cos(a) * radio, Math.sin(a) * radio];
  });
}

/** Cubos que suben y bajan: una ola lenta sale del centro. Las tres caras son lisas. */
export function carasCubos(ms: number): Cara[] {
  const t = ms / 1000;
  return celdas.flatMap(({ x, y }) => {
    const alto = y - suave(.5 - .5 * Math.cos((t / 2.8 - Math.hypot(x, y) * .62) * TAU)) * R * 1.05;
    const cara = (puntos: P[], tono: TonoLado, sombra = 0): Cara => ({ puntos, tono, sombra, alfa: 1, orla: .55 });
    const caras: Cara[] = [];
    for (let n = 2; n >= 0; n--) {
      const q = alto + n * R;
      caras.push(cara([[x - X, q - R / 2], [x, q], [x, q + R], [x - X, q + R / 2]], 'lista', SOMBRA),
        cara([[x + X, q - R / 2], [x, q], [x, q + R], [x + X, q + R / 2]], 'pendiente'));
    }
    caras.push(cara([[x, alto - R], [x + X, alto - R / 2], [x, alto], [x - X, alto - R / 2]], 'lista'));
    return caras;
  });
}

const CICLO = 2600, FONDO = 3.4, BORDE = 1.35;
/** Túnel sin fin: cada figura cabe en el hueco de la anterior y en el centro siempre nace otra. */
export function carasTunel(lados: readonly TonoLado[], ms: number): Cara[] {
  const n = lados.length, avance = ms / CICLO, resto = avance % 1, vuelta = Math.floor(avance), caras: Cara[] = [];
  const base = lados.map((_, i) => viga(n, ARRIBA, i));
  const centros = base.map((b): P => [b.reduce((s, p) => s + p[0], 0) / b.length, b.reduce((s, p) => s + p[1], 0) / b.length]);
  for (let k = -1; k <= 4; k++) {
    const e = k - resto, lejos = (INTERIOR * .985) ** e * .92;
    if (e >= FONDO || lejos > BORDE) continue;
    // Al nacer crece desde un punto mientras sus piezas giran y encajan.
    const nace = e > 2 ? suave((FONDO - e) / (FONDO - 2)) : 1, escala = lejos * nace ** .8, abre = 1 - nace;
    if (escala < .004) continue;
    // Ya armada, se abre y se cierra una vez en el camino.
    const x = (e + .1) / 1.5, pulso = x > 0 && x < 1 ? .075 * Math.sin(x * Math.PI) ** 2 : 0;
    const alfa = Math.min(1, (BORDE - escala) / .4), sombra = (k + vuelta) % 2 ? SOMBRA : 0;
    lados.forEach((tono, i) => {
      const [cx, cy] = centros[i], hacia = ARRIBA + TAU / n * (i + .5), fuera = abre * .3 + pulso;
      const suelta = girar(base[i].map(([a, b]): P => [a - cx, b - cy]), abre * 1.5, 1, cx + Math.cos(hacia) * fuera, cy + Math.sin(hacia) * fuera);
      caras.push({ puntos: girar(suelta, -e * TAU / n - abre * TAU / 3, escala), tono, sombra, alfa, orla: Math.max(.4, Math.min(1, escala)) });
    });
  }
  return caras;
}

/** Cuántas figuras caben adentro sin volverse una mancha. */
export const nivelesEco = (lado: number) => lado < 60 ? 1 : lado < 110 ? 2 : 4;

/** El túnel detenido: la figura se repite hacia adentro, cada una en el hueco de la anterior. `alfas` trae el parpadeo de cada fase. */
export function carasEco(lados: readonly TonoLado[], niveles: number, medidas: readonly [arista: number, interior: number], alfas?: readonly number[]): Cara[] {
  const n = lados.length, [arista, interior] = medidas;
  const base = lados.map((_, i) => viga(n, ARRIBA, i, arista, interior));
  return Array.from({ length: niveles }, (_, v) => v + 1).flatMap(k => {
    const escala = (interior * .985) ** k;
    return lados.map((tono, i): Cara => ({ puntos: girar(base[i], -k * TAU / n, escala), tono, sombra: k % 2 ? SOMBRA : 0, alfa: alfas?.[i] ?? 1, orla: Math.max(.5, escala) }));
  });
}

/** Con un agente trabajando van los cubos; de noche, cuando el trabajo sigue solo, el túnel. */
export const ilusionTrabajo = (hora = new Date().getHours()): Ilusion => hora >= 21 || hora < 6 ? 'tunel' : 'cubos';

const presentadas = new Set<string>();
/** La vuelta completa se ve una vez por cada cosa que se abre, no en cada visita. */
export function presentar(clave: string | undefined) {
  if (!clave || presentadas.has(clave)) return false;
  presentadas.add(clave);
  return true;
}
