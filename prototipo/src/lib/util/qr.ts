// Generador local de código QR (ISO/IEC 18004, Versión 3, corrección L, 29×29).
// Funciona completamente sin red ni servicios externos (capacidad hasta 53 bytes).

const TAMANO = 29;
const DATOS_BYTES = 55;
const EC_BYTES = 15;

// Tablas de exponenciales y logaritmos en GF(256) con polinomio primitivo 0x11D.
const EXP = new Uint8Array(512);
const LOG = new Uint8Array(256);
(() => {
  let x = 1;
  for (let i = 0; i < 255; i++) {
    EXP[i] = x;
    LOG[x] = i;
    x <<= 1;
    if (x & 0x100) x ^= 0x11d;
  }
  for (let i = 255; i < 512; i++) EXP[i] = EXP[i - 255];
})();

function gfMul(a: number, b: number): number {
  if (a === 0 || b === 0) return 0;
  return EXP[LOG[a] + LOG[b]];
}

function polinomioGenerador(grado: number): Uint8Array {
  let poly: Uint8Array = new Uint8Array([1]);
  for (let i = 0; i < grado; i++) {
    const sig = new Uint8Array(poly.length + 1);
    const factor = EXP[i];
    for (let j = 0; j < poly.length; j++) {
      sig[j] ^= poly[j];
      sig[j + 1] ^= gfMul(poly[j], factor);
    }
    poly = sig;
  }
  return poly;
}

function reedSolomon(datos: Uint8Array, ecLen: number): Uint8Array {
  const gen = polinomioGenerador(ecLen);
  const res = new Uint8Array(ecLen);
  for (const byte of datos) {
    const factor = byte ^ res[0];
    res.copyWithin(0, 1);
    res[ecLen - 1] = 0;
    for (let j = 0; j < ecLen; j++) {
      res[j] ^= gfMul(gen[j + 1], factor);
    }
  }
  return res;
}

function codificarDatos(texto: string): Uint8Array {
  const crudos = new TextEncoder().encode(texto).slice(0, DATOS_BYTES - 2);
  const bits: number[] = [];
  const empujar = (val: number, n: number) => {
    for (let i = n - 1; i >= 0; i--) bits.push((val >> i) & 1);
  };

  // Modo byte (0100) + longitud en 8 bits + contenido
  empujar(0b0100, 4);
  empujar(crudos.length, 8);
  for (const b of crudos) empujar(b, 8);

  // Terminador (hasta 4 ceros) y relleno a múltiplo de 8
  const maxBits = DATOS_BYTES * 8;
  for (let i = 0; i < 4 && bits.length < maxBits; i++) bits.push(0);
  while (bits.length % 8 !== 0) bits.push(0);

  const bytes = new Uint8Array(DATOS_BYTES);
  const usados = bits.length / 8;
  for (let i = 0; i < usados; i++) {
    let v = 0;
    for (let b = 0; b < 8; b++) v = (v << 1) | bits[i * 8 + b];
    bytes[i] = v;
  }
  const relleno = [0xec, 0x11];
  for (let i = usados; i < DATOS_BYTES; i++) {
    bytes[i] = relleno[(i - usados) % 2];
  }
  return bytes;
}

function bitsFormatoL0(): number {
  const d = 0b01000; // EC L (01) + máscara 0 (000)
  let rem = d << 10;
  for (let i = 14; i >= 10; i--) {
    if ((rem >> i) & 1) rem ^= 0x537 << (i - 10);
  }
  return ((d << 10) | rem) ^ 0x5412;
}

