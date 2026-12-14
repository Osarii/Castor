/**
 * Generador puro de cuadros de Tetris para el indicador de carga en curso.
 * Cada cuadro es un tablero plano: 0 vacío, 1..7 pieza, 8 línea limpiándose, 9 cierre.
 */
export type CuadrosTetris = number[][];
type Celda = [number, number];

const FORMAS: { id: number; rot: Celda[][] }[] = [
  { id: 1, rot: [[[0, 1], [1, 1], [2, 1], [3, 1]], [[2, 0], [2, 1], [2, 2], [2, 3]]] },
  { id: 2, rot: [[[0, 0], [1, 0], [0, 1], [1, 1]]] },
  { id: 3, rot: [[[1, 0], [0, 1], [1, 1], [2, 1]], [[1, 0], [1, 1], [2, 1], [1, 2]], [[0, 1], [1, 1], [2, 1], [1, 2]], [[1, 0], [0, 1], [1, 1], [1, 2]]] },
  { id: 4, rot: [[[1, 0], [2, 0], [0, 1], [1, 1]], [[0, 0], [0, 1], [1, 1], [1, 2]]] },
  { id: 5, rot: [[[0, 0], [1, 0], [1, 1], [2, 1]], [[1, 0], [0, 1], [1, 1], [0, 2]]] },
  { id: 6, rot: [[[0, 0], [0, 1], [1, 1], [2, 1]], [[1, 0], [2, 0], [1, 1], [1, 2]], [[0, 1], [1, 1], [2, 1], [2, 2]], [[1, 0], [1, 1], [0, 2], [1, 2]]] },
  { id: 7, rot: [[[2, 0], [0, 1], [1, 1], [2, 1]], [[1, 0], [1, 1], [1, 2], [2, 2]], [[0, 1], [1, 1], [2, 1], [0, 2]], [[0, 0], [1, 0], [1, 1], [1, 2]]] },
];

const PIEZAS = FORMAS.map(({ id, rot }) => ({
  id,
  rot: rot.map(celdas => {
    const izq = Math.min(...celdas.map(c => c[0]));
    const arr = Math.min(...celdas.map(c => c[1]));
    return celdas.map(([x, y]) => [x - izq, y - arr] as Celda);
  }),
}));

function choca(tablero: number[], celdas: Celda[], ox: number, oy: number, w: number, h: number): boolean {
  for (const [cx, cy] of celdas) {
    const x = ox + cx;
    const y = oy + cy;
    if (x < 0 || x >= w || y >= h) return true;
    if (y >= 0 && tablero[y * w + x]) return true;
  }
  return false;
}

function caer(tablero: number[], celdas: Celda[], ox: number, desde: number, w: number, h: number): number {
  let y = desde;
  while (!choca(tablero, celdas, ox, y + 1, w, h)) y++;
  return y;
}

function estampar(tablero: number[], celdas: Celda[], ox: number, oy: number, id: number, w: number): number[] {
  const sig = [...tablero];
  for (const [cx, cy] of celdas) {
    const y = oy + cy;
    if (y >= 0) sig[y * w + ox + cx] = id;
  }
  return sig;
}

function filasLlenas(tablero: number[], w: number, h: number): number[] {
  const filas: number[] = [];
  for (let r = 0; r < h; r++) {
    let llena = true;
    for (let c = 0; c < w; c++) {
      if (!tablero[r * w + c]) { llena = false; break; }
    }
    if (llena) filas.push(r);
  }
  return filas;
}

function colapsar(tablero: number[], filas: number[], w: number, h: number): number[] {
  const quedan: number[][] = [];
  for (let r = 0; r < h; r++) {
    if (filas.includes(r)) continue;
    quedan.push(tablero.slice(r * w, r * w + w));
  }
  const sig = new Array<number>((h - quedan.length) * w).fill(0);
  for (const fila of quedan) sig.push(...fila);
  return sig;
}

