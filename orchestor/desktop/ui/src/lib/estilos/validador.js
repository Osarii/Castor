/**
 * @fileoverview Validador visual estático para comprobar si un bloque de CSS o HTML
 * generado por un agente de IA respeta los tokens y directivas de un Style Pack.
 */

import { normalizarHex } from './schema.js';

// Colores nombrados estándar CSS para normalizar a hex si se usan
const COLORES_NOMBRADOS = {
  white: '#ffffff',
  black: '#000000',
};

// Palabras clave de color que no representan violaciones de paleta
const PALABRAS_CLAVE_COLOR = new Set([
  'transparent',
  'currentcolor',
  'inherit',
  'initial',
  'unset',
  'none',
]);

/**
 * Convierte valores rgb(r, g, b) a hex #rrggbb
 * @param {string} rgbStr
 * @returns {string|null}
 */
function rgbAHex(rgbStr) {
  const match = rgbStr.match(/rgba?\s*\(\s*(\d{1,3})\s*,\s*(\d{1,3})\s*,\s*(\d{1,3})/i);
  if (!match) return null;
  const [_, r, g, b] = match;
  const toHex = (n) => Number(n).toString(16).padStart(2, '0');
  return `#${toHex(r)}${toHex(g)}${toHex(b)}`.toLowerCase();
}

/**
 * Valida un texto CSS o HTML generado contra los tokens de un Style Pack.
 * Comprueba:
 * 1. Colores fuera de la paleta permitida
 * 2. Radios fuera de la escala permitida
 * 3. Ancho máximo excedido
 * 4. Tipografías no autorizadas
 *
 * @param {string} cssOTexto
 * @param {import('./packs.js').StylePack} pack
 * @returns {{ cumple: boolean, incumplimientos: string[], estadisticas: { colores: number, radios: number, fuentes: number, anchos: number } }}
 */
export function validarCssVisual(cssOTexto, pack) {
  const incumplimientos = [];
  const stats = { colores: 0, radios: 0, fuentes: 0, anchos: 0 };

  if (!cssOTexto || typeof cssOTexto !== 'string' || cssOTexto.trim().length === 0) {
    return { cumple: true, incumplimientos: [], estadisticas: stats };
  }

  if (!pack || !pack.tokens) {
    return {
      cumple: false,
      incumplimientos: ['Style Pack no válido o sin tokens configurados.'],
      estadisticas: stats,
    };
  }

  const { colores, fuentes, radios, ancho_maximo } = pack.tokens;

  // Preparar conjunto de colores permitidos normalizados
  const coloresPermitidos = new Set(
    (colores?.permitidos || []).map((c) => normalizarHex(c))
  );

  // 1. Detección y validación de colores (hexadecimales y rgb)
  // Hexadecimales: #abc o #aabbcc
  const hexMatches = cssOTexto.match(/#[0-9a-fA-F]{3,8}\b/g) || [];
  for (const rawHex of hexMatches) {
    stats.colores += 1;
    const normalizado = normalizarHex(rawHex);
    if (!coloresPermitidos.has(normalizado)) {
      const msg = `Color no permitido detectado: "${rawHex}" (normalizado: ${normalizado}). Permitidos: ${(colores?.permitidos || []).join(', ')}.`;
      if (!incumplimientos.includes(msg)) {
        incumplimientos.push(msg);
      }
    }
  }

  // Colores rgb/rgba
  const rgbMatches = cssOTexto.match(/rgba?\s*\(\s*\d{1,3}\s*,\s*\d{1,3}\s*,\s*\d{1,3}(?:\s*,\s*[\d.]+%?\s*)?\)/gi) || [];
  for (const rawRgb of rgbMatches) {
    stats.colores += 1;
    const hex = rgbAHex(rawRgb);
    if (hex && !coloresPermitidos.has(hex)) {
      const msg = `Color RGB no permitido detectado: "${rawRgb}" (equivalente ${hex}). Permitidos: ${(colores?.permitidos || []).join(', ')}.`;
      if (!incumplimientos.includes(msg)) {
        incumplimientos.push(msg);
      }
    }
  }

  // 2. Detección y validación de radios de borde
  const radiosPermitidos = new Set(radios || []);
  // Regex para propiedades de border-radius
  const radiusPropRegex = /border(?:-(?:top|bottom)-(?:left|right))?-radius\s*:\s*([^;}"']+)/gi;
  let matchRadius;
  while ((matchRadius = radiusPropRegex.exec(cssOTexto)) !== null) {
    const valorCompleto = matchRadius[1].trim();
    // Extraer tokens que contengan px o rem o números puros
    const tokens = valorCompleto.split(/\s+/);
    for (const token of tokens) {
      stats.radios += 1;
      let pxValor = null;
      if (token === '0' || token === '0px') {
        pxValor = 0;
      } else if (token.endsWith('px')) {
        pxValor = parseFloat(token);
      } else if (token.endsWith('rem')) {
        // Asumiendo 1rem = 16px para conversión común
        pxValor = Math.round(parseFloat(token) * 16);
      }

      if (pxValor !== null && !Number.isNaN(pxValor)) {
        if (!radiosPermitidos.has(pxValor)) {
          const msg = `Radio de borde no permitido: ${pxValor}px (en "${token}"). La escala autorizada es: ${(radios || []).join(', ')}px.`;
          if (!incumplimientos.includes(msg)) {
            incumplimientos.push(msg);
          }
        }
      }
    }
  }

  // 3. Detección y validación de ancho máximo del contenedor
  if (typeof ancho_maximo === 'number' && ancho_maximo > 0) {
    const widthRegex = /(?:max-width|width)\s*:\s*(\d+(?:\.\d+)?)(px|rem)/gi;
    let matchWidth;
    while ((matchWidth = widthRegex.exec(cssOTexto)) !== null) {
      const numero = parseFloat(matchWidth[1]);
      const unidad = matchWidth[2].toLowerCase();
      let pxTotal = numero;
      if (unidad === 'rem') {
        pxTotal = Math.round(numero * 16);
      }
      stats.anchos += 1;
      if (pxTotal > ancho_maximo) {
        const msg = `Ancho de contenedor excedido: ${pxTotal}px supera el límite máximo autorizado de ${ancho_maximo}px.`;
        if (!incumplimientos.includes(msg)) {
          incumplimientos.push(msg);
        }
      }
    }
  }

  // 4. Detección y validación de fuentes tipográficas
  const fuentesPermitidasList = (fuentes?.permitidas || []).map((f) => f.trim().toLowerCase());
  const fontFamilyRegex = /font-family\s*:\s*([^;\r\n}]+)/gi;
  let matchFont;
  while ((matchFont = fontFamilyRegex.exec(cssOTexto)) !== null) {
    stats.fuentes += 1;
    let cadenaFuentes = matchFont[1].trim();
    // Si termina con comilla de cierre de un atributo style="...", recortarla
    if (cadenaFuentes.endsWith('"') && !cadenaFuentes.startsWith('"')) {
      cadenaFuentes = cadenaFuentes.slice(0, -1).trim();
    }
    // Dividir por comas, e.g. "'Comic Sans MS', cursive"
    const familias = cadenaFuentes
      .split(',')
      .map((f) => f.trim().replace(/^['"\s]+|['"\s]+$/g, '').toLowerCase())
      .filter((f) => f.length > 0);

    for (const fam of familias) {
      // Si la familia no se encuentra en las permitidas
      const permitida = fuentesPermitidasList.some(
        (permitida) => fam === permitida || permitida.includes(fam) || fam.includes(permitida)
      );

      if (!permitida) {
        const msg = `Familia tipográfica no permitida: "${fam}". Permitidas por el pack: ${(fuentes?.permitidas || []).join(', ')}.`;
        if (!incumplimientos.includes(msg)) {
          incumplimientos.push(msg);
        }
      }
    }
  }

  return {
    cumple: incumplimientos.length === 0,
    incumplimientos,
    estadisticas: stats,
  };
}
