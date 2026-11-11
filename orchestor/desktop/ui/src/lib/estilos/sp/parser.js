/**
 * @fileoverview Parser y serializador para el formato .sp (Style Pack compacto).
 * Formato declarativo línea a línea para tokens, componentes con identificador legible,
 * variantes, reglas y restricciones visuales.
 */

/**
 * Quita comillas delimitadoras iniciales y finales si existen.
 * @param {string} str
 * @returns {string}
 */
export function descomillar(str) {
  if (typeof str !== 'string') return '';
  const s = str.trim();
  if ((s.startsWith('"') && s.endsWith('"')) || (s.startsWith("'") && s.endsWith("'"))) {
    return s.slice(1, -1).replace(/\\"/g, '"').replace(/\\'/g, "'");
  }
  return s;
}

/**
 * Añade comillas dobles si el valor contiene espacios o caracteres especiales.
 * @param {string|number} val
 * @returns {string}
 */
export function comillarSiNecesario(val) {
  const str = String(val);
  if (str.includes(' ') || str.includes('\t') || str.includes('"')) {
    return `"${str.replace(/"/g, '\\"')}"`;
  }
  return str;
}

/**
 * Extrae los huecos {nombre} de una plantilla y verifica que no queden huecos sin cerrar.
 * @param {string} html
 * @param {number} numLinea
 * @returns {string[]} Lista de nombres de huecos encontrados
 */
export function validarYExtraerHuecos(html, numLinea) {
  const huecos = [];
  let enHueco = false;
  let inicio = -1;

  for (let i = 0; i < html.length; i++) {
    const ch = html[i];
    if (ch === '{') {
      if (enHueco) {
        const frag = html.slice(inicio, i + 10);
        throw new Error(`Línea ${numLinea}: Hueco sin cerrar en la plantilla HTML: "${frag}".`);
      }
      enHueco = true;
      inicio = i;
    } else if (ch === '}') {
      if (!enHueco) {
        throw new Error(`Línea ${numLinea}: Llave de cierre "}" sin hueco de apertura correspondiente.`);
      }
      const nombre = html.slice(inicio + 1, i).trim();
      if (!nombre) {
        throw new Error(`Línea ${numLinea}: Hueco vacío "{}" en la plantilla HTML.`);
      }
      huecos.push(nombre);
      enHueco = false;
      inicio = -1;
    }
  }

  if (enHueco) {
    const frag = html.slice(inicio);
    throw new Error(`Línea ${numLinea}: Hueco sin cerrar en la plantilla HTML: "${frag}".`);
  }

  return huecos;
}

/**
 * Parsea un texto en formato .sp y devuelve una estructura de datos normalizada.
 *
 * @param {string} texto
 * @returns {Object} AST del Style Pack o biblioteca de componentes
 */
