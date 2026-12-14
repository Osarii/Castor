/**
 * Motor matemático del borde luminoso tipo píldora (portado al motor propio de Quimera).
 * Curvas cúbicas monótonas periódicas (Fritsch–Carlson) + muestreo uniforme por longitud de arco.
 */

export const CUADROS_BRILLO = 163;
export const CUADRO_INICIO_HOVER = 8;
/** Duración calmada por vuelta completa (segundos) para que el efecto no vaya apresurado. */
export const DURACION_BRILLO_DEFECTO = 8.5;

export type ParColoresBrillo = readonly [string, string];

const PISTAS = {
  blanco: [
    [0, 10], [12, 15], [20, 33], [30, 87], [40, 166], [48, 206], [56, 274], [62, 351],
    [66, 363], [70, 381], [80, 513], [88, 567], [96, 630], [104, 689], [110, 707],
    [124, 716], [140, 722], [152, 727],
  ],
  adelanto: [
    [0, 89], [16, 91], [24, 88], [32, 76], [40, 64], [48, 60], [56, 56], [64, 49],
    [72, 47], [80, 46], [88, 38], [96, 26], [110, 30], [140, 42], [148, 46], [152, 62],
    [156, 80], [160, 90],
  ],
  tinte: [
    [0, 1], [30, 1], [50, 0.85], [54, 0.7], [57, 0.9], [62, 0.5], [68, 0.45], [76, 0.7],
    [84, 0.22], [94, 0.1], [100, 0], [142, 0], [148, 0.3], [154, 0.75], [160, 1],
  ],
  destello: [
    [0, 0], [14, 0.05], [24, 0.5], [36, 1], [140, 1], [150, 0.6], [158, 0.15], [162, 0],
  ],
} satisfies Record<string, number[][]>;

const REPOSO = [
  [0, 1, 0, 0], [0.165, 1, 0, 0], [0.22, 0.8, 0.15, 0], [0.27, 0.62, 0.18, 0], [0.32, 0.48, 0.15, 0.05],
  [0.37, 0.38, 0.15, 0.07], [0.42, 0.28, 0.2, 0.1], [0.47, 0.2, 0.2, 0.1], [0.52, 0.15, 0.2, 0.08],
  [0.62, 0.1, 0.2, 0.05], [0.72, 0.07, 0.17, 0.03], [0.87, 0.03, 0.15, 0.02], [1.03, 0, 0.14, 0.01],
  [1.2, 0, 0.08, 0], [1.32, 0, 0, 0],
];

const INTENSO = [
  [0, 1.2, 0, 0], [0.31, 1.2, 0, 0], [0.37, 0.85, 0.05, 0.2], [0.42, 0.55, 0.05, 0.45], [0.47, 0.32, 0.15, 0.5],
  [0.52, 0.18, 0.3, 0.45], [0.57, 0.1, 0.4, 0.35], [0.62, 0.06, 0.55, 0.2], [0.67, 0.05, 0.45, 0.12],
  [0.72, 0.06, 0.25, 0.08], [0.77, 0.08, 0.1, 0.03], [0.82, 0.06, 0.07, 0.02], [0.88, 0.04, 0.05, 0],
  [0.99, 0.015, 0.01, 0], [1.07, 0, 0, 0],
];

const TINTE = [
  [-1.1, 0, 0, 0], [-0.96, 0, 0.27, 0], [-0.83, 0, 0.6, 0], [-0.69, 0, 0.95, 0], [-0.56, 0, 1, 0],
  [-0.43, 0, 1, 0.12], [-0.36, 0, 0.9, 0.3], [-0.3, 0, 0.5, 0.6], [-0.23, 0, 0.3, 0.8], [-0.165, 0.03, 0.05, 1],
  [0.23, 0.03, 0.05, 1], [0.3, 0, 0.15, 0.8], [0.36, 0, 0.3, 0.6], [0.43, 0, 0.45, 0.35], [0.5, 0, 0.55, 0.22],
  [0.56, 0, 0.45, 0.18], [0.69, 0, 0.37, 0.17], [0.83, 0, 0.33, 0.15], [0.96, 0, 0.17, 0.15], [1.09, 0, 0.17, 0.1],
  [1.36, 0, 0.12, 0.07], [1.62, 0, 0.07, 0.04], [2.15, 0, 0, 0],
];

