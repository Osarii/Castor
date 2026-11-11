/**
 * @fileoverview Compilador determinista de especificaciones .sp a HTML y CSS.
 * Transforma una especificación corta de página en un documento HTML/CSS completo
 * utilizando un Style Pack y el juego de componentes compartidos.
 */

import { parseSp } from './parser.js';
import { STYLE_PACKS_POR_ID } from '../packs.js';
import { convertirPackJsonASp } from './convertidor.js';

// Importación estática de componentes compartidos usando ?raw para compatibilidad Vite y Bun
import componentesSpTexto from './componentes.sp?raw';

// Importaciones estáticas de los 3 packs oficiales
import castorMinimalSpTexto from './packs/castor-minimal.sp?raw';
import castorAureaSpTexto from './packs/castor-aurea.sp?raw';
import castorMonolitoSpTexto from './packs/castor-monolito.sp?raw';

export const COMPONENTES_BASE_AST = parseSp(componentesSpTexto);

export const PACKS_SP_MAP = {
  'castor-minimal': parseSp(castorMinimalSpTexto),
  'castor-aurea': parseSp(castorAureaSpTexto),
  'castor-monolito': parseSp(castorMonolitoSpTexto),
};

class HtmlSeguro {
  constructor(html) {
    this.html = String(html);
  }
}

/**
 * Distancia de Levenshtein para sugerencias de nombres similares.
 * @param {string} a
 * @param {string} b
 * @returns {number}
 */
export function levenshtein(a, b) {
  const m = a.length;
  const n = b.length;
  const dp = Array.from({ length: m + 1 }, () => new Array(n + 1).fill(0));
  for (let i = 0; i <= m; i++) dp[i][0] = i;
  for (let j = 0; j <= n; j++) dp[0][j] = j;
  for (let i = 1; i <= m; i++) {
    for (let j = 1; j <= n; j++) {
      const cost = a[i - 1] === b[j - 1] ? 0 : 1;
      dp[i][j] = Math.min(
        dp[i - 1][j] + 1,
        dp[i][j - 1] + 1,
        dp[i - 1][j - 1] + cost
      );
    }
  }
  return dp[m][n];
}

/**
 * Sugiere identificadores similares cuando uno no existe.
 * @param {string} solicitado
 * @param {string[]} candidatos
 * @param {number} [limite=3]
 * @returns {string[]}
 */
export function sugerirCercanos(solicitado, candidatos, limite = 3) {
  const req = String(solicitado).toLowerCase();
  const calculados = candidatos
    .map((c) => ({ candidato: c, dist: levenshtein(req, c.toLowerCase()) }))
    .filter((item) => item.dist <= 2 || (item.dist <= 3 && item.candidato.toLowerCase().includes(req)))
    .sort((a, b) => a.dist - b.dist);

  return calculados.slice(0, limite).map((item) => item.candidato);
}

/**
 * Escapa caracteres HTML peligrosos en texto.
 * @param {string} str
 * @returns {string}
 */
