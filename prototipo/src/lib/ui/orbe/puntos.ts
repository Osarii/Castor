// Esfera de puntos animada para el estado de un agente.
// Geometría y movimiento portados de @yogesharc/thinking-orbs (MIT, ver puntos.LICENSE),
// sin React ni ciclo de cuadros propio: el tiempo lo lleva el motor de movimiento de Quimera.

export const VARIANTES = {
  base: ['default'],
  working: ['default', 'gyro'],
  reasoning: ['default', 'twins'],
  searching: ['default', 'lighthouse'],
  background: ['default', 'spiral'],
  retrying: ['default', 'surge'],
  compacting: ['default', 'squeeze', 'fuse'],
  waiting: ['default'],
} as const;

export type EstadoPuntos = keyof typeof VARIANTES;
export type Aspecto = EstadoPuntos | 'working-gyro' | 'reasoning-twins' | 'searching-lighthouse' | 'background-spiral'
  | 'retrying-surge' | 'compacting-squeeze' | 'compacting-fuse';

type P3 = [number, number, number];
const TAU = Math.PI * 2;
const DORADO = Math.PI * (3 - Math.sqrt(5));
const suave = (x: number) => (1 - Math.cos(Math.PI * x)) / 2;
const hash = (n: number) => { const s = Math.sin(n * 127.1) * 43758.5453; return s - Math.floor(s); };
const dist2 = (a: P3, b: P3) => (a[0] - b[0]) ** 2 + (a[1] - b[1]) ** 2 + (a[2] - b[2]) ** 2;

/** Los k puntos más cercanos a pts[i], el más cercano primero. */
export function cercanos(pts: P3[], i: number, k: number) {
  const idx: number[] = [], d: number[] = [], p = pts[i];
  for (let j = 0; j < pts.length; j++) {
    if (j === i) continue;
    const e = dist2(p, pts[j]);
    let en = idx.length;
    if (en === k) { if (e >= d[k - 1]) continue; en--; }
    while (en > 0 && d[en - 1] > e) { idx[en] = idx[en - 1]; d[en] = d[en - 1]; en--; }
    idx[en] = j; d[en] = e;
  }
  return idx;
}

/** Duración de una vuelta completa, en ms. */
const PERIODO: Record<Aspecto, number> = {
  base: 6500, working: 3000, 'working-gyro': 3000, reasoning: 6500, 'reasoning-twins': 6500,
  searching: 13000, 'searching-lighthouse': 13000, background: 13000, 'background-spiral': 13000,
  retrying: 13000, 'retrying-surge': 13000, compacting: 10000, 'compacting-squeeze': 10000,
  'compacting-fuse': 10000, waiting: 13000,
};

/** Un reloj por aspecto y velocidad, para que todos los orbes iguales vayan en fase. Cada salto se limita a 100 ms. */
const relojes = new Map<string, { t: number; ultimo: number }>();
export function reloj(clave: string, ahora: number, velocidad: number) {
  let r = relojes.get(clave);
  if (!r) relojes.set(clave, (r = { t: 0, ultimo: ahora }));
  if (ahora > r.ultimo) { r.t += Math.min(ahora - r.ultimo, 100) * velocidad; r.ultimo = ahora; }
  return r.t;
}

/** Resorte de 0 a 1: se pasa ~22 %, baja ~5 % y cae en 1 justo en x=1. */
const resorte = (x: number) => 1 - Math.exp(-4.5 * x) * Math.cos(3 * Math.PI * x) - x * Math.exp(-4.5);

/** Giro de Retrying: gira 2 s, frena 0,2 s, retrocede 60 % con resorte en 0,8 s y acelera 0,2 s. */
function rebobinar(t: number, w: number) {
  const P = 3200, k = Math.floor(t / P), u = t - k * P;
  const atras = 0.6 * 2100 * w, avance = 2200 * w;
  let a: number;
  if (u < 2000) a = u * w;
  else if (u < 2200) { const x = (u - 2000) / 200; a = (2000 + 200 * (x - (x * x) / 2)) * w; }
  else if (u < 3000) a = 2100 * w - atras * resorte((u - 2200) / 800);
  else { const x = (u - 3000) / 200; a = 2100 * w - atras + 100 * x * x * w; }
  return k * (avance - atras) + a;
}

function giro(aspecto: Aspecto, t: number) {
  if (aspecto === 'retrying') return rebobinar(2 * t, TAU / 9000);
  if (aspecto === 'retrying-surge') {
    const vueltas = t / 3250, u = vueltas - Math.floor(vueltas);
    return (Math.floor(vueltas) + (1 - (1 - u) ** 3)) * TAU;
  }
  return (t / PERIODO[aspecto]) * TAU;
}

