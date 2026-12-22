import { azarFijo } from './escalonado';

const SIGNOS = 'abcdefghijklmnopqrstuvwxyz0123456789/<>*+=';

/** Letras completas, sin partir acentos combinados ni emojis. */
export function letrasDe(texto: string): string[] {
  if (typeof Intl.Segmenter !== 'function') return [...texto];
  return [...new Intl.Segmenter('es', { granularity: 'grapheme' }).segment(texto)].map(s => s.segment);
}

/** Texto a medio resolver: se fija de izquierda a derecha y conserva los espacios. */
export function textoMezclado(final: string, progreso: number, semilla: number) {
  if (progreso >= 1) return final;
  const letras = letrasDe(final), azar = azarFijo(semilla);
  const fijas = Math.floor(letras.length * Math.max(0, progreso));
  return letras.map((letra, i) => {
    const signo = SIGNOS[Math.floor(azar() * SIGNOS.length)];
    return i < fijas || !letra.trim() ? letra : signo;
  }).join('');
}

/** Agrupa por renglón según la altura de cada palabra. */
export function agruparRenglones<T>(palabras: readonly T[], alturaDe: (palabra: T) => number): T[][] {
  const renglones: T[][] = [];
  let altura = NaN;
  for (const palabra of palabras) {
    const actual = alturaDe(palabra);
    if (!renglones.length || Math.abs(actual - altura) > 2) { renglones.push([]); altura = actual; }
    renglones.at(-1)!.push(palabra);
  }
  return renglones;
}
