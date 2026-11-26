// Escena de faroles y paneles shoji (Kioto) dibujada con caracteres.
// No usa fotos: la luz se calcula por código y se traduce a la rampa ASCII.

const RAMPA = ' .:-=+*x%#&@';
export const CELDA_ANCHO = 6;
export const CELDA_ALTO = 10;

type Rgb = [number, number, number];
/** Luz de un punto: intensidad 0..1 y color. */
type Muestra = (x: number, y: number) => { luz: number; color: Rgb } | null;

export interface Farol {
  lienzo: HTMLCanvasElement;
  x: number;
  y: number;
  /** Segundos que tarda en encenderse desde que arranca la escena. */
  encendido: number;
  fase: number;
}

function azar(semilla: number) {
  let s = semilla >>> 0;
  return () => {
    s = (Math.imul(s, 1664525) + 1013904223) >>> 0;
    return s / 4294967296;
  };
}

function pintar(ancho: number, alto: number, escala: number, muestra: Muestra, respaldo?: string): HTMLCanvasElement {
  const lienzo = document.createElement('canvas');
  lienzo.width = Math.ceil(ancho * escala);
  lienzo.height = Math.ceil(alto * escala);
  const ctx = lienzo.getContext('2d');
  if (!ctx) return lienzo;
  ctx.scale(escala, escala);
  ctx.font = `700 ${CELDA_ALTO - 1}px 'JetBrains Mono', ui-monospace, monospace`;
  ctx.textBaseline = 'top';
  for (let y = 0; y < alto; y += CELDA_ALTO) {
    for (let x = 0; x < ancho; x += CELDA_ANCHO) {
      const m = muestra(x + CELDA_ANCHO / 2, y + CELDA_ALTO / 2);
      if (!m) continue;
      const letra = RAMPA[Math.min(RAMPA.length - 1, Math.floor(m.luz * RAMPA.length))];
      if (letra === ' ') continue;
      // Un velo oscuro bajo cada carácter separa la figura del azul.
      if (respaldo) {
        ctx.fillStyle = respaldo;
        ctx.fillRect(x, y, CELDA_ANCHO, CELDA_ALTO);
      }
      ctx.fillStyle = `rgba(${m.color[0]},${m.color[1]},${m.color[2]},${Math.min(1, 0.25 + m.luz).toFixed(2)})`;
      ctx.fillText(letra, x, y);
    }
  }
  return lienzo;
}

/** Cuerpo del farol: tapas, costillas, brillo central y borla. */
function farol(ancho: number, alto: number, rojo: boolean, escala: number, rnd: () => number): HTMLCanvasElement {
  const centro: Rgb = rojo ? [255, 176, 112] : [250, 232, 138];
  const borde: Rgb = rojo ? [176, 34, 20] : [190, 128, 48];
  const cx = ancho / 2;
  const cuerpoArriba = alto * 0.12;
  const cuerpoAlto = alto * 0.7;
  const cy = cuerpoArriba + cuerpoAlto / 2;
  return pintar(ancho, alto, escala, (x, y) => {
    const dx = Math.abs(x - cx);
    const v = (y - cy) / (cuerpoAlto / 2);
    if (y < cuerpoArriba) {
      if (y > alto * 0.05 && dx < ancho * 0.22) return { luz: 0.5, color: [120, 74, 44] };
      return dx < CELDA_ANCHO / 2 ? { luz: 0.3, color: [120, 100, 80] } : null;
    }
    if (Math.abs(v) <= 1) {
      // Perfil de barril: más angosto arriba y abajo.
      const mitad = (ancho / 2) * Math.sqrt(1 - 0.55 * v * v * v * v);
      if (dx > mitad) return null;
      const u = dx / mitad;
      const brillo = Math.max(0, 1 - Math.hypot(u * 0.85, v * 0.8));
      const costilla = Math.floor((y - cuerpoArriba) / CELDA_ALTO) % 3 === 2 ? 0.7 : 1;
      const marco = u > 0.88 || Math.abs(v) > 0.9 ? 1.25 : 1;
      const mezcla = Math.min(1, brillo * 1.5);
      return {
        luz: Math.min(0.99, (0.34 + brillo * 0.7 + (rnd() - 0.5) * 0.12) * costilla * marco),
        color: [0, 1, 2].map((i) => Math.round(borde[i] + (centro[i] - borde[i]) * mezcla)) as Rgb,
      };
    }
    const bajo = y - (cuerpoArriba + cuerpoAlto);
    if (bajo < alto * 0.06) return dx < ancho * 0.22 ? { luz: 0.5, color: [120, 74, 44] } : null;
    return dx < ancho * 0.07 + rnd() * 3 ? { luz: 0.25 + rnd() * 0.3, color: borde } : null;
  }, 'rgba(28,12,10,.5)');
}

/** Paredes shoji tenues y polvo de luz: la capa que no se mueve. */
export function fondoShoji(ancho: number, alto: number, escala: number): HTMLCanvasElement {
  const rnd = azar(7);
  return pintar(ancho, alto, escala, (x, y) => {
    const marco = x % 132 < CELDA_ANCHO * 2 || y % 190 < CELDA_ALTO;
    const liston = x % 44 < CELDA_ANCHO || y % 70 < CELDA_ALTO;
    const suelo = Math.max(0, y / alto - 0.35);
    if (marco) return { luz: 0.1, color: [92, 58, 48] };
    if (rnd() < 0.004) return { luz: 0.3 + rnd() * 0.4, color: [255, 206, 140] };
    if (liston) return { luz: 0.16 + rnd() * 0.1, color: [156, 86, 56] };
    return { luz: 0.1 + suelo * 0.3 + rnd() * 0.12, color: [150, 66, 42] };
  });
}

/** Reparte columnas de faroles por toda la ventana, siempre en el mismo sitio. */
export function faroles(ancho: number, alto: number, escala: number): Farol[] {
  const rnd = azar(11);
  const lista: Farol[] = [];
  let columna = 0;
  // La segunda columna queda centrada en la franja libre bajo el menú.
  for (let x = -66; x < ancho; x += 106, columna++) {
    let y = columna % 2 ? 40 + rnd() * 30 : -40;
    while (y < alto) {
      const w = Math.round((60 + rnd() * 48) / CELDA_ANCHO) * CELDA_ANCHO;
      const h = Math.round((w * (1.45 + rnd() * 0.35)) / CELDA_ALTO) * CELDA_ALTO;
      lista.push({
        lienzo: farol(w, h, rnd() < 0.28, escala, rnd),
        x: x + (108 - w) / 2 + (rnd() - 0.5) * 20,
        y,
        encendido: 0.3 + (y / alto) * 1.4 + (x / ancho) * 1.2,
        fase: rnd() * Math.PI * 2,
      });
      y += h + 20 + rnd() * 70;
    }
  }
  return lista;
}