function periodica(puntos: number[][], vuelta = 0) {
  const p = [
    ...puntos.slice(-2).map(([x, y]) => [x - CUADROS_BRILLO, y - vuelta]),
    ...puntos,
    ...puntos.slice(0, 2).map(([x, y]) => [x + CUADROS_BRILLO, y + vuelta]),
  ];
  const n = p.length;
  const h = p.slice(0, -1).map((q, i) => p[i + 1][0] - q[0]);
  const d = p.slice(0, -1).map((q, i) => (p[i + 1][1] - q[1]) / h[i]);
  const m = p.map((_, i) => {
    if (i === 0) return d[0];
    if (i === n - 1) return d[n - 2];
    if (d[i - 1] * d[i] <= 0) return 0;
    return (3 * (h[i - 1] + h[i])) / ((2 * h[i] + h[i - 1]) / d[i - 1] + (h[i] + 2 * h[i - 1]) / d[i]);
  });
  return (x: number) => {
    let i = 0;
    while (i < n - 2 && p[i + 1][0] <= x) i++;
    const t = (x - p[i][0]) / h[i];
    const t2 = t * t;
    const t3 = t2 * t;
    return (
      (2 * t3 - 3 * t2 + 1) * p[i][1] +
      (t3 - 2 * t2 + t) * h[i] * m[i] +
      (-2 * t3 + 3 * t2) * p[i + 1][1] +
      (t3 - t2) * h[i] * m[i + 1]
    );
  };
}

const CURVAS = {
  blanco: periodica(PISTAS.blanco, 720),
  adelanto: periodica(PISTAS.adelanto),
  tinte: periodica(PISTAS.tinte),
  destello: periodica(PISTAS.destello),
};

function sumarLuz(tabla: number[][], d: number, salida: number[], peso: number) {
  if (d <= tabla[0][0] || d >= tabla[tabla.length - 1][0]) return;
  let i = 1;
  while (tabla[i][0] < d) i++;
  const a = tabla[i - 1];
  const b = tabla[i];
  const t = (d - a[0]) / (b[0] - a[0]);
  for (let c = 1; c < 4; c++) salida[c - 1] += peso * (a[c] + (b[c] - a[c]) * t);
}

export interface GeometriaPildora {
  readonly perimetro: number;
  punto(s: number): [number, number];
  distanciaEnGrados(grados: number): number;
}

export function pildora(ancho: number, alto: number): GeometriaPildora {
  const r = Math.max(alto, 1) / 2;
  const largo = Math.max(ancho - alto, 0);
  const perimetro = 2 * largo + 2 * Math.PI * r;

  function punto(s: number): [number, number] {
    s = ((s % perimetro) + perimetro) % perimetro;
    if (s < largo / 2) return [s, -r];
    s -= largo / 2;
    if (s < Math.PI * r) return [largo / 2 + r * Math.sin(s / r), -r * Math.cos(s / r)];
    s -= Math.PI * r;
    if (s < largo) return [largo / 2 - s, r];
    s -= largo;
    if (s < Math.PI * r) return [-largo / 2 - r * Math.sin(s / r), r * Math.cos(s / r)];
    return [-largo / 2 + s - Math.PI * r, -r];
  }

  function distanciaEnGrados(grados: number) {
    const vuelta = Math.floor(grados / 360);
    const rad = ((grados - vuelta * 360) * Math.PI) / 180;
    const dx = Math.sin(rad);
    const dy = -Math.cos(rad);
    const t = Math.abs(dy) > 1e-9 ? r / Math.abs(dy) : Infinity;
    let s: number;
    if (Math.abs(t * dx) <= largo / 2) {
      const x = t * dx;
      s = dy < 0 ? (x >= 0 ? x : perimetro + x) : largo / 2 + Math.PI * r + (largo / 2 - x);
    } else {
      const ox = dx > 0 ? largo / 2 : -largo / 2;
      const k = dx * ox;
      const u = k + Math.sqrt(Math.max(0, k * k - ox * ox + r * r));
      const px = u * dx - ox;
      const py = u * dy;
      s = dx > 0 ? largo / 2 + r * Math.atan2(px, -py) : 1.5 * largo + Math.PI * r + r * Math.atan2(-px, py);
    }
    return s + vuelta * perimetro;
  }

  return { perimetro, punto, distanciaEnGrados };
}