function puntuar(tablero: number[], lineas: number, w: number, h: number): number {
  const alturas: number[] = [];
  let huecos = 0;
  for (let c = 0; c < w; c++) {
    let tope = h;
    for (let r = 0; r < h; r++) {
      if (tablero[r * w + c]) { tope = r; break; }
    }
    alturas.push(h - tope);
    for (let r = tope + 1; r < h; r++) if (!tablero[r * w + c]) huecos++;
  }
  let pila = 0;
  let saltos = 0;
  for (let c = 0; c < w; c++) {
    pila += alturas[c];
    if (c) saltos += Math.abs(alturas[c] - alturas[c - 1]);
  }
  return -0.51 * pila + 0.76 * lineas - 0.36 * huecos - 0.18 * saltos;
}

function jugadas(tablero: number[], pieza: { id: number; rot: Celda[][] }, w: number, h: number) {
  const salida: { rot: number; x: number; y: number; valor: number }[] = [];
  for (let r = 0; r < pieza.rot.length; r++) {
    const celdas = pieza.rot[r];
    const anchoPieza = Math.max(...celdas.map(c => c[0]));
    for (let x = 0; x + anchoPieza < w; x++) {
      const y = caer(tablero, celdas, x, -4, w, h);
      const apoyado = estampar(tablero, celdas, x, y, pieza.id, w);
      const lineas = filasLlenas(apoyado, w, h);
      salida.push({ rot: r, x, y, valor: puntuar(colapsar(apoyado, lineas, w, h), lineas.length, w, h) });
    }
  }
  return salida.sort((a, b) => b.valor - a.valor);
}

function bolsa(): number[] {
  const orden = [0, 1, 2, 3, 4, 5, 6];
  for (let i = orden.length - 1; i > 0; i--) {
    const j = (Math.random() * (i + 1)) | 0;
    [orden[i], orden[j]] = [orden[j], orden[i]];
  }
  return orden;
}

export function generarCuadrosTetris(ancho = 8, alto = 16): CuadrosTetris {
  const w = Math.max(4, Math.round(ancho));
  const h = Math.max(6, Math.round(alto));
  const celdas = w * h;
  const cuadros: CuadrosTetris = [];
  let tablero = new Array<number>(celdas).fill(0);
  let cola: number[] = [];
  let colocadas = 0;
  let vivo = true;

  while (vivo && colocadas < 60 && cuadros.length < 900) {
    if (!cola.length) cola = bolsa();
    const pieza = PIEZAS[cola.shift()!];
    const opciones = jugadas(tablero, pieza, w, h);
    if (!opciones.length) break;

    const desliz = Math.max(0, colocadas - 10) * 0.06;
    const elegida = opciones[Math.random() < desliz ? Math.min(opciones.length - 1, 1 + ((Math.random() * 2) | 0)) : 0];
    const forma = pieza.rot[elegida.rot];
    const altura = Math.max(...forma.map(c => c[1])) + 1;

    for (let y = -altura; y <= elegida.y; y++) {
      if (y + altura <= 0) continue;
      cuadros.push(estampar(tablero, forma, elegida.x, y, pieza.id, w));
    }

    tablero = estampar(tablero, forma, elegida.x, elegida.y, pieza.id, w);
    if (forma.some(([, cy]) => elegida.y + cy < 0)) vivo = false;

    const filas = filasLlenas(tablero, w, h);
    if (filas.length) {
      const destello = [...tablero];
      for (const r of filas) for (let c = 0; c < w; c++) destello[r * w + c] = 8;
      cuadros.push(destello, [...tablero], destello);
      tablero = colapsar(tablero, filas, w, h);
      cuadros.push([...tablero], [...tablero]);
    }
    colocadas++;
  }

  const lleno = [...tablero];
  for (let r = h - 1; r >= 0; r--) {
    for (let c = 0; c < w; c++) lleno[r * w + c] = 9;
    cuadros.push([...lleno]);
  }
  const vacio = new Array<number>(celdas).fill(0);
  cuadros.push([...lleno], vacio, [...lleno], vacio, vacio);
  return cuadros;
}