export function parseSp(texto) {
  if (typeof texto !== 'string') {
    throw new Error('El texto proporcionado para parsear no es una cadena válida.');
  }

  const lineas = texto.split(/\r?\n/);
  const resultado = {
    version: 1,
    versionPack: '1.0.0',
    aliasDe: [],
    pagina: [],
    id: '',
    nombre: '',
    autor: '',
    licencia: 'personal',
    precio: 0,
    descripcion: '',
    incluye: [],
    tokens: {},
    componentes: {},
    aliasMap: {},
    reglas: [],
    evitar: [],
  };

  let compActual = null;
  let enPagina = false;

  for (let i = 0; i < lineas.length; i++) {
    const numLinea = i + 1;
    const lineaRaw = lineas[i];
    const lineaTrim = lineaRaw.trim();

    // Líneas vacías
    if (lineaTrim.length === 0) {
      continue;
    }

    // Comentarios: solo si '#' está al inicio de la línea (tras espacios)
    if (lineaTrim.startsWith('#')) {
      continue;
    }

    // Comprobar si es una línea indentada (propiedad de componente)
    const esIndentada = lineaRaw.startsWith('  ') || lineaRaw.startsWith('\t');

    if (esIndentada) {
      if (enPagina) { resultado.pagina.push(lineaTrim); continue; }
      if (!compActual) {
        throw new Error(`Línea ${numLinea}: Instrucción indentada fuera de la definición de un componente: "${lineaTrim}".`);
      }

      // Dentro de compActual:
      // html <plantilla>
      // css <estilos>
      // variante <nombre> css <estilos>
      // variante <nombre> html <plantilla>
      const matchProp = lineaTrim.match(/^prop\s+([a-zA-Z0-9_]+)\s+(texto|url|numero|hueco|enum\([a-zA-Z0-9_|-]+\))$/);
      if (matchProp) { compActual.props[matchProp[1]] = matchProp[2]; continue; }
      const matchHtml = lineaTrim.match(/^html\s+(.*)$/);
      if (matchHtml) {
        const plantilla = matchHtml[1].trim();
        const huecos = validarYExtraerHuecos(plantilla, numLinea);
        compActual.html = plantilla;
        compActual.huecos = Array.from(new Set([...compActual.huecos, ...huecos]));
        continue;
      }

      const matchCss = lineaTrim.match(/^css\s+(.*)$/);
      if (matchCss) {
        compActual.css = matchCss[1].trim();
        continue;
      }

      const matchVariante = lineaTrim.match(/^variante\s+([a-zA-Z0-9_-]+)\s+(css|html)\s+(.*)$/);
      if (matchVariante) {
        const [_, nombreVar, tipoVar, contenido] = matchVariante;
        if (!compActual.variantes[nombreVar]) {
          compActual.variantes[nombreVar] = {};
        }
        if (tipoVar === 'css') {
          compActual.variantes[nombreVar].css = contenido.trim();
        } else if (tipoVar === 'html') {
          const varPlantilla = contenido.trim();
          validarYExtraerHuecos(varPlantilla, numLinea);
          compActual.variantes[nombreVar].html = varPlantilla;
        }
        continue;
      }

      throw new Error(`Línea ${numLinea}: Subdirectiva de componente no reconocida: "${lineaTrim}".`);
    }

    // Si llegamos aquí, no es indentada: cerramos compActual si había uno
    compActual = null;
    enPagina = false;
    if (lineaTrim === 'pagina') { enPagina = true; continue; }
    const matchVersion = lineaTrim.match(/^version\s+([0-9]+\.[0-9]+\.[0-9]+)$/);
    if (matchVersion) { resultado.versionPack = matchVersion[1]; continue; }
    const matchAliasDe = lineaTrim.match(/^alias-de\s+([a-zA-Z0-9_-]+)$/);
    if (matchAliasDe) { resultado.aliasDe.push(matchAliasDe[1]); continue; }

    // Directiva sp <version>
    const matchSp = lineaTrim.match(/^sp\s+(\d+)$/);
    if (matchSp) {
      resultado.version = parseInt(matchSp[1], 10);
      if (resultado.version > 1) throw new Error(`Línea ${numLinea}: Formato sp ${resultado.version} no compatible.`);
      continue;
    }

    // Directiva pack <id> [nombre]
    const matchPack = lineaTrim.match(/^pack\s+([a-zA-Z0-9_-]+)(?:\s+(.*))?$/);
    if (matchPack) {
      resultado.id = matchPack[1];
      if (matchPack[2]) {
        resultado.nombre = descomillar(matchPack[2]);
      }
      continue;
    }

    // Directiva autor <nombre>
    const matchAutor = lineaTrim.match(/^autor\s+(.*)$/);
    if (matchAutor) {
      resultado.autor = descomillar(matchAutor[1]);
      continue;
    }

    // Directiva licencia <personal|comercial|agencia>
    const matchLicencia = lineaTrim.match(/^licencia\s+(.*)$/);
    if (matchLicencia) {
      resultado.licencia = descomillar(matchLicencia[1]).toLowerCase();
      continue;
    }

    // Directiva precio <num>
    const matchPrecio = lineaTrim.match(/^precio\s+(\d+(?:\.\d+)?)$/);
    if (matchPrecio) {
      resultado.precio = parseFloat(matchPrecio[1]);
      continue;
    }

    // Directiva descripcion <texto>
    const matchDesc = lineaTrim.match(/^descripcion\s+(.*)$/);
    if (matchDesc) {
      resultado.descripcion = descomillar(matchDesc[1]);
      continue;
    }

    // Directivas de inclusión: incluir <archivo> o uses <archivo>
    const matchIncluir = lineaTrim.match(/^(?:incluir|uses)\s+(.*)$/);
    if (matchIncluir) {
      const nombreInc = descomillar(matchIncluir[1]);
      if (!resultado.incluye.includes(nombreInc)) {
        resultado.incluye.push(nombreInc);
      }
      continue;
    }

    // Directiva token <nombre> <valor>
    const matchToken = lineaTrim.match(/^token\s+([a-zA-Z0-9._-]+)\s+(.*)$/);
    if (matchToken) {
      const claveToken = matchToken[1];
      const valorToken = descomillar(matchToken[2]);
      resultado.tokens[claveToken] = valorToken;
      continue;
    }

    // Directiva comp <id legible> <alias numérico>
    const matchComp = lineaTrim.match(/^comp\s+([a-zA-Z0-9._-]+)\s+(\d+)$/);
    if (matchComp) {
      const compId = matchComp[1];
      const aliasNum = parseInt(matchComp[2], 10);

      // Comprobar colisiones
      if (resultado.componentes[compId]) {
        throw new Error(`Línea ${numLinea}: Identificador de componente duplicado: "${compId}".`);
      }
      if (resultado.aliasMap[aliasNum]) {
        throw new Error(`Línea ${numLinea}: Alias numérico duplicado: "${aliasNum}" (ya utilizado por "${resultado.aliasMap[aliasNum]}").`);
      }

      compActual = {
        id: compId,
        alias: aliasNum,
        html: '',
        css: '',
        variantes: {},
        huecos: [],
        props: {},
      };
      Object.defineProperty(compActual, 'linea', { value: numLinea });
      resultado.componentes[compId] = compActual;
      resultado.aliasMap[aliasNum] = compId;
      continue;
    }

    // Directiva regla <texto>
    const matchRegla = lineaTrim.match(/^regla\s+(.*)$/);
    if (matchRegla) {
      resultado.reglas.push(matchRegla[1].trim());
      continue;
    }

    // Directiva evitar <texto>
    const matchEvitar = lineaTrim.match(/^evitar\s+(.*)$/);
    if (matchEvitar) {
      resultado.evitar.push(matchEvitar[1].trim());
      continue;
    }

    // Si no coincide con ninguna instrucción conocida
    throw new Error(`Línea ${numLinea}: Instrucción no reconocida en formato .sp: "${lineaTrim}".`);
  }

  return resultado;
}

