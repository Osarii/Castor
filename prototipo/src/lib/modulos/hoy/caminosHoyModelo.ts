import { viga } from '$lib/ui/orbe/figura';

type Punto = [number, number];
/** Tramo de color plano. `tono` elige entre los tres rojos y `espera` atrasa su parpadeo. */
export interface TramoCamino { puntos: Punto[]; tono: number; espera: number }

export interface MedidasCaminos {
  ancho: number;
  alto: number;
  /** Centro y tamaño del cuadro donde se dibuja la figura del proyecto. */
  figura: { x: number; y: number; lado: number };
  texto: { x: number; ancho: number; alto: number };
  lados: number;
}

const ARRIBA = -Math.PI / 2;
/** Por debajo de este ancho la segunda figura le quitaría lugar al texto. */
export const ANCHO_GEMELA = 640;
export const apotema = (lado: number, lados: number) => lado / 2 * Math.cos(Math.PI / lados) * .94;

/** Borde del polígono a la altura `y`, medido desde su centro: positivo a la derecha y negativo a la izquierda. */
function borde(lados: number, radio: number, y: number, sentido: 1 | -1) {
  let x = Infinity;
  for (let i = 0; i < lados; i++) {
    const a = ARRIBA + Math.PI * 2 / lados * i, c = Math.cos(a) * sentido;
    if (c > 1e-6) x = Math.min(x, (radio - y * Math.sin(a)) / c);
  }
  return x * sentido;
}

/** Los caminos nacen en la figura, rodean el texto y arman la figura siguiente en el borde derecho. */
export function caminosPortada({ ancho, alto, figura, texto, lados }: MedidasCaminos): TramoCamino[] {
  const radio = apotema(figura.lado, lados), grosor = Math.max(7, radio * .11), corte = Math.max(4, radio * .055);
  if (!(radio > 0) || !(ancho > 0)) return [];
  const gemela = ancho >= ANCHO_GEMELA, centro = ancho + radio * .35;
  // Con un texto alto los caminos se abren lo justo para no taparlo.
  const falta = texto.alto / 2 + 14 + grosor - radio, tope = Math.max(0, Math.min(figura.y, alto - figura.y) - 4 - radio);
  // Un desvío de pocos píxeles parecería un error: o va recto o se nota.
  const salto = falta <= 10 ? 0 : Math.min(tope, Math.max(18, falta)), inclinado = salto / Math.sqrt(3);
  const tramos: TramoCamino[] = [];

  for (const sentido of [-1, 1] as const) {
    const fuera = radio * sentido, dentro = (radio - grosor) * sentido;
    const inicio = (y: number) => figura.x + borde(lados, radio, y, 1) + corte;
    const final = (y: number) => gemela ? centro + borde(lados, radio, y, -1) - corte : ancho + corte;
    const linea = (y: number, dy: number, corrido = 0): Punto[] => {
      const a = inicio(y), b = final(y);
      if (salto < 1) return [[a, figura.y + y], [b, figura.y + y]];
      const sube = Math.max(a, texto.x - inclinado - 12) + corrido, baja = Math.max(sube + inclinado * 2, Math.min(b - inclinado, texto.x + texto.ancho + 12)) - corrido;
      return [[a, figura.y + y], [sube, figura.y + y], [sube + inclinado, figura.y + y + dy],
        ...(gemela ? [[baja, figura.y + y + dy], [baja + inclinado, figura.y + y], [Math.max(b, baja + inclinado), figura.y + y]] as Punto[] : [[b, figura.y + y + dy]] as Punto[])];
    };
    // El canto interior dobla corrido para que el camino conserve su grosor en la curva.
    const dy = salto * sentido;
    tramos.push({ puntos: [...linea(fuera, dy), ...linea(dentro, dy, grosor / Math.sqrt(3)).reverse()], tono: sentido < 0 ? 2 : 1, espera: 0 });
  }
  if (gemela) for (const [vuelta, escala] of [1, .56, .29].entries()) {
    for (let i = 0; i < lados; i++) {
      const puntos = viga(lados, ARRIBA, i).map(([x, y]): Punto => [centro + x * radio * escala, figura.y + y * radio * escala]);
      if (puntos.some(([x]) => x < ancho)) tramos.push({ puntos, tono: (i + vuelta) % 3, espera: 260 + vuelta * 160 });
    }
  }
  return tramos;
}

const suave = (k: number) => k * k * (3 - 2 * k);
const CICLO = 2400, ENTRADA = 500;
export const ENTRADA_CAMINO = ENTRADA;
/** Tiempo que tardan en recogerse hacia la figura o en crecer desde ella. */
export const DURACION_RECORRIDO = 600;
export const recorrido = (ms: number) => suave(Math.min(1, Math.max(0, ms / DURACION_RECORRIDO)));
/** Parpadeo lento, al mismo ritmo que la fase que falló. Sin movimiento quedan quietos y completos. */
export function alfaCamino(ms: number | null, espera: number) {
  if (ms === null) return 1;
  const t = ms - espera - ENTRADA;
  if (t <= 0) return 0;
  return suave(Math.min(1, t / ENTRADA)) * (1 - .65 * suave(.5 - .5 * Math.cos((ms - espera) / CICLO * Math.PI * 2)));
}
