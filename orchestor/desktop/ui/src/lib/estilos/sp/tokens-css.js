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

