// Utilidad pura para derivar un título corto y legible a partir de texto dictado o escrito.

const MAX_LARGO_DEFECTO = 60;

const MULETILLAS: readonly RegExp[] = [
  /^(?:hola|buenas(?:\s+(?:tardes|noches|d[ií]as))?|buen\s+d[ií]a|buenos\s+d[ií]as|qu[eé]\s+tal)\b[,:;.\-–—\s]*/i,
  /^(?:mira|mire|oye|oiga|f[ií]jate\s+que|disculpa|perd[oó]n)\b[,:;.\-–—\s]*/i,
  /^(?:el\s+problema\s+es(?:\s+el\s+siguiente|\s+que)?|mi\s+problema\s+es(?:\s+el\s+siguiente|\s+que)?|el\s+tema\s+es(?:\s+el\s+siguiente|\s+que)?|lo\s+que\s+pasa\s+es(?:\s+que)?|resulta\s+que)\b[,:;.\-–—\s]*/i,
];

function quitarComillasEnvolventes(s: string): string {
  let out = s.trim();
  const pares: readonly [string, string][] = [
    ['"', '"'],
    ["'", "'"],
    ['«', '»'],
    ['“', '”'],
  ];
  let cambio = true;
  while (cambio && out.length >= 2) {
    cambio = false;
    for (const [abre, cierra] of pares) {
      if (out.startsWith(abre) && out.endsWith(cierra)) {
        out = out.slice(abre.length, out.length - cierra.length).trim();
        cambio = true;
      }
    }
  }
  return out;
}

function quitarMuletillas(s: string): string {
  let out = s;
  let cambio = true;
  while (cambio) {
    cambio = false;
    for (const re of MULETILLAS) {
      const siguiente = out.replace(re, '').trim();
      if (siguiente !== out && siguiente.length > 0) {
        out = siguiente;
        cambio = true;
      }
    }
  }
  return out;
}

function primeraFrase(s: string): string {
  const corte = s.search(/[.!?](?:\s|$)|;/);
  if (corte === -1) return s;
  const antes = s.slice(0, corte).trim();
  return antes.length > 0 ? antes : s;
}

function capitalizar(s: string): string {
  if (!s) return '';
  return s[0].toLocaleUpperCase('es') + s.slice(1);
}

/**
 * Convierte un texto libre (dictado o escrito) en un título corto de hasta `maxLen` caracteres.
 * - Limpia espacios, saltos de línea, comillas envolventes y muletillas iniciales.
 * - Toma la primera frase o cláusula.
 * - Corta siempre en límite de palabra y agrega «…» solo si quedó incompleto.
 * - Primera letra en mayúscula.
 */
export function tituloCorto(texto: string, maxLen = MAX_LARGO_DEFECTO): string {
  if (!texto) return '';
  const limite = Math.max(4, maxLen);

  // Normaliza saltos de línea y espacios múltiples.
  let limpio = texto.replace(/[\r\n\t]+/g, ' ').replace(/\s+/g, ' ').trim();
  if (!limpio) return '';

  limpio = quitarComillasEnvolventes(limpio);
  limpio = limpio.replace(/^["'«»“”]+/, '').trim();
  limpio = quitarMuletillas(limpio);
  limpio = primeraFrase(limpio);
  limpio = limpio.replace(/[,:;.\-–—\s]+$/, '').trim();

  if (!limpio) return '';

  limpio = capitalizar(limpio);
  if (limpio.length <= limite) return limpio;

  const presupuesto = limite - 1; // Reserva 1 carácter para «…»
  const recorte = limpio.slice(0, presupuesto);
  const ultimoEspacio = recorte.lastIndexOf(' ');

  let base = ultimoEspacio > 0 ? recorte.slice(0, ultimoEspacio) : recorte;
  base = base.replace(/[,:;.\-–—\s]+$/, '').trim();
  if (!base) base = recorte.trim();

  return `${base}…`;
}