/** Eje del anillo de Working: inclinado 30° hacia la vista y rotado 10°. */
const EJE_ANILLO: P3 = (() => {
  const inc = (30 * Math.PI) / 180, rot = (10 * Math.PI) / 180;
  return [-Math.sin(rot) * Math.cos(inc), Math.cos(rot) * Math.cos(inc), Math.sin(inc)];
})();
const TORSION = 1.4;
const INCLINACION_HAZ = (30 * Math.PI) / 180, ESTELA = Math.PI / 2;

// Searching: una lente salta entre puntos del frente; se desliza el primer 40 % y luego se queda.
const LENTE_MS = 1800, MOVER = 0.4, LENTE = 0.6;
function lugar(k: number): P3 {
  const phi = k * 2.45 + hash(k) * 1.5, theta = ((15 + 30 * hash(k + 0.5)) * Math.PI) / 180;
  return [Math.sin(theta) * Math.cos(phi), Math.sin(theta) * Math.sin(phi), Math.cos(theta)];
}
function lenteEn(t: number): P3 {
  const k = Math.floor(t / LENTE_MS), u = t / LENTE_MS - k;
  const e = u < MOVER ? (1 - Math.cos((u / MOVER) * Math.PI)) / 2 : 1;
  const a = lugar(k), b = lugar(k + 1);
  const v = a.map((ai, j) => ai + (b[j] - ai) * e) as P3, n = Math.hypot(v[0], v[1], v[2]);
  return v.map(vi => vi / n) as P3;
}

/** Reasoning: un salto cada SALTO ms a uno de los ALCANCE vecinos, con COLA puntos encendidos. */
const SALTO = 220, COLA = 5, ALCANCE = 24, CAMINO = 16;

/** Background · Spiral: ocho brazos de polo a polo. */
function brazos(cantidad: number): P3[] {
  const en = (lat: number, lon: number): P3 => [Math.cos(lat) * Math.cos(lon), Math.sin(lat), Math.cos(lat) * Math.sin(lon)];
  const g = Math.sqrt((4 * Math.PI) / cantidad), n = 8, paso = 0.6 * g;
  return Array.from({ length: n }, (_, m) => {
    const espacio = m ? m & -m : n;
    const lim = Math.min((85 * Math.PI) / 180, Math.acos(Math.min(1, (g * n) / (TAU * espacio))));
    const out: P3[] = [];
    for (let lat = -lim + ((m * 0.618) % 1) * paso; lat <= lim; lat += paso / Math.sqrt(1 + Math.cos(lat) ** 2))
      out.push(en(lat, (m / n) * TAU - lat));
    return out;
  }).flat();
}

/** Puntos sobre la esfera unidad: espiral de Fibonacci, u ocho brazos para Background · Spiral. */
export function distribuir(aspecto: Aspecto, cantidad: number): P3[] {
  if (aspecto === 'background-spiral') return brazos(cantidad);
  return Array.from({ length: cantidad }, (_, i) => {
    const y = 1 - (2 * (i + 0.5)) / cantidad, r = Math.sqrt(1 - y * y), th = i * DORADO;
    return [r * Math.cos(th), y, r * Math.sin(th)] as P3;
  });
}

export function aspectoDe(estado: EstadoPuntos, variante?: string): Aspecto {
  const propia = variante && variante !== 'default' && (VARIANTES[estado] as readonly string[]).includes(variante);
  return (propia ? `${estado}-${variante}` : estado) as Aspecto;
}

export type Punto = { x: number; y: number; r: number; a: number };

/**
 * Prepara un orbe de `tamano` px y devuelve `cuadro(t)`, que calcula dónde va cada punto en el
 * instante t (ms del reloj del aspecto). Es lógica pura: quien dibuja decide cómo pintarlos.
 */