/**
 * Serializa un objeto AST de Style Pack al formato textual plano .sp.
 *
 * @param {Object} sp
 * @returns {string} Texto plano .sp
 */
export function serializeSp(sp) {
  if (!sp || typeof sp !== 'object') {
    throw new Error('El objeto Style Pack para serializar debe ser un objeto válido.');
  }

  const lineas = [];

  // 1. Versión y encabezado
  lineas.push(`sp ${sp.version || 1}`);

  if (sp.id) lineas.push(`version ${sp.versionPack || '1.0.0'}`);
  for (const viejo of sp.aliasDe || []) lineas.push(`alias-de ${viejo}`);

  if (sp.id) {
    if (sp.nombre) {
      lineas.push(`pack ${sp.id} ${comillarSiNecesario(sp.nombre)}`);
    } else {
      lineas.push(`pack ${sp.id}`);
    }
  }

  if (sp.autor) {
    lineas.push(`autor ${comillarSiNecesario(sp.autor)}`);
  }

  if (sp.licencia) {
    lineas.push(`licencia ${sp.licencia}`);
  }

  if (typeof sp.precio === 'number') {
    lineas.push(`precio ${sp.precio}`);
  }

  if (sp.descripcion) {
    lineas.push(`descripcion ${comillarSiNecesario(sp.descripcion)}`);
  }

  if (Array.isArray(sp.incluye) && sp.incluye.length > 0) {
    for (const inc of sp.incluye) {
      lineas.push(`incluir ${inc}`);
    }
  }

  // 2. Tokens
  const tokenKeys = Object.keys(sp.tokens || {}).sort();
  if (tokenKeys.length > 0) {
    lineas.push('');
    for (const k of tokenKeys) {
      const val = sp.tokens[k];
      lineas.push(`token ${k} ${comillarSiNecesario(val)}`);
    }
  }

  // 3. Componentes
  const compKeys = Object.keys(sp.componentes || {}).sort();
  if (compKeys.length > 0) {
    lineas.push('');
    for (const k of compKeys) {
      const comp = sp.componentes[k];
      lineas.push(`comp ${comp.id} ${comp.alias}`);
      for (const [nombre, tipo] of Object.entries(comp.props || {})) lineas.push(`  prop ${nombre} ${tipo}`);
      if (comp.html) {
        lineas.push(`  html ${comp.html}`);
      }
      if (comp.css) {
        lineas.push(`  css ${comp.css}`);
      }
      if (comp.variantes) {
        const varKeys = Object.keys(comp.variantes).sort();
        for (const vk of varKeys) {
          const v = comp.variantes[vk];
          if (v.css) {
            lineas.push(`  variante ${vk} css ${v.css}`);
          }
          if (v.html) {
            lineas.push(`  variante ${vk} html ${v.html}`);
          }
        }
      }
    }
  }

  if (sp.pagina?.length) { lineas.push('', 'pagina', ...sp.pagina.map(l => `  ${l}`)); }

  // 4. Reglas
  if (Array.isArray(sp.reglas) && sp.reglas.length > 0) {
    lineas.push('');
    for (const r of sp.reglas) {
      lineas.push(`regla ${r}`);
    }
  }

  // 5. Evitar
  if (Array.isArray(sp.evitar) && sp.evitar.length > 0) {
    lineas.push('');
    for (const e of sp.evitar) {
      lineas.push(`evitar ${e}`);
    }
  }

  lineas.push('');
  return lineas.join('\n');
}
