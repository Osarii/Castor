/**
 * @fileoverview Compilador determinista de especificaciones .sp a HTML y CSS.
 * Transforma una especificación corta de página en un documento HTML/CSS completo
 * utilizando un Style Pack y el juego de componentes compartidos.
 */

import { parseSp, serializeSp } from './parser.js';
import { validarPack } from './pack.js';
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
for (const pack of Object.values(PACKS_SP_MAP)) validarPack(pack, { componentes: COMPONENTES_BASE_AST });

class HtmlSeguro {
  constructor(html) {
    this.html = String(html);
  }
}

import { sugerirCercanos } from './sugerencias.js';
import { escaparHtml } from './escape.js';
import { generarTokensCss } from './tokens-css.js';
import { parsearParametros } from './parametros.js';
export { levenshtein, sugerirCercanos } from './sugerencias.js';
export { escaparHtml } from './escape.js';
export { generarTokensCss } from './tokens-css.js';
export { parsearParametros } from './parametros.js';

/**
 * Resuelve un pack por ID (desde los packs .sp precargados o desde packs.js).
 * @param {string} packId
 * @returns {Object} AST del Style Pack
 */
export function resolverPack(packId) {
  const actual = Object.values(PACKS_SP_MAP).find(p => p.aliasDe.includes(packId));
  if (actual) return actual;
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

  let lineas = specTexto.split(/\r?\n/);


  let packIdSeleccionado = opciones.packPredeterminado || 'castor-minimal';
  let dentroDeRaw = false;
  for (const linea of lineas) {
    const texto = linea.trim();
    if (dentroDeRaw) {
      if (texto === '}') dentroDeRaw = false;
    } else if (texto.startsWith('raw {')) {
      dentroDeRaw = true;
    } else if (!texto.startsWith('#')) {
      packIdSeleccionado = texto.match(/^pack\s+([a-zA-Z0-9_-]+)$/)?.[1] || packIdSeleccionado;
    }
  }
  const packAst = opciones.packAst || resolverPack(packIdSeleccionado);
  if (!packAst) {
    const packsDisponibles = Object.keys(PACKS_SP_MAP);
    const sugerencias = sugerirCercanos(packIdSeleccionado, packsDisponibles);
    const msgSug = sugerencias.length > 0 ? ` ¿Quizá quisiste decir: ${sugerencias.join(', ')}?` : '';
    throw new Error(`Pack desconocido: "${packIdSeleccionado}".${msgSug}`);
  }
  if (!specTexto.trim() && packAst.pagina?.length) lineas = packAst.pagina;
  const validado = validarPack(packAst, { componentes: opciones.componentesAst || COMPONENTES_BASE_AST });
  const compsAst = validado;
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
      if (!opciones.permitirRaw) throw new Error(`Línea ${numLinea}: raw desactivado; usa permitirRaw explícitamente.`);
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

    // La directiva ya se resolvió antes de procesar componentes.
    if (/^pack\s+([a-zA-Z0-9_-]+)$/.test(lineaTrim)) continue;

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
        throw new Error(`Línea ${numLinea}: Variante "${variante}" inexistente para el componente "${comp.id}". Variantes disponibles: ${listaVars}. Origen: ${packAst.componentes[comp.id] === comp ? `packs/${packAst.id}.sp` : "componentes.sp"}.`);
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
    function renderizarInstancia(c, cParams) {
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
            throw new Error(`Línea ${numLinea}: Hueco obligatorio "{${hueco}}" sin valor para el componente "${c.id}" (${packAst.componentes[c.id] === c ? `packs/${packAst.id}.sp` : "componentes.sp"}).`);
          }
        }

        // Si es una instancia de HtmlSeguro se inserta directo; si no, se escapa estrictamente
        const tipo = c.props?.[hueco] || (hueco === 'href' ? 'url' : 'texto');
        if (tipo === 'url' && !/^(?:https?:|mailto:|\/|\.\/|\.\.\/|#|[a-zA-Z0-9_-][^:]*$)/i.test(String(valorHueco))) throw new Error(`Línea ${numLinea}: URL no permitida para ${c.id}.${hueco} (${c.origen || 'componentes.sp'}).`);
        if (tipo === 'numero' && !/^-?\d+(?:\.\d+)?$/.test(String(valorHueco))) throw new Error(`Línea ${numLinea}: Número inválido para ${c.id}.${hueco}.`);
        if (tipo.startsWith('enum(') && !tipo.slice(5, -1).split('|').includes(String(valorHueco))) throw new Error(`Línea ${numLinea}: Valor inválido para ${c.id}.${hueco}.`);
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
        innerHtmls.push(renderizarInstancia(comp, itemParams));
      }
      bloquesHtml.push(`<div class="sp-grid">\n  ${innerHtmls.join('\n  ')}\n</div>`);
    } else {
      bloquesHtml.push(renderizarInstancia(comp, params));
    }
  }

  if (enRaw) {
    throw new Error(`Línea ${lineaInicioRaw}: Bloque "raw {" sin cerrar al final del archivo.`);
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

  let hash = 2166136261;
  for (const c of serializeSp(packAst)) hash = Math.imul(hash ^ c.charCodeAt(0), 16777619);
  return {
    versionPack: packAst.versionPack,
    hashPack: (hash >>> 0).toString(16).padStart(8, '0'),
    packId: packAst.id,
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
    if ((comp.props?.[h] === 'url' || h === 'href') && /^(?:javascript|data|vbscript):/i.test(String(v))) throw new Error(`Línea ${numLinea}: URL no permitida para ${comp.id}.${h}.`);
    htmlSub = htmlSub.replace(new RegExp(`\\{${h}\\}`, 'g'), escaparHtml(v));
  }

  return htmlSub;
}
