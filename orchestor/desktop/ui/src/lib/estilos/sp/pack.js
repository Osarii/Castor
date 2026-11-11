export const IDS_ESTANDAR = ['nav', 'hero', 'button.primary', 'button.ghost', 'card.proyecto', 'grid', 'section', 'badge', 'form', 'footer'];

export function fusionarComponentes(pack, bibliotecas) {
  const componentes = {};
  const aliasMap = {};
  for (const nombre of pack.incluye) {
    const base = bibliotecas[nombre];
    if (!base) throw new Error(`Incluir inexistente: "${nombre}".`);
    Object.assign(componentes, base.componentes);
    Object.assign(aliasMap, base.aliasMap);
  }
  for (const [id, comp] of Object.entries(pack.componentes)) {
    const previo = componentes[id];
    if (previo && previo.alias !== comp.alias) throw new Error(`Línea ${comp.linea}: ${id} usa alias ${comp.alias}; el heredado usa ${previo.alias}.`);
    if (aliasMap[comp.alias] && aliasMap[comp.alias] !== id) throw new Error(`Línea ${comp.linea}: Alias ${comp.alias} ya pertenece a ${aliasMap[comp.alias]}.`);
    componentes[id] = comp;
    aliasMap[comp.alias] = id;
  }
  return { componentes, aliasMap };
}

const ETIQUETAS = new Set('a article button div footer form h1 h2 h3 header input label main nav p section span textarea'.split(' '));
const ATRIBUTOS = new Set('class href aria-label type name placeholder rows'.split(' '));
const CSS_VARS = new Set(['--ancho-maximo']);

function validarHtml(html, error) {
  for (let i = 0; i < html.length; i++) {
    if (html[i] !== '<') continue;
    let j = i + 1;
    if (html[j] === '/') j++;
    const nombre = /^[\w-]+/.exec(html.slice(j))?.[0];
    if (!nombre || !ETIQUETAS.has(nombre)) error(`etiqueta <${nombre || '?'}> prohibida`);
    j += nombre.length;
    const vistos = new Set();
    while (j < html.length) {
      while (/\s/.test(html[j] || '') && j < html.length) j++;
      if (html[j] === '>' || (html[j] === '/' && html[j + 1] === '>')) break;
      const attr = /^[\w:-]+/.exec(html.slice(j))?.[0];
      if (!attr) error('atributo HTML mal formado');
      if (!ATRIBUTOS.has(attr)) error(`atributo ${attr} prohibido`);
      if (vistos.has(attr)) error(`atributo ${attr} repetido`);
      vistos.add(attr);
      j += attr.length;
      while (/\s/.test(html[j] || '') && j < html.length) j++;
      if (html[j++] !== '=' || !['"', "'"].includes(html[j])) error(`atributo ${attr} sin comillas`);
      const comilla = html[j++];
      const fin = html.indexOf(comilla, j);
      if (fin < 0) error(`atributo ${attr} sin cierre`);
      const valor = html.slice(j, fin);
      if (/^(href|src|action)$/.test(attr) && /^(javascript|data|vbscript):/i.test(valor.trim())) error(`URL ${attr} no permitida`);
      j = fin + 1;
    }
    if (html[j] === '/') j++;
    if (html[j] !== '>') error('etiqueta HTML sin cierre');
    i = j;
  }
}

function validarCss(css, error) {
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
        for (const selector of texto.split(',')) if (!/\.sp-[\w-]+\b/.test(selector)) error(`selector sin prefijo sp-: ${selector.trim()}`);
        pila.push('regla');
      }
    } else if (!pila.pop()) error('llave CSS inesperada');
    inicio = token.index + 1;
  }
  if (pila.length) error('bloque CSS sin cierre');
}

export function validarPack(pack, bibliotecas = {}) {
  const fusion = fusionarComponentes(pack, bibliotecas);
  const advertencias = IDS_ESTANDAR.filter(id => !fusion.componentes[id]).map(id => `Falta componente estándar: ${id}.`);
  const tokens = new Set(Object.keys(pack.tokens).map(k => `--${k.replaceAll('.', '-').replaceAll('_', '-')}`));
  for (const [id, comp] of Object.entries(fusion.componentes)) {
    const origen = pack.componentes[id] === comp ? `packs/${pack.id}.sp` : 'componentes.sp';
    const htmls = [comp.html, ...Object.values(comp.variantes).map(v => v.html || '')];
    const csss = [comp.css, ...Object.values(comp.variantes).map(v => v.css || '')];
    const error = mensaje => { throw new Error(`${origen}:${comp.linea || '?'}: ${mensaje} en ${id}.`); };
    for (const html of htmls) {
      validarHtml(html, error);
      if (/\braw\s*\{/.test(html)) throw new Error(`${origen}: raw prohibido en ${id}.`);
    }
    for (const css of csss) {
      validarCss(css, error);
      for (const v of css.matchAll(/var\((--[\w-]+)/g)) if (!tokens.has(v[1]) && !CSS_VARS.has(v[1])) advertencias.push(`${origen}: ${id} usa token no definido ${v[1]}.`);
      for (const color of css.matchAll(/#[0-9a-fA-F]{3,8}\b/g)) if (!Object.values(pack.tokens).some(v => v.toLowerCase().includes(color[0].toLowerCase()))) advertencias.push(`${origen}: ${id} usa color literal ${color[0]}.`);
    }
  }
  return { ...fusion, advertencias };
}
