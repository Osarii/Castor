/**
 * @fileoverview Validador visual estático para comprobar si un bloque de CSS o HTML
 * generado por un agente de IA respeta los tokens y directivas de un Style Pack.
 *
 * Valida:
 * 1. Colores hexadecimales (#rgb, #rrggbb, #rrggbbaa)
 * 2. Colores nombrados (red, blue, etc., tratando transparent, inherit, currentColor y none como válidos)
 * 3. Colores funcionales rgb(), rgba(), hsl(), hsla()
 * 4. Radios de borde fuera de la escala
 * 5. Ancho máximo excedido
 * 6. Tipografías no autorizadas (tanto en font-family como en la abreviatura font:)
 */

import { normalizarHex } from './schema.js';
import { PACKS_SP_MAP } from './sp/compilar.js';

// Palabras clave de color válidas que no representan violaciones de paleta
export const PALABRAS_CLAVE_COLOR = new Set([
  'transparent',
  'currentcolor',
  'inherit',
  'initial',
  'unset',
  'none',
]);

// Mapa exhaustivo de nombres de color CSS estándar a su representación hexadecimal #rrggbb
export const COLORES_NOMBRADOS_CSS = Object.freeze({
  aliceblue: '#f0f8ff',
  antiquewhite: '#faebd7',
  aqua: '#00ffff',
  aquamarine: '#7fffd4',
  azure: '#f0ffff',
  beige: '#f5f5dc',
  bisque: '#ffe4c4',
  black: '#000000',
  blanchedalmond: '#ffebcd',
  blue: '#0000ff',
  blueviolet: '#8a2be2',
  brown: '#a52a2a',
  burlywood: '#deb887',
  cadetblue: '#5f9ea0',
  chartreuse: '#7fff00',
  chocolate: '#d2691e',
  coral: '#ff7f50',
  cornflowerblue: '#6495ed',
  cornsilk: '#fff8dc',
  crimson: '#dc143c',
  cyan: '#00ffff',
  darkblue: '#00008b',
  darkcyan: '#008b8b',
  darkgoldenrod: '#b8860b',
  darkgray: '#a9a9a9',
  darkgreen: '#006400',
  darkgrey: '#a9a9a9',
  darkkhaki: '#bdb76b',
  darkmagenta: '#8b008b',
  darkolivegreen: '#556b2f',
  darkorange: '#ff8c00',
  darkorchid: '#9932cc',
  darkred: '#8b0000',
  darksalmon: '#e9967a',
  darkseagreen: '#8fbc8f',
  darkslateblue: '#483d8b',
  darkslategray: '#2f4f4f',
  darkslategrey: '#2f4f4f',
  darkturquoise: '#00ced1',
  darkviolet: '#9400d3',
  deeppink: '#ff1493',
  deepskyblue: '#00bfff',
  dimgray: '#696969',
  dimgrey: '#696969',
  dodgerblue: '#1e90ff',
  firebrick: '#b22222',
  floralwhite: '#fffaf0',
  forestgreen: '#228b22',
  fuchsia: '#ff00ff',
  gainsboro: '#dcdcdc',
  ghostwhite: '#f8f8ff',
  gold: '#ffd700',
  goldenrod: '#daa520',
  gray: '#808080',
  green: '#008000',
  greenyellow: '#adff2f',
  grey: '#808080',
  honeydew: '#f0fff0',
  hotpink: '#ff69b4',
  indianred: '#cd5c5c',
  indigo: '#4b0082',
  ivory: '#fffff0',
  khaki: '#f0e68c',
  lavender: '#e6e6fa',
  lavenderblush: '#fff0f5',
  lawngreen: '#7cfc00',
  lemonchiffon: '#fffacd',
  lightblue: '#add8e6',
  lightcoral: '#f08080',
  lightcyan: '#e0ffff',
  lightgoldenrodyellow: '#fafad2',
  lightgray: '#d3d3d3',
  lightgreen: '#90ee90',
  lightgrey: '#d3d3d3',
  lightpink: '#ffb6c1',
  lightsalmon: '#ffa07a',
  lightseagreen: '#20b2aa',
  lightskyblue: '#87cefa',
  lightslategray: '#778899',
  lightslategrey: '#778899',
  lightsteelblue: '#b0c4de',
  lightyellow: '#ffffe0',
  lime: '#00ff00',
  limegreen: '#32cd32',
  linen: '#faf0e6',
  magenta: '#ff00ff',
  maroon: '#800000',
  mediumaquamarine: '#66cdaa',
  mediumblue: '#0000cd',
  mediumorchid: '#ba55d3',
  mediumpurple: '#9370db',
  mediumseagreen: '#3cb371',
  mediumslateblue: '#7b68ee',
  mediumspringgreen: '#00fa9a',
  mediumturquoise: '#48d1cc',
  mediumvioletred: '#c71585',
  midnightblue: '#191970',
  mintcream: '#f5fffa',
  mistyrose: '#ffe4b5',
  moccasin: '#ffe4b5',
  navajowhite: '#ffdead',
  navy: '#000080',
  oldlace: '#fdf5e6',
  olive: '#808000',
  olivedrab: '#6b8e23',
  orange: '#ffa500',
  orangered: '#ff4500',
  orchid: '#da70d6',
  palegoldenrod: '#eee8aa',
  palegreen: '#98fb98',
  paleturquoise: '#afeeee',
  palevioletred: '#db7093',
  papayawhip: '#ffefd5',
  peachpuff: '#ffdab9',
  peru: '#cd853f',
  pink: '#ffc0cb',
  plum: '#dda0dd',
  powderblue: '#b0e0e6',
  purple: '#800080',
  rebeccapurple: '#663399',
  red: '#ff0000',
  rosybrown: '#bc8f8f',
  royalblue: '#4169e1',
  saddlebrown: '#8b4513',
  salmon: '#fa8072',
  sandybrown: '#f4a460',
  seagreen: '#2e8b57',
  seashell: '#fff5ee',
  sienna: '#a0522d',
  silver: '#c0c0c0',
  skyblue: '#87ceeb',
  slateblue: '#6a5acd',
  slategray: '#708090',
  slategrey: '#708090',
  snow: '#fffafa',
  springgreen: '#00ff7f',
  steelblue: '#4682b4',
  tan: '#d2b48c',
  teal: '#008080',
  thistle: '#d8bfd8',
  tomato: '#ff6347',
  turquoise: '#40e0d0',
  violet: '#ee82ee',
  wheat: '#f5deb3',
  white: '#ffffff',
  whitesmoke: '#f5f5f5',
  yellow: '#ffff00',
  yellowgreen: '#9acd32',
});