/** Genera una matriz booleana 29×29 (true = módulo oscuro) para un texto corto. */
export function generarMatrizQr(texto: string): boolean[][] {
  const matriz: boolean[][] = Array.from({ length: TAMANO }, () => Array(TAMANO).fill(false));
  const reservado: boolean[][] = Array.from({ length: TAMANO }, () => Array(TAMANO).fill(false));

  const fijar = (r: number, c: number, oscuro: boolean) => {
    if (r < 0 || r >= TAMANO || c < 0 || c >= TAMANO) return;
    matriz[r][c] = oscuro;
    reservado[r][c] = true;
  };

  // Patrones de búsqueda (esquinas superior izquierda, superior derecha, inferior izquierda)
  const patronBusqueda = (r0: number, c0: number) => {
    for (let r = -1; r <= 7; r++) {
      for (let c = -1; c <= 7; c++) {
        const dentro = r >= 0 && r <= 6 && c >= 0 && c <= 6;
        const borde = r === 0 || r === 6 || c === 0 || c === 6;
        const centro = r >= 2 && r <= 4 && c >= 2 && c <= 4;
        fijar(r0 + r, c0 + c, dentro && (borde || centro));
      }
    }
  };
  patronBusqueda(0, 0);
  patronBusqueda(0, TAMANO - 7);
  patronBusqueda(TAMANO - 7, 0);

  // Patrón de alineación (Versión 3: centro en 22, 22)
  for (let r = -2; r <= 2; r++) {
    for (let c = -2; c <= 2; c++) {
      const oscuro = Math.max(Math.abs(r), Math.abs(c)) !== 1;
      fijar(22 + r, 22 + c, oscuro);
    }
  }

  // Patrones de sincronización (fila 6 y columna 6)
  for (let i = 8; i < TAMANO - 8; i++) {
    fijar(6, i, i % 2 === 0);
    fijar(i, 6, i % 2 === 0);
  }

  // Módulo oscuro fijo (4*V + 9, 8) -> (21, 8)
  fijar(21, 8, true);

  // Reservar áreas de formato
  for (let i = 0; i <= 8; i++) {
    if (i !== 6) {
      reservado[8][i] = true;
      reservado[i][8] = true;
    }
  }
  for (let i = 0; i < 8; i++) reservado[8][TAMANO - 1 - i] = true;
  for (let i = 0; i < 7; i++) reservado[TAMANO - 1 - i][8] = true;

  // Combinar datos + corrección de errores
  const datos = codificarDatos(texto);
  const ec = reedSolomon(datos, EC_BYTES);
  const flujo = new Uint8Array(DATOS_BYTES + EC_BYTES);
  flujo.set(datos, 0);
  flujo.set(ec, DATOS_BYTES);

  // Colocar bits en zigzag aplicando máscara 0: (r + c) % 2 === 0
  let bitIdx = 0;
  let subiendo = true;
  for (let col = TAMANO - 1; col > 0; col -= 2) {
    if (col === 6) col--;
    for (let paso = 0; paso < TAMANO; paso++) {
      const fila = subiendo ? TAMANO - 1 - paso : paso;
      for (const c of [col, col - 1]) {
        if (reservado[fila][c]) continue;
        const byteIdx = bitIdx >> 3;
        const bit = byteIdx < flujo.length ? (flujo[byteIdx] >> (7 - (bitIdx & 7))) & 1 : 0;
        const mascara = (fila + c) % 2 === 0 ? 1 : 0;
        matriz[fila][c] = (bit ^ mascara) === 1;
        bitIdx++;
      }
    }
    subiendo = !subiendo;
  }

  // Escribir bits de formato (EC L + máscara 0)
  const fmt = bitsFormatoL0();
  const bitFmt = (i: number) => ((fmt >> i) & 1) === 1;
  const coordsA: [number, number][] = [
    [8, 0], [8, 1], [8, 2], [8, 3], [8, 4], [8, 5], [8, 7], [8, 8],
    [7, 8], [5, 8], [4, 8], [3, 8], [2, 8], [1, 8], [0, 8],
  ];
  const coordsB: [number, number][] = [
    [TAMANO - 1, 8], [TAMANO - 2, 8], [TAMANO - 3, 8], [TAMANO - 4, 8],
    [TAMANO - 5, 8], [TAMANO - 6, 8], [TAMANO - 7, 8],
    [8, TAMANO - 8], [8, TAMANO - 7], [8, TAMANO - 6], [8, TAMANO - 5],
    [8, TAMANO - 4], [8, TAMANO - 3], [8, TAMANO - 2], [8, TAMANO - 1],
  ];
  for (let i = 0; i < 15; i++) {
    const oscuro = bitFmt(14 - i);
    matriz[coordsA[i][0]][coordsA[i][1]] = oscuro;
    matriz[coordsB[i][0]][coordsB[i][1]] = oscuro;
  }

  return matriz;
}