export function escaparHtml(str) {
  if (str === null || str === undefined) return '';
  return String(str)
    .replace(/&/g, '&amp;')
    .replace(/</g, '&lt;')
    .replace(/>/g, '&gt;')
    .replace(/"/g, '&quot;')
    .replace(/'/g, '&#39;');
}

/**
 * Genera el archivo tokens.css (:root con variables CSS) en orden alfabético estricto.
 * @param {Object} packAst
 * @returns {string}
 */
export function generarTokensCss(packAst) {
  if (!packAst || !packAst.tokens) return ':root {}\n';

  const lineas = [':root {'];
  const tokens = packAst.tokens;
  const varsMap = {};

  for (const [k, v] of Object.entries(tokens)) {
    // Si es una lista como permitidos o espaciado en crudo, no generar variable
    if (k.endsWith('.permitidos') || k.endsWith('.permitidas') || k === 'espaciado' || k === 'radios' || k === 'ancho_maximo') {
      continue;
    }
    // Normalizar a nombre de variable CSS: color.fondo -> --color-fondo
    const varName = `--${k.replace(/[._]/g, '-')}`;
    varsMap[varName] = v;
  }

  // Asegurar que --ancho-maximo esté definido
  if (!varsMap['--ancho-maximo']) {
    if (tokens['ancho.max']) {
      varsMap['--ancho-maximo'] = tokens['ancho.max'];
    } else if (tokens['ancho_maximo']) {
      varsMap['--ancho-maximo'] = `${tokens['ancho_maximo']}px`;
    }
  }

  const clavesOrdenadas = Object.keys(varsMap).sort();
  for (const c of clavesOrdenadas) {
    lineas.push(`  ${c}: ${varsMap[c]};`);
  }

  lineas.push('}');
  return lineas.join('\n') + '\n';
}

/**
 * Parsea una línea de parámetros con soporte para comillas y sub-componentes.
 * Ejemplo: titulo="Hola mundo" cta=button.primary("Ir", href="#go")
 * @param {string} str
 * @param {number} numLinea
 * @returns {Record<string, string>}
 */
export function parsearParametros(str, numLinea) {
  const params = {};
  if (!str) return params;

  let i = 0;
  const len = str.length;

  while (i < len) {
    // Saltar espacios
    while (i < len && /\s/.test(str[i])) i++;
    if (i >= len) break;

    // Leer clave
    let clave = '';
    while (i < len && /[a-zA-Z0-9_.-]/.test(str[i])) {
      clave += str[i];
      i++;
    }

    if (!clave) {
      i++;
      continue;
    }

    // Saltar espacios antes del '='
    while (i < len && /\s/.test(str[i])) i++;

    if (i < len && str[i] === '=') {
      i++; // saltar '='
      while (i < len && /\s/.test(str[i])) i++;

      // Caso 1: Cadena entre comillas dobles o simples
      if (i < len && (str[i] === '"' || str[i] === "'")) {
        const quote = str[i];
        i++;
        let valor = '';
        while (i < len && str[i] !== quote) {
          if (str[i] === '\\' && i + 1 < len) {
            i++;
            valor += str[i];
          } else {
            valor += str[i];
          }
          i++;
        }
        if (i < len && str[i] === quote) {
          i++; // cerrar quote
        }
        params[clave] = valor;
      }
      // Caso 2: Llamada a sub-componente cta=button.primary("texto", href="#")
      else if (i < len && /[a-zA-Z0-9_.-]/.test(str[i])) {
        let valResto = '';
        let nivelParentesis = 0;
        while (i < len) {
          const ch = str[i];
          if (ch === '(') nivelParentesis++;
          if (ch === ')') nivelParentesis--;

          if (nivelParentesis === 0 && /\s/.test(ch)) {
            break;
          }
          valResto += ch;
          i++;
        }
        params[clave] = valResto;
      }
    } else {
      // Clave sin '=' (ej. flag o indicador)
      params[clave] = 'true';
    }
  }

  return params;
}

/**
 * Resuelve un pack por ID (desde los packs .sp precargados o desde packs.js).
 * @param {string} packId
 * @returns {Object} AST del Style Pack
 */
export function resolverPack(packId) {
  if (PACKS_SP_MAP[packId]) {
    return PACKS_SP_MAP[packId];
  }
  if (STYLE_PACKS_POR_ID[packId]) {
    const json = STYLE_PACKS_POR_ID[packId];
    const spTexto = convertirPackJsonASp(json);
    return parseSp(spTexto);
  }
  return null;
}

/**
 * Compila una especificación textual .sp de una página.
 *
 * @param {string} specTexto Especificación de la página (línea a línea)
 * @param {{ packPredeterminado?: string, titulo?: string, componentesAst?: Object }} [opciones]
 * @returns {{ html: string, css: string, tokensCss: string, documentoCompleto: string, packId: string }}
 */
export function compilarPagina(specTexto, opciones = {}) {
  if (typeof specTexto !== 'string') {
    throw new Error('La especificación de la página debe ser una cadena de texto.');
  }

  const lineas = specTexto.split(/\r?\n/);
  const compsAst = opciones.componentesAst || COMPONENTES_BASE_AST;

  let packIdSeleccionado = opciones.packPredeterminado || 'castor-minimal';
  const bloquesHtml = [];
  const compsUsados = new Set();
  const variantesUsadas = new Map(); // compId -> Set de variantes

  let enRaw = false;
  let rawBuffer = [];
  let lineaInicioRaw = -1;

  // Lista de identificadores disponibles para sugerencias
  const idsDisponibles = Object.keys(compsAst.componentes);
  const aliasDisponibles = Object.keys(compsAst.aliasMap).map(Number);

  for (let i = 0; i < lineas.length; i++) {
    const numLinea = i + 1;
    const lineaRaw = lineas[i];
    const lineaTrim = lineaRaw.trim();

    // Manejo de bloques raw { ... }
    if (enRaw) {
      if (lineaTrim === '}') {
        enRaw = false;
        bloquesHtml.push(rawBuffer.join('\n'));
        rawBuffer = [];
      } else {
        rawBuffer.push(lineaRaw);
      }
      continue;
    }

    if (lineaTrim.length === 0 || lineaTrim.startsWith('#')) {
      continue;
    }

    if (lineaTrim === 'raw {' || lineaTrim.startsWith('raw {')) {
      enRaw = true;
      lineaInicioRaw = numLinea;
      rawBuffer = [];
      // Si hay contenido tras la llave en la misma línea
      const resto = lineaTrim.slice(5).trim();
      if (resto && resto !== '}') {
        rawBuffer.push(resto);
      }
      continue;
    }

    // Directiva pack <id>
    const matchPack = lineaTrim.match(/^pack\s+([a-zA-Z0-9_-]+)$/);
    if (matchPack) {
      packIdSeleccionado = matchPack[1];
      continue;
    }

    // Parsear invocación de componente
    // Formato: <idOAlias> [param1="val" ...]
    // O especial: grid <idOAlias> x<N> [param1="val" ...]
    let compIdSol = '';
    let restoParams = '';
    let esGridRepetido = false;
    let repeticiones = 1;

    const matchGridRepeat = lineaTrim.match(/^grid\s+([a-zA-Z0-9._-]+)\s+x(\d+)(?:\s+(.*))?$/);
    if (matchGridRepeat) {
      esGridRepetido = true;
      compIdSol = matchGridRepeat[1];
      repeticiones = parseInt(matchGridRepeat[2], 10);
      restoParams = matchGridRepeat[3] || '';
    } else {
      const primerEspacio = lineaTrim.search(/\s/);
      if (primerEspacio === -1) {
        compIdSol = lineaTrim;
        restoParams = '';
      } else {
        compIdSol = lineaTrim.slice(0, primerEspacio);
        restoParams = lineaTrim.slice(primerEspacio + 1).trim();
      }
    }

    // Resolver componente por ID o por alias numérico
    let compIdReal = compIdSol;
    if (/^\d+$/.test(compIdSol)) {
      const aliasNum = parseInt(compIdSol, 10);
      if (compsAst.aliasMap[aliasNum]) {
        compIdReal = compsAst.aliasMap[aliasNum];
      } else {
        const sugerencias = sugerirCercanos(String(aliasNum), aliasDisponibles.map(String));
        const textoSugerencias = sugerencias.length > 0 ? ` ¿Quizá quisiste decir: ${sugerencias.join(', ')}?` : '';
        throw new Error(`Línea ${numLinea}: Alias numérico desconocido: "${aliasNum}".${textoSugerencias}`);
      }
    }

    const comp = compsAst.componentes[compIdReal];
    if (!comp) {
      const sugerencias = sugerirCercanos(compIdReal, idsDisponibles);
      const textoSugerencias = sugerencias.length > 0 ? ` ¿Quizá quisiste decir: ${sugerencias.join(', ')}?` : '';
      throw new Error(`Línea ${numLinea}: Componente no reconocido: "${compIdReal}".${textoSugerencias}`);
    }

    // Parsear parámetros de la línea
    const params = parsearParametros(restoParams, numLinea);

    // Validar variante si se especifica
    const variante = params.variante;
    if (variante) {
      if (!comp.variantes || !comp.variantes[variante]) {
        const variantesDisponibles = Object.keys(comp.variantes || {});
        const listaVars = variantesDisponibles.length > 0 ? variantesDisponibles.join(', ') : 'ninguna';
        throw new Error(`Línea ${numLinea}: Variante "${variante}" inexistente para el componente "${comp.id}". Variantes disponibles: ${listaVars}.`);
      }
    }

    // Registrar componente y variante para CSS
    compsUsados.add(comp.id);
    if (variante) {
      if (!variantesUsadas.has(comp.id)) {
        variantesUsadas.set(comp.id, new Set());
      }
      variantesUsadas.get(comp.id).add(variante);
    }

    // Función auxiliar para renderizar una instancia de componente con parámetros
    function renderizarInstancia(c, cParams, sufijoRep = '') {
      let plantilla = c.html;
      if (variante && c.variantes[variante]?.html) {
        plantilla = c.variantes[variante].html;
      }

      // Si tiene variante y plantilla usa clases, añadir clase de variante
      if (variante && plantilla.includes('class="')) {
        plantilla = plantilla.replace(/class="([^"]+)"/, `class="$1 variante-${variante}"`);
      }

      // Procesar cada hueco del componente
      for (const hueco of c.huecos) {
        let valorHueco = cParams[hueco];

        // Manejo especial de sub-componentes (ej. cta=button.primary("Contactar", href="#"))
        if (typeof valorHueco === 'string' && valorHueco.includes('(') && valorHueco.endsWith(')')) {
          valorHueco = new HtmlSeguro(compilarSubcomponente(valorHueco, numLinea, compsAst, compsUsados, variantesUsadas));
        }

        // Manejo especial de listas como enlaces="Inicio,Proyectos,Contacto" para nav
        if (hueco === 'enlaces' && typeof valorHueco === 'string' && !valorHueco.includes('<')) {
          const items = valorHueco.split(',').map((it) => it.trim()).filter(Boolean);
          const linksHtml = items
            .map((item) => `<a href="#${escaparHtml(item.toLowerCase())}">${escaparHtml(item)}</a>`)
            .join('');
          valorHueco = new HtmlSeguro(linksHtml);
        }

        // Si el valor no está provisto, buscar defaults o requerir
        if (valorHueco === undefined || valorHueco === null) {
          if (hueco === 'href') {
            valorHueco = '#';
          } else if (hueco === 'marca') {
            valorHueco = 'Castor';
          } else if (hueco === 'etiqueta') {
            valorHueco = 'Destacado';
          } else if (hueco === 'placeholder_nombre') {
            valorHueco = 'Tu nombre completo';
          } else if (hueco === 'placeholder_mensaje') {
            valorHueco = 'Escribe tu consulta...';
          } else if (hueco === 'etiqueta_nombre') {
            valorHueco = 'Nombre';
          } else if (hueco === 'etiqueta_mensaje') {
            valorHueco = 'Mensaje';
          } else if (hueco === 'boton') {
            valorHueco = 'Enviar mensaje';
          } else if (hueco === 'cta') {
            valorHueco = '';
          } else if (hueco === 'descripcion') {
            valorHueco = '';
          } else {
            throw new Error(`Línea ${numLinea}: Hueco obligatorio "{${hueco}}" sin valor para el componente "${c.id}".`);
          }
        }

        // Si es una instancia de HtmlSeguro se inserta directo; si no, se escapa estrictamente
        const textoReemplazo = valorHueco instanceof HtmlSeguro ? valorHueco.html : escaparHtml(valorHueco);

        // Reemplazar todas las ocurrencias de {hueco}
        const regexHueco = new RegExp(`\\{${hueco}\\}`, 'g');
        plantilla = plantilla.replace(regexHueco, textoReemplazo);
      }

      return plantilla;
    }

    if (esGridRepetido) {
      compsUsados.add('grid');
      const innerHtmls = [];
      for (let r = 1; r <= repeticiones; r++) {
        const itemParams = { ...params };
        if (itemParams.titulo) {
          itemParams.titulo = `${itemParams.titulo} ${r}`;
        }
        innerHtmls.push(renderizarInstancia(comp, itemParams, String(r)));
      }
      bloquesHtml.push(`<div class="sp-grid">\n  ${innerHtmls.join('\n  ')}\n</div>`);
    } else {
      bloquesHtml.push(renderizarInstancia(comp, params));
    }
  }

  if (enRaw) {
    throw new Error(`Línea ${lineaInicioRaw}: Bloque "raw {" sin cerrar al final del archivo.`);
  }

  // Resolver pack seleccionado
  const packAst = resolverPack(packIdSeleccionado);
  if (!packAst) {
    const packsDisponibles = Object.keys(PACKS_SP_MAP);
    const sugerencias = sugerirCercanos(packIdSeleccionado, packsDisponibles);
    const msgSug = sugerencias.length > 0 ? ` ¿Quizá quisiste decir: ${sugerencias.join(', ')}?` : '';
    throw new Error(`Pack desconocido: "${packIdSeleccionado}".${msgSug}`);
  }

  // Generar CSS de forma DETERMINISTA
  // 1. tokens.css
  const tokensCss = generarTokensCss(packAst);

  // 2. CSS de componentes usados, ordenados alfabéticamente
  const compsOrdenados = Array.from(compsUsados).sort();
  const cssBloques = [];

  for (const cId of compsOrdenados) {
    const c = compsAst.componentes[cId];
    if (c && c.css) {
      cssBloques.push(c.css);
    }
    const variantesDeComp = variantesUsadas.get(cId);
    if (variantesDeComp) {
      const varsOrdenadas = Array.from(variantesDeComp).sort();
      for (const vNom of varsOrdenadas) {
        if (c.variantes && c.variantes[vNom]?.css) {
          cssBloques.push(c.variantes[vNom].css);
        }
      }
    }
  }

  const cssComponentes = cssBloques.join('\n');
  const htmlFinal = bloquesHtml.join('\n');

  const tituloDoc = opciones.titulo || `${packAst.nombre || 'Página'} · Castor Estilos`;
  const documentoCompleto = `<!DOCTYPE html>
<html lang="es">
<head>
  <meta charset="utf-8"/>
  <meta name="viewport" content="width=device-width, initial-scale=1.0"/>
  <title>${escaparHtml(tituloDoc)}</title>
  <style>
${tokensCss}
body {
  margin: 0;
  padding: 0;
  background: var(--color-fondo);
  color: var(--color-texto);
  font-family: var(--fuente-principal);
  -webkit-font-smoothing: antialiased;
}
* {
  box-sizing: border-box;
}
${cssComponentes}
  </style>
</head>
<body>
${htmlFinal}
</body>
</html>
`;

  return {
    packId: packIdSeleccionado,
    tokensCss,
    css: cssComponentes,
    html: htmlFinal,
    documentoCompleto,
  };
}

/**
 * Compila una llamada de sub-componente inline (ej. button.primary("Contactar", href="#go")).
 * @param {string} llamada
 * @param {number} numLinea
 * @param {Object} compsAst
 * @param {Set<string>} compsUsados
 * @param {Map<string, Set<string>>} variantesUsadas
 * @returns {string} HTML compilado del sub-componente
 */
function compilarSubcomponente(llamada, numLinea, compsAst, compsUsados, variantesUsadas) {
  const match = llamada.match(/^([a-zA-Z0-9._-]+)\((.*)\)$/);
  if (!match) return llamada;

  const idOSub = match[1];
  const argsInterior = match[2].trim();

  let compId = idOSub;
  if (/^\d+$/.test(idOSub)) {
    const num = parseInt(idOSub, 10);
    compId = compsAst.aliasMap[num] || idOSub;
  }

  const comp = compsAst.componentes[compId];
  if (!comp) {
    const sugerencias = sugerirCercanos(compId, Object.keys(compsAst.componentes));
    const msg = sugerencias.length > 0 ? ` ¿Quizá quisiste decir: ${sugerencias.join(', ')}?` : '';
    throw new Error(`Línea ${numLinea}: Sub-componente desconocido: "${compId}".${msg}`);
  }

  compsUsados.add(comp.id);

  // Parsear argumentos interiores
  // Si empieza con cadena entre comillas sin clave: "Contactar" -> texto="Contactar"
  const params = {};
  let resto = argsInterior;
  const matchPrimerArg = argsInterior.match(/^("(?:[^"\\]|\\.)*"|'(?:[^'\\]|\\.)*')(?:\s*,\s*(.*))?$/);
  if (matchPrimerArg) {
    const primerVal = matchPrimerArg[1].slice(1, -1);
    params['texto'] = primerVal;
    resto = matchPrimerArg[2] || '';
  }

  if (resto) {
    // Si resto tiene clave=val o clave="val"
    const partes = resto.split(',').map((p) => p.trim());
    for (const parte of partes) {
      const idxIgual = parte.indexOf('=');
      if (idxIgual !== -1) {
        const k = parte.slice(0, idxIgual).trim();
        let v = parte.slice(idxIgual + 1).trim();
        if ((v.startsWith('"') && v.endsWith('"')) || (v.startsWith("'") && v.endsWith("'"))) {
          v = v.slice(1, -1);
        }
        params[k] = v;
      }
    }
  }

  let htmlSub = comp.html;
  for (const h of comp.huecos) {
    let v = params[h];
    if (v === undefined) {
      if (h === 'href') v = '#';
      else v = '';
    }
    htmlSub = htmlSub.replace(new RegExp(`\\{${h}\\}`, 'g'), escaparHtml(v));
  }

  return htmlSub;
}