/**
 * Convierte valores rgb(r, g, b) o rgba(...) a hex #rrggbb.
 * Soporta sintaxis con comas y sintaxis moderna con espacios.
 * @param {string} rgbStr
 * @returns {string|null}
 */
export function rgbAHex(rgbStr) {
  // Con comas: rgb(255, 0, 0)
  const matchComas = rgbStr.match(/rgba?\s*\(\s*(\d{1,3})\s*,\s*(\d{1,3})\s*,\s*(\d{1,3})/i);
  if (matchComas) {
    const [_, r, g, b] = matchComas;
    const toHex = (n) => Math.min(255, Math.max(0, Number(n))).toString(16).padStart(2, '0');
    return `#${toHex(r)}${toHex(g)}${toHex(b)}`.toLowerCase();
  }

  // Con espacios: rgb(255 0 0)
  const matchEspacios = rgbStr.match(/rgba?\s*\(\s*(\d{1,3})\s+(\d{1,3})\s+(\d{1,3})/i);
  if (matchEspacios) {
    const [_, r, g, b] = matchEspacios;
    const toHex = (n) => Math.min(255, Math.max(0, Number(n))).toString(16).padStart(2, '0');
    return `#${toHex(r)}${toHex(g)}${toHex(b)}`.toLowerCase();
  }

  return null;
}

/**
 * Convierte valores hsl(h, s%, l%) o hsla(...) a hex #rrggbb.
 * @param {string} hslStr
 * @returns {string|null}
 */
export function hslAHex(hslStr) {
  const match = hslStr.match(/hsla?\s*\(\s*(\d+(?:\.\d+)?)(?:deg)?[\s,]+(\d+(?:\.\d+)?)%[\s,]+(\d+(?:\.\d+)?)%/i);
  if (!match) return null;

  const h = (parseFloat(match[1]) % 360 + 360) % 360;
  const s = Math.min(100, Math.max(0, parseFloat(match[2]))) / 100;
  const l = Math.min(100, Math.max(0, parseFloat(match[3]))) / 100;

  const c = (1 - Math.abs(2 * l - 1)) * s;
  const x = c * (1 - Math.abs(((h / 60) % 2) - 1));
  const m = l - c / 2;

  let r = 0, g = 0, b = 0;
  if (h >= 0 && h < 60) {
    r = c; g = x; b = 0;
  } else if (h >= 60 && h < 120) {
    r = x; g = c; b = 0;
  } else if (h >= 120 && h < 180) {
    r = 0; g = c; b = x;
  } else if (h >= 180 && h < 240) {
    r = 0; g = x; b = c;
  } else if (h >= 240 && h < 300) {
    r = x; g = 0; b = c;
  } else if (h >= 300 && h < 360) {
    r = c; g = 0; b = x;
  }

  const toHex = (val) => Math.round((val + m) * 255).toString(16).padStart(2, '0');
  return `#${toHex(r)}${toHex(g)}${toHex(b)}`.toLowerCase();
}

/**
 * Extrae la familia tipográfica de una declaración con la abreviatura font:
 * Ejemplos:
 *   font: 14px Comic Sans
 *   font: italic bold 16px/1.5 "Comic Sans MS", cursive
 * @param {string} fontVal
 * @returns {string|null} Cadena con las familias tipográficas o null si no se identifica
 */
export function extraerFamiliaDeFontShorthand(fontVal) {
  if (!fontVal) return null;
  const limpio = fontVal.trim();

  // Buscar el patrón de font-size con opcional line-height:
  // e.g. 14px, 1.2rem, 16px/1.5, 12pt, 100%
  const matchSize = limpio.match(/(?:\b|\s)(\d+(?:\.\d+)?(?:px|rem|em|pt|%)|\b(?:small|medium|large|x-small|x-large|xx-small|xx-large)\b)(?:\s*\/\s*[\d.]+(?:px|rem|em|%)?)?\s+(.+)$/i);
  if (matchSize && matchSize[2]) {
    return matchSize[2].trim();
  }
  return null;
}

/**
 * Valida un texto CSS o HTML generado contra los tokens de un Style Pack.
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
  const tokensSp = PACKS_SP_MAP[pack.id]?.tokens || {};
  const variables = Object.fromEntries(Object.entries(tokensSp)
    .filter(([clave]) => !clave.endsWith('.permitidos') && !clave.endsWith('.permitidas'))
    .map(([clave, valor]) => [`--${clave.replace(/[._]/g, '-')}`, valor]));
  const cssResuelto = cssOTexto.replace(/var\(\s*(--[\w-]+)\s*\)/g, (uso, nombre) => {
    if (Object.hasOwn(variables, nombre)) return variables[nombre];
    incumplimientos.push(`Token CSS inexistente: ${nombre}.`);
    return uso;
  });

  // Preparar conjunto de colores permitidos normalizados
  const coloresPermitidos = new Set(
    (colores?.permitidos || []).map((c) => normalizarHex(c))
  );

  // 1. Detección y validación de colores

  // A. Hexadecimales: #abc o #aabbcc
  const hexMatches = cssResuelto.match(/#[0-9a-fA-F]{3,8}\b/g) || [];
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

  // B. Colores rgb/rgba
  const rgbMatches = cssResuelto.match(/rgba?\s*\(\s*\d{1,3}[,\s]+[\d.%\s,/]+\)/gi) || [];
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

  // C. Colores hsl/hsla
  const hslMatches = cssResuelto.match(/hsla?\s*\(\s*\d+(?:\.\d+)?(?:deg)?[\s,]+[\d.%\s,/]+\)/gi) || [];
  for (const rawHsl of hslMatches) {
    stats.colores += 1;
    const hex = hslAHex(rawHsl);
    if (hex && !coloresPermitidos.has(hex)) {
      const msg = `Color HSL no permitido detectado: "${rawHsl}" (equivalente ${hex}). Permitidos: ${(colores?.permitidos || []).join(', ')}.`;
      if (!incumplimientos.includes(msg)) {
        incumplimientos.push(msg);
      }
    }
  }

  // D. Colores con nombre en propiedades CSS
  // Regex para propiedades de estilo que admiten colores
  const propColorRegex = /(?:^|[{;\s])(color|background(?:-color)?|border(?:-(?:top|bottom|left|right))?(?:-color)?|outline(?:-color)?|fill|stroke)\s*:\s*([^;}"']+)/gi;
  let matchPropColor;
  while ((matchPropColor = propColorRegex.exec(cssResuelto)) !== null) {
    const valorDeclarado = matchPropColor[2].trim().toLowerCase();
    // Extraer tokens que correspondan a nombres de color
    const tokensVal = valorDeclarado.split(/\s+/);
    for (const tok of tokensVal) {
      const palabraLimpia = tok.replace(/[,;()]/g, '').trim();
      if (!palabraLimpia) continue;

      // Si es una palabra clave válida (transparent, inherit, currentColor, none), ignorar
      if (PALABRAS_CLAVE_COLOR.has(palabraLimpia)) {
        continue;
      }

      // Si es un color con nombre CSS
      if (Object.prototype.hasOwnProperty.call(COLORES_NOMBRADOS_CSS, palabraLimpia)) {
        stats.colores += 1;
        const hexEquivalente = COLORES_NOMBRADOS_CSS[palabraLimpia];
        if (!coloresPermitidos.has(hexEquivalente)) {
          const msg = `Color con nombre no permitido detectado: "${palabraLimpia}" (equivalente ${hexEquivalente}). Permitidos: ${(colores?.permitidos || []).join(', ')}.`;
          if (!incumplimientos.includes(msg)) {
            incumplimientos.push(msg);
          }
        }
      }
    }
  }

  // 2. Detección y validación de radios de borde
  const radiosPermitidos = new Set(radios || []);
  const radiusPropRegex = /border(?:-(?:top|bottom)-(?:left|right))?-radius\s*:\s*([^;}"']+)/gi;
  let matchRadius;
  while ((matchRadius = radiusPropRegex.exec(cssResuelto)) !== null) {
    const valorCompleto = matchRadius[1].trim();
    const tokens = valorCompleto.split(/\s+/);
    for (const token of tokens) {
      stats.radios += 1;
      let pxValor = null;
      if (token === '0' || token === '0px') {
        pxValor = 0;
      } else if (token.endsWith('px')) {
        pxValor = parseFloat(token);
      } else if (token.endsWith('rem')) {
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
    while ((matchWidth = widthRegex.exec(cssResuelto)) !== null) {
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

  // 4. Detección y validación de fuentes tipográficas (font-family y abreviatura font:)
  const fuentesPermitidasList = (fuentes?.permitidas || []).map((f) => f.trim().toLowerCase());

  function validarFamiliasTipograficas(cadenaCruda) {
    let cadena = cadenaCruda.trim();
    if (cadena.endsWith('"') && !cadena.startsWith('"')) {
      cadena = cadena.slice(0, -1).trim();
    }
    const familias = cadena
      .split(',')
      .map((f) => f.trim().replace(/^['"\s]+|['"\s]+$/g, '').toLowerCase())
      .filter((f) => f.length > 0);

    for (const fam of familias) {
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

  // A. Declaraciones explícitas de font-family
  const fontFamilyRegex = /font-family\s*:\s*([^;\r\n}]+)/gi;
  let matchFont;
  while ((matchFont = fontFamilyRegex.exec(cssResuelto)) !== null) {
    stats.fuentes += 1;
    validarFamiliasTipograficas(matchFont[1]);
  }

  // B. Declaraciones con abreviatura font: (e.g. font: 14px Comic Sans)
  const fontShorthandRegex = /(?:^|[;{\s])(?<!-)\bfont\s*:\s*([^;\r\n}]+)/gi;
  let matchShorthand;
  while ((matchShorthand = fontShorthandRegex.exec(cssResuelto)) !== null) {
    const val = matchShorthand[1].trim();
    // Excluir si es font-family, font-size, etc. (garantizado por regex lookbehind)
    const familiasDetectadas = extraerFamiliaDeFontShorthand(val);
    if (familiasDetectadas) {
      stats.fuentes += 1;
      validarFamiliasTipograficas(familiasDetectadas);
    }
  }

  return {
    cumple: incumplimientos.length === 0,
    incumplimientos,
    estadisticas: stats,
  };
}
