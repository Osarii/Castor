import { LIMITE_DICTADO, makeTimeline, palabraEn, phaseAt, resolver, vuelo, type Timeline } from './dictadoModelo';

export type FaseDictado = 'reposo' | 'abriendo' | 'oferta' | 'descargando' | 'escuchando' | 'transcribiendo' | 'listo';

export type RectPalabra = { x: number; y: number; ancho: number; alto: number };

export type Particula = {
  palabra: number;
  nacida: number;
  dur: number;
  x0: number;
  y0: number;
  cx: number;
  cy: number;
  x1: number;
  y1: number;
  tamano: number;
};

const RETRASO_INICIAL_CAJA = 140;
const PRIMERA_PALABRA_MODELO = 1400;

export function clamp01(valor: number): number {
  return valor < 0 ? 0 : valor > 1 ? 1 : valor;
}

export function suavizar(valor: number): number {
  const x = clamp01(valor);
  return x * x * (3 - 2 * x);
}

export function enModoCaja(fase: FaseDictado): boolean {
  return fase === 'abriendo' || fase === 'escuchando' || fase === 'transcribiendo' || fase === 'listo';
}

export function formatoTiempo(segundos: number): string {
  const acotado = Math.min(LIMITE_DICTADO, Math.max(0, Math.floor(segundos)));
  return `${Math.floor(acotado / 60)}:${String(acotado % 60).padStart(2, '0')}`;
}

export function textoEstadoCaja(fase: FaseDictado, segundos: number): string {
  if (fase === 'transcribiendo') return 'Transcribiendo…';
  if (fase === 'escuchando') return formatoTiempo(segundos);
  if (fase === 'abriendo') return '0:00';
  return '';
}

export function etiquetaBotonDictado(fase: FaseDictado): string {
  if (fase === 'escuchando') return 'Detener dictado';
  if (fase === 'transcribiendo') return 'Transcribiendo dictado';
  return 'Dictar con el micrófono';
}

export function unirTextoDictado(previo: string, dictado: string): string {
  return [previo.trimEnd(), dictado.trim()].filter(Boolean).join(' ');
}

export function timelineCaja(grabacion: Timeline, ahora: number, totalPalabras: number): Timeline {
  const desplazamiento = PRIMERA_PALABRA_MODELO - RETRASO_INICIAL_CAJA;
  return makeTimeline(grabacion.inicio, grabacion.finGrabacion, ahora - desplazamiento, totalPalabras);
}

export function estadoPalabra(ahora: number, inicioPalabra: number, reducido: boolean): { opacidad: number; desplazamientoY: number } {
  const aterrizaje = inicioPalabra + (reducido ? 0 : vuelo);
  const progreso = clamp01((ahora - aterrizaje + 100) / resolver);
  if (reducido) {
    return { opacidad: suavizar(progreso * 2), desplazamientoY: 0 };
  }
  if (progreso <= 0) return { opacidad: 0, desplazamientoY: 4 };
  const s = suavizar(progreso);
  return { opacidad: 0.25 + 0.75 * s, desplazamientoY: 4 * (1 - s) };
}

export function puntoCurva(particula: Particula, u: number): [number, number] {
  const t = clamp01(u);
  const q = t < 0.5 ? 4 * t * t * t : 1 - ((-2 * t + 2) ** 3) / 2;
  const a = 1 - q;
  return [
    a * a * particula.x0 + 2 * a * q * particula.cx + q * q * particula.x1,
    a * a * particula.y0 + 2 * a * q * particula.cy + q * q * particula.y1,
  ];
}

export function crearParticulasPalabra(
  indice: number,
  inicioPalabra: number,
  destino: RectPalabra,
  origenX: number,
  origenY: number,
  anchoCaja: number,
  largoPalabra: number,
  variante: 'glyph' | 'dots',
  azar: () => number = Math.random,
): Particula[] {
  const cantidad = Math.min(24, 10 + Math.round(largoPalabra * 1.8));
  const salida: Particula[] = [];
  const ancho = Math.max(4, destino.ancho);
  const alto = Math.max(8, destino.alto);
  for (let k = 0; k < cantidad; k++) {
    const x0 = origenX + (azar() - 0.5) * anchoCaja * 0.13;
    const y0 = origenY;
    const x1 = destino.x + azar() * ancho;
    const y1 = destino.y + alto * (0.15 + azar() * 0.7);
    salida.push({
      palabra: indice,
      nacida: inicioPalabra + azar() * 240,
      dur: 400 + azar() * 220,
      x0,
      y0,
      cx: (x0 + x1) / 2 + (azar() - 0.3) * 46,
      cy: Math.min(y0, y1) - 8 - azar() * 24,
      x1,
      y1,
      tamano: variante === 'glyph' ? 1.6 + azar() * 1.1 : 1.0 + azar() * 0.8,
    });
  }
  return salida;
}

export function centroMonticulo(ancho: number, segundos: number, quieto: boolean): number {
  if (quieto) return ancho * 0.52;
  return ancho * (0.52 + 0.035 * Math.sin(segundos * 0.9) + 0.02 * Math.sin(segundos * 2.3 + 1));
}

export function formaMonticulo(x: number, ancho: number, segundos: number, quieto: boolean, nivel: number): number {
  const c = centroMonticulo(ancho, segundos, quieto);
  const dx = Math.abs(x - c) / Math.max(1, ancho * 0.33);
  const tri = dx < 1 ? (1 - dx) ** 1.15 : 0;
  const gau = Math.exp(-(((x - c) / Math.max(1, ancho * 0.15)) ** 2));
  const so = quieto ? ancho * 0.08 : ancho * 0.1 * Math.sin(segundos * 1.3 + 1);
  const sec = 0.3 * Math.exp(-(((x - c - so) / Math.max(1, ancho * 0.06)) ** 2));
  const so2 = quieto ? -ancho * 0.12 : -ancho * 0.14 * Math.sin(segundos * 0.7 + 2);
  const tercer = quieto ? 0 : 0.22 * Math.max(0, Math.sin(segundos * 1.9)) * Math.exp(-(((x - c - so2) / Math.max(1, ancho * 0.05)) ** 2));
  const pulso = quieto
    ? 0.45
    : 0.28 + 0.72 * clamp01(nivel) * (0.82 + 0.12 * Math.sin(segundos * 8.3) + 0.06 * Math.sin(segundos * 11.3 + x * 0.035));
  return ((0.6 * tri + 0.4 * gau + sec + tercer) / 1.05) * pulso;
}

export function envolventeMonticulo(
  fase: ReturnType<typeof phaseAt>,
  ahora: number,
  timeline: Timeline,
  finVuelo: number,
): number {
  if (fase === 'escuchando') {
    return suavizar((ahora - timeline.inicio) / 450);
  }
  if (fase === 'transcribiendo') {
    return 1 - 0.72 * suavizar((ahora - timeline.finGrabacion) / 600);
  }
  if (fase === 'resolviendo') {
    const caida = Math.max(timeline.finGrabacion, finVuelo - 650);
    return 0.68 * (1 - 0.72 * suavizar((ahora - caida) / 700));
  }
  return 0.19 * (1 - suavizar((ahora - finVuelo) / 360));
}

export function duracionAnimacionCaja(timeline: Timeline, totalPalabras: number, reducido: boolean, ahora: number): number {
  if (totalPalabras <= 0) return 0;
  if (reducido) return 360;
  const ultima = palabraEn(timeline, totalPalabras - 1);
  return Math.max(420, ultima - ahora + vuelo + resolver + 300);
}