export function prepararOrbe(aspecto: Aspecto, tamano: number, { inclinacion = 20, densidad = 1, grosor = 1 } = {}) {
  const dens = aspecto === 'background' ? 1 : 4;
  const cantidad = Math.max(8, Math.round(tamano * dens * densidad));
  const c = tamano / 2, R = c * 0.8, rs = (tamano / 64) ** 0.6 * (0.72 * Math.sqrt(4 / dens)) * grosor;
  const pts = distribuir(aspecto, cantidad);
  const razonando = (aspecto === 'reasoning' || aspecto === 'reasoning-twins') && pts.length > 1;
  const compactando = aspecto === 'compacting' || aspecto === 'compacting-fuse';
  const vecinos = razonando ? pts.map((_, i) => cercanos(pts, i, ALCANCE)) : [];
  const caminos: number[][] = Array.from({ length: aspecto === 'reasoning-twins' ? 2 : 1 }, () => []);
  let saltos = 0;
  const salida: Punto[] = pts.map(() => ({ x: 0, y: 0, r: 0, a: 0 }));

  function cuadro(t: number): Punto[] {
    const periodo = PERIODO[aspecto], yaw = giro(aspecto, t);
    const gyro = aspecto === 'working-gyro' ? (t / 5000) * TAU : null;
    const pitch = ((inclinacion + (gyro === null ? 0 : 10 * Math.cos(gyro))) * Math.PI) / 180;
    const roll = gyro === null ? 0 : (12 * Math.sin(gyro) * Math.PI) / 180, sr = Math.sin(roll), cr = Math.cos(roll);
    const sy = Math.sin(yaw), cy = Math.cos(yaw), st = Math.sin(pitch), ct = Math.cos(pitch);
    const frente = (k: number) => pts[k][1] * st + (-pts[k][0] * sy + pts[k][2] * cy) * ct;
    const encendido = new Map<number, number>();
    if (razonando) {
      const s = t / SALTO, n = Math.floor(s), f = s - n;
      if (!caminos[0].length) {
        const primero = [...pts.keys()].reduce((b, k) => (frente(k) > frente(b) ? k : b), 0);
        const lejos = (k: number) => frente(k) + dist2(pts[k], pts[primero]);
        caminos.forEach((c, w) => c.push(w ? [...pts.keys()].reduce((b, k) => (lejos(k) > lejos(b) ? k : b), 0) : primero));
      }
      saltos = Math.max(saltos, n - CAMINO);
      for (; saltos < n; saltos++) {
        caminos.forEach((camino, w) => {
          const recientes = camino.slice(-8), desde = camino[camino.length - 1];
          let mejor = -1, puntaje = -Infinity;
          const otro = aspecto === 'reasoning-twins' ? caminos[1 - w].at(-1) : undefined;
          vecinos[desde].forEach((k, j) => {
            const aparte = otro === undefined ? 0 : 1.2 * Math.min(Math.sqrt(dist2(pts[k], pts[otro])), 0.8);
            const sc = frente(k) + 0.35 * hash(saltos * 31 + j + w * 977) + aparte;
            if (!recientes.includes(k) && sc > puntaje) { puntaje = sc; mejor = k; }
          });
          camino.push(mejor < 0 ? vecinos[desde][0] : mejor);
          if (camino.length > CAMINO) camino.shift();
        });
      }
      const luz = (k: number | undefined, v: number) => { if (k !== undefined) encendido.set(k, Math.max(encendido.get(k) ?? 0, v)); };
      for (const camino of caminos)
        for (let j = COLA - 1; j >= 0; j--) luz(camino[camino.length - 1 - j], j === 0 ? suave(Math.min(1, f * 2)) : 1 - (j - 1 + f) / COLA);
    }
    // Waiting: un cometa da una vuelta cada 2 s en pantalla y baja de 70° N a 70° S cada 6 s.
    const cabeza = (t / 2000) * TAU + yaw, adelante = TAU / 2000 + TAU / periodo;
    const latCabeza = (tt: number) => ((70 * Math.PI) / 180) * (1 - 2 * ((tt % 6000) / 6000));
    const brillo = Math.min(1, 3 * Math.sin(Math.PI * ((t % 6000) / 6000)));
    const lente = aspecto === 'searching' ? lenteEn(t) : null;
    const tw = aspecto === 'working-gyro' ? 0.5 * Math.sin((t / 2600) * TAU) : aspecto === 'compacting-squeeze' ? Math.sin((t / 2600) * TAU) : 0;
    let barrido: { en: number; sostener: number } | null = null;
    if (compactando) {
      const u = (t % 2800) / 2800, s = (u - 0.7) / 0.3;
      const soltar = aspecto === 'compacting-fuse' ? (1 - s) ** 3
        : s < 0.45 ? 1 - 1.25 * suave(s / 0.45) : s < 0.7 ? -0.25 * (1 - (s - 0.45) / 0.25) ** 2 : 0;
      barrido = { en: -1.15 + 2.3 * Math.min(1, u / 0.7), sostener: u < 0.7 ? 1 : soltar };
    }

    pts.forEach(([x, y, z], i) => {
      const vuelta = yaw + TORSION * tw * y;
      const [ly, lc] = tw ? [Math.sin(vuelta), Math.cos(vuelta)] : [sy, cy];
      const z1 = -x * ly + z * lc;
      let vx = x * lc + z * ly, vy = y * ct - z1 * st;
      const vz = y * st + z1 * ct, d = (vz + 1) / 2;
      let r = (0.5 + 1.4 * d) * rs;
      let a = Math.max(0, (d - 0.3) / 0.7);
      if (lente) {
        const ang = Math.acos(Math.min(1, (vx * lente[0] + vy * lente[1] + vz * lente[2]) / Math.hypot(vx, vy, vz)));
        const w = ang < LENTE ? (1 - (ang / LENTE) ** 2) ** 2 : 0;
        a *= 1 - 0.55 * (1 - w);
        if (tamano <= 24) r *= 1 + 0.5 * w;
        if (w) {
          vx *= 1 + 0.12 * w; vy *= 1 + 0.12 * w;
          vx += (vx - lente[0]) * 0.35 * w; vy += (vy - lente[1]) * 0.35 * w;
          r *= 1 + 0.9 * w; a += (1 - a) * w;
        }
      }
      if (barrido) {
        const q = vx, w = Math.min(1, Math.max(0, (barrido.en - q) / 0.2)) * barrido.sostener;
        const k = aspecto === 'compacting' ? 1.5 : 1;
        vx *= 1 - 0.2 * k * w; vy *= 1 - 0.2 * k * w; r *= 1 - 0.3 * k * w;
        if (aspecto === 'compacting-fuse') {
          a *= 1 - 0.5 * w;
          const g = Math.exp(-(((q - barrido.en) / 0.08) ** 2)) * Math.max(0, barrido.sostener) * Math.min(1, d / 0.5);
          r *= 1 + 0.8 * g; a += (1 - a) * g;
        }
      }
      if (aspecto === 'working') {
        // Cada 1,7 s un anillo de luz baja por la esfera en 1,2 s; lo que pasó se encoge y luego se suelta.
        const u = t % 1700, en = 1.3 - 2.6 * suave(Math.min(1, u / 1200));
        const q = vx * EJE_ANILLO[0] + vy * EJE_ANILLO[1] + vz * EJE_ANILLO[2];
        const g = u < 1200 ? Math.exp(-(((q - en) / 0.2) ** 2)) : 0;
        r *= 1 + 0.6 * g; a += (1 - a) * g;
        const w = Math.min(1, Math.max(0, (q - en) / 0.2)) * (u < 1200 ? 1 : 1 - Math.min(1, 1.6 * ((u - 1200) / 800)));
        vx *= 1 - 0.08 * w; vy *= 1 - 0.08 * w; r *= 1 - 0.15 * w;
      }
      if (aspecto === 'searching-lighthouse') {
        // Un haz inclinado 30° gira cada 2,5 s con una estela de 90°, sobre una esfera al 50 %.
        a *= 0.5;
        const lr = Math.sin(INCLINACION_HAZ), lc2 = Math.cos(INCLINACION_HAZ);
        const travesia = vx * lc2 - vy * lr, hacia = -st * (vx * lr + vy * lc2) + ct * vz;
        const off = Math.atan2(travesia, hacia) - (((t / 2500) % 1) * TAU - Math.PI);
        const dphi = ((((off + Math.PI) % TAU) + TAU) % TAU) - Math.PI;
        const haz = dphi < 0 ? Math.max(0, 1 + dphi / ESTELA) : Math.exp(-((dphi / 0.45) ** 2));
        const g = haz * (0.25 + 0.75 * Math.min(1, Math.max(0, (d - 0.4) / 0.3)));
        r *= 1 + 0.6 * g; a += (1 - a) * g;
      }
      if (razonando) {
        const chispa = encendido.get(i) ?? 0;
        a *= 0.5;
        if (chispa) { r *= 1 + 0.8 * chispa; a += (1 - a) * chispa; }
      }
      if (aspecto === 'waiting') {
        const lat = Math.asin(y / (Math.hypot(x, y, z) || 1)), lon = Math.atan2(z, x);
        const off = Math.atan2(Math.sin(lon - cabeza), Math.cos(lon - cabeza)), largo = off * Math.cos(lat);
        const g = Math.exp(-(((lat - latCabeza(t + off / adelante)) / 0.28) ** 2)) * Math.exp(-((largo / (off * adelante > 0 ? 0.12 : 1)) ** 2));
        const w = brillo * g ** 0.6;
        a = a * 0.5 + (1 - a * 0.5) * w;
        r *= 1 + 1.1 * w;
      }
      if (roll) [vx, vy] = [vx * cr - vy * sr, vx * sr + vy * cr];
      const p = salida[i];
      p.x = c + vx * R; p.y = c - vy * R; p.r = Math.max(0.45, r); p.a = a;
    });
    return salida;
  }

  return { cantidad: pts.length, cuadro };
}