/**
 * Genera cuadros de Tetris cuya altura llena coincide con `porcentaje` (0..100).
 * La base se construye apilando tetrominós reales (sin patrones repetitivos) y
 * las piezas nuevas caen suavemente en el borde superior del avance.
 */
export function generarCuadrosTetrisProgreso(ancho = 8, alto = 14, porcentaje = 50): CuadrosTetris {
  const w = Math.max(4, Math.round(ancho));
  const h = Math.max(6, Math.round(alto));
  const pct = Math.max(0, Math.min(100, porcentaje));
  const filasObjetivo = Math.round((pct / 100) * h);
  const filasBase = Math.max(0, filasObjetivo - 2);

  // Construye la base dejando que el bot apile piezas reales con bolsa aleatoria.
  const alturaOcupada = (t: number[]) => {
    for (let r = 0; r < h; r++) {
      for (let c = 0; c < w; c++) if (t[r * w + c]) return h - r;
    }
    return 0;
  };

  let base = new Array<number>(w * h).fill(0);
  let cola: number[] = [];
  let intentos = 0;
  while (alturaOcupada(base) < filasBase && intentos < 80) {
    if (!cola.length) cola = bolsa();
    const pieza = PIEZAS[cola.shift()!];
    const opciones = jugadas(base, pieza, w, h);
    if (!opciones.length) break;
    // Ligera variedad entre las mejores jugadas para que nunca se repita un patrón.
    const idx = Math.random() < 0.35 ? Math.min(opciones.length - 1, 1) : 0;
    const elegida = opciones[idx];
    const forma = pieza.rot[elegida.rot];
    if (elegida.y < h - filasBase) { intentos++; continue; }
    base = estampar(base, forma, elegida.x, elegida.y, pieza.id, w);
    intentos++;
  }

  const cuadros: CuadrosTetris = [];
  if (filasObjetivo >= h) {
    // Completa las filas superiores con piezas reales hasta el tope.
    let tope = [...base];
    for (let k = 0; k < 20 && alturaOcupada(tope) < h; k++) {
      if (!cola.length) cola = bolsa();
      const pieza = PIEZAS[cola.shift()!];
      const opciones = jugadas(tope, pieza, w, h);
      if (!opciones.length) break;
      const elegida = opciones[0];
      tope = estampar(tope, pieza.rot[elegida.rot], elegida.x, elegida.y, pieza.id, w);
    }
    for (let i = 0; i < tope.length; i++) if (!tope[i]) tope[i] = ((i % 7) + 1);
    cuadros.push(tope);
    return cuadros;
  }

  let tablero = [...base];
  const topePermitido = Math.max(0, h - filasObjetivo);

  for (let paso = 0; paso < 12 && cuadros.length < 280; paso++) {
    if (!cola.length) cola = bolsa();
    const pieza = PIEZAS[cola.shift()!];
    const opciones = jugadas(tablero, pieza, w, h);
    if (!opciones.length) break;

    const idx = Math.random() < 0.3 ? Math.min(opciones.length - 1, 1) : 0;
    const elegida = opciones[idx];
    const forma = pieza.rot[elegida.rot];
    const alturaPieza = Math.max(...forma.map(c => c[1])) + 1;

    if (elegida.y < topePermitido) {
      const filaBorrar = Math.min(h - 1, Math.max(0, h - filasObjetivo));
      const destello = [...tablero];
      for (let c = 0; c < w; c++) destello[filaBorrar * w + c] = 8;
      cuadros.push(destello, [...tablero], destello);
      tablero = [...base];
      cuadros.push([...tablero]);
      continue;
    }

    const inicioY = Math.max(-alturaPieza, topePermitido - 4);
    for (let y = inicioY; y <= elegida.y; y++) {
      if (y + alturaPieza <= 0) continue;
      cuadros.push(estampar(tablero, forma, elegida.x, y, pieza.id, w));
    }
    tablero = estampar(tablero, forma, elegida.x, elegida.y, pieza.id, w);
    cuadros.push([...tablero], [...tablero]);
  }

  return cuadros.length ? cuadros : [base];
}
