export const FRECUENCIA_VOZ = 16_000;
export const LIMITE_DICTADO = 60;
export type ModeloVoz = 'preciso' | 'rapido';

export function remuestrear(pcm: Float32Array, frecuencia: number) {
  if (frecuencia === FRECUENCIA_VOZ) return pcm;
  const paso = frecuencia / FRECUENCIA_VOZ;
  const salida = new Float32Array(Math.floor(pcm.length / paso));
  for (let i = 0; i < salida.length; i++) {
    const inicio = i * paso, fin = (i + 1) * paso;
    let suma = 0;
    for (let j = Math.floor(inicio); j < fin && j < pcm.length; j++) {
      suma += pcm[j] * (Math.min(j + 1, fin) - Math.max(j, inicio));
    }
    salida[i] = suma / paso;
  }
  return salida;
}

export type Timeline = {
  inicio: number;
  finGrabacion: number;
  textoDesde?: number;
  palabras: number;
  intervalo: number;
};
export const vuelo = 620;
export const resolver = 500;
const primeraPalabra = 1400;

export function makeTimeline(inicio: number, finGrabacion = inicio + LIMITE_DICTADO * 1000, textoDesde?: number, palabras = 0): Timeline {
  return { inicio, finGrabacion, textoDesde, palabras, intervalo: Math.min(300, 2400 / Math.max(1, palabras)) };
}

export function stopEarly(timeline: Timeline, ahora: number): Timeline {
  return { ...timeline, finGrabacion: Math.max(timeline.inicio, Math.min(ahora, timeline.finGrabacion)) };
}

export function phaseAt(timeline: Timeline, ahora: number) {
  if (ahora < timeline.finGrabacion) return 'escuchando';
  if (timeline.textoDesde === undefined) return 'transcribiendo';
  if (!timeline.palabras) return 'listo';
  const ultima = palabraEn(timeline, timeline.palabras - 1);
  return ahora < ultima + vuelo + resolver ? 'resolviendo' : 'listo';
}

export function palabraEn(timeline: Timeline, indice: number) {
  return (timeline.textoDesde ?? timeline.finGrabacion) + primeraPalabra + indice * timeline.intervalo;
}

export function clearSpan(palabras: number) {
  return palabras > 0 ? 400 + (palabras - 1) * 20 : 0;
}

export function errorMicrofono(error: unknown) {
  if (error instanceof DOMException) {
    if (error.name === 'NotAllowedError' || error.name === 'SecurityError') {
      return 'No se concedió acceso al micrófono. Puedes habilitarlo en Privacidad y seguridad › Micrófono.';
    }
    if (error.name === 'NotFoundError') return 'No se encontró un micrófono disponible.';
    if (error.name === 'NotReadableError') return 'El micrófono está ocupado o no se pudo abrir.';
  }
  return error instanceof Error ? error.message : String(error);
}
