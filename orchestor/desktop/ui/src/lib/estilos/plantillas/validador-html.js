// Candado de seguridad para HTML/CSS generado por agentes o rellenado en plantillas.
// Lista blanca de etiquetas y atributos, URLs con esquema permitido y CSS sin @import, url() ni expresiones.
// Se extrajo de sp/pack.js al retirar el formato .sp (ver docs/estilos-sp-descartado.md).

export const ETIQUETAS = new Set('a article button div footer form h1 h2 h3 header input label main nav p section span textarea'.split(' '));
export const ATRIBUTOS = new Set('class href aria-label type name placeholder rows'.split(' '));
export const ETIQUETAS_LIBRE = new Set([...ETIQUETAS, 'html', 'head', 'body', 'meta', 'title', 'style']);
export const ATRIBUTOS_LIBRE = new Set([...ATRIBUTOS, 'lang', 'charset', 'content', 'id', 'for']);

const ESQUEMAS_URL = new Set(['http', 'https', 'mailto', 'tel']);
// El navegador decodifica entidades y descarta tabuladores, saltos y controles dentro del esquema,
// así que se rechaza "&" y se normaliza antes de mirar el esquema.
function urlSegura(valor) {
  if (valor.includes('&')) return false;
  const limpio = valor.replace(/[\u0000-\u0020\u007f-\u009f]/g, '');
  const esquema = /^([a-z][a-z0-9+.-]*):/i.exec(limpio)?.[1];
  return !esquema || ESQUEMAS_URL.has(esquema.toLowerCase());
}

export function validarHtml(html, error, { etiquetas = ETIQUETAS, atributos = ATRIBUTOS, esLibre = false } = {}) {
  for (let i = 0; i < html.length; i++) {
    if (html[i] !== '<') continue;
    if (esLibre && /^<!doctype\s+html\s*>/i.test(html.slice(i))) {
      const match = /^<!doctype\s+html\s*>/i.exec(html.slice(i));
      i += match[0].length - 1;
      continue;
    }
    let j = i + 1;
    const esCierre = html[j] === '/';
    if (esCierre) j++;
    const nombreRaw = /^[\w-]+/.exec(html.slice(j))?.[0];
    const nombre = nombreRaw?.toLowerCase();
    if (!nombre || !etiquetas.has(nombre)) error(`etiqueta <${nombreRaw || '?'}> prohibida`);
    j += nombreRaw.length;
    const vistos = new Set();
    while (j < html.length) {
      while (/\s/.test(html[j] || '') && j < html.length) j++;
      if (html[j] === '>' || (html[j] === '/' && html[j + 1] === '>')) break;
      const attr = /^[\w:-]+/.exec(html.slice(j))?.[0];
      if (!attr) error('atributo HTML mal formado');
      const attrNorm = attr.toLowerCase();
      if (!atributos.has(attrNorm)) error(`atributo ${attr} prohibido`);
      if (vistos.has(attrNorm)) error(`atributo ${attr} repetido`);
      vistos.add(attrNorm);
      j += attr.length;
      while (/\s/.test(html[j] || '') && j < html.length) j++;
      if (html[j++] !== '=' || !['"', "'"].includes(html[j])) error(`atributo ${attr} sin comillas`);
      const comilla = html[j++];
      const fin = html.indexOf(comilla, j);
      if (fin < 0) error(`atributo ${attr} sin cierre`);
      const valor = html.slice(j, fin);
      if (/^(href|src|action)$/i.test(attr) && !urlSegura(valor)) error(`URL ${attr} no permitida`);
      j = fin + 1;
    }
    const esAutocierre = html[j] === '/';
    if (esAutocierre) j++;
    if (html[j] !== '>') error('etiqueta HTML sin cierre');
    if (esLibre && nombre === 'style' && !esCierre && !esAutocierre) {
      const resto = html.slice(j + 1);
      const matchCierre = /<\/style[\s>]/i.exec(resto);
      if (!matchCierre) error('bloque <style> sin cierre');
      const finStyle = j + 1 + matchCierre.index;
      const css = html.slice(j + 1, finStyle);
      validarCss(css, error, false);
      i = finStyle - 1;
      continue;
    }
    i = j;
  }
}

export function validarCss(css, error, exigirPrefijoSp = true) {
  if (css.includes('<') || css.includes('>') || css.includes('\\')) error('carácter prohibido en CSS');
  const peligro = /@import\b|url\s*\(|expression\s*\(|javascript\s*:|\bbehavior\s*:|-moz-binding\s*:/i.exec(css);
  if (peligro) error(`${peligro[0]} prohibido en CSS`);
  const pila = [];
  let inicio = 0;
  for (const token of css.matchAll(/[{}]/g)) {
    const texto = css.slice(inicio, token.index).trim();
    if (token[0] === '{') {
      if (texto.startsWith('@')) {
        if (!/^@(media|supports)\b/i.test(texto)) error(`regla ${texto} prohibida`);
        pila.push('grupo');
      } else {
        if (pila.at(-1) === 'regla') error('bloque CSS anidado inválido');
        if (exigirPrefijoSp) {
          for (const selector of texto.split(',')) if (!/\.sp-[\w-]+\b/.test(selector)) error(`selector sin prefijo sp-: ${selector.trim()}`);
        }
        pila.push('regla');
      }
    } else if (!pila.pop()) error('llave CSS inesperada');
    inicio = token.index + 1;
  }
  if (pila.length) error('bloque CSS sin cierre');
}

export function validarHtmlLibre(documentoHtml) {
  if (typeof documentoHtml !== 'string') throw new Error('HTML libre: documento inválido.');
  const error = mensaje => { throw new Error(`HTML libre: ${mensaje}.`); };
  validarHtml(documentoHtml, error, {
    etiquetas: ETIQUETAS_LIBRE,
    atributos: ATRIBUTOS_LIBRE,
    esLibre: true,
  });
  return true;
}