export function parsearHex(valor: string, respaldo: readonly [number, number, number]): [number, number, number] {
  const coincidencia = /^#?([\da-f]{3}|[\da-f]{6})$/i.exec(valor.trim());
  if (!coincidencia) return [respaldo[0], respaldo[1], respaldo[2]];
  const limpio = coincidencia[1].length === 3 ? coincidencia[1].replace(/./g, '$&$&') : coincidencia[1];
  return [
    parseInt(limpio.slice(0, 2), 16),
    parseInt(limpio.slice(2, 4), 16),
    parseInt(limpio.slice(4, 6), 16),
  ];
}

function formaLuz(borde: GeometriaPildora, alto: number, cuadro: number, cual: 0 | 1) {
  const grados = (t: number) => CURVAS.blanco(t) + (cual ? CURVAS.adelanto(t) : 0);
  const angulo = grados(cuadro);
  const vel = Math.abs(borde.distanciaEnGrados(grados(cuadro + 0.5)) - borde.distanciaEnGrados(grados(cuadro - 0.5))) / alto;
  const extremos = 0.65 + 0.35 * Math.abs(Math.cos((angulo * Math.PI) / 180));
  return {
    s: borde.distanciaEnGrados(angulo),
    escala: extremos * (1 + 1.6 * vel),
    ganancia: 1 / (1 + (vel / 0.5) ** 4),
  };
}

export function pintarBordeBrillo(
  borde: GeometriaPildora,
  alto: number,
  cuadro: number,
  colorA: readonly [number, number, number],
  colorB: readonly [number, number, number],
): string {
  const acotar = (v: number) => Math.min(1, Math.max(0, v));
  const destello = acotar(CURVAS.destello(cuadro));
  const tinte = acotar(CURVAS.tinte(cuadro));
  const a = formaLuz(borde, alto, cuadro, 0);
  const b = formaLuz(borde, alto, cuadro, 1);
  const pasos = Math.ceil(borde.perimetro / (Math.max(alto, 1) / 20));
  const envolver = (d: number) => ((((d + borde.perimetro / 2) % borde.perimetro) + borde.perimetro) % borde.perimetro) - borde.perimetro / 2;

  const colores: string[] = [];
  const encendidos: boolean[] = [];
  const angulos: number[] = [];

  for (let i = 0; i <= pasos; i++) {
    const s = (i / pasos) * borde.perimetro;
    const [x, y] = borde.punto(s);
    angulos.push(i === pasos ? 360 : ((Math.atan2(x, -y) * 180) / Math.PI + 360) % 360);
    const c = [0, 0, 0];
    const dA = Math.abs(envolver(s - a.s)) / (alto * a.escala);
    sumarLuz(REPOSO, dA, c, (1 - destello) * a.ganancia);
    sumarLuz(INTENSO, dA, c, destello * a.ganancia);
    sumarLuz(TINTE, envolver(s - b.s) / (alto * b.escala), c, tinte * b.ganancia);
    const rgb = [0, 1, 2].map(k => Math.min(255, 255 * c[0] + colorA[k] * c[1] + colorB[k] * c[2]));
    const alfa = Math.max(...rgb) / 255;
    encendidos.push(alfa > 0.004);
    colores.push(alfa > 0.004 ? `rgb(${rgb.map(v => Math.round(v / alfa)).join(' ')} / ${alfa.toFixed(3)})` : 'transparent');
  }

  const paradas: string[] = [];
  for (let i = 0; i <= pasos; i++) {
    if (i === 0 || i === pasos || encendidos[i] || encendidos[i - 1] || encendidos[i + 1]) {
      paradas.push(`${colores[i]} ${angulos[i].toFixed(2)}deg`);
    }
  }
  return `conic-gradient(${paradas.join(',')})`;
}
