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

export function validarPack(pack, bibliotecas = {}) {
  const fusion = fusionarComponentes(pack, bibliotecas);
  const advertencias = IDS_ESTANDAR.filter(id => !fusion.componentes[id]).map(id => `Falta componente estándar: ${id}.`);
  const tokens = new Set(Object.keys(pack.tokens).map(k => `--${k.replaceAll('.', '-').replaceAll('_', '-')}`));
  for (const [id, comp] of Object.entries(fusion.componentes)) {
    const origen = pack.componentes[id] === comp ? `packs/${pack.id}.sp` : 'componentes.sp';
    const htmls = [comp.html, ...Object.values(comp.variantes).map(v => v.html || '')];
    const csss = [comp.css, ...Object.values(comp.variantes).map(v => v.css || '')];
    for (const html of htmls) {
      for (const tag of html.matchAll(/<\s*(\/?)([\w-]+)([^>]*)>/g)) {
        if (!ETIQUETAS.has(tag[2])) throw new Error(`${origen}:${comp.linea || '?'}: etiqueta <${tag[2]}> prohibida en ${id}.`);
        for (const attr of tag[3].matchAll(/\s([\w:-]+)\s*=/g)) if (!ATRIBUTOS.has(attr[1])) throw new Error(`${origen}:${comp.linea || '?'}: atributo ${attr[1]} prohibido en ${id}.`);
      }
      if (/\braw\s*\{/.test(html)) throw new Error(`${origen}: raw prohibido en ${id}.`);
    }
    for (const css of csss) {
      if (/@import\b|url\s*\(/i.test(css)) throw new Error(`${origen}:${comp.linea || '?'}: @import/url() prohibido en ${id}.`);
      for (const sel of css.matchAll(/(?:^|})\s*([^{}]+)\{/g)) if (!sel[1].includes('sp-') && !sel[1].startsWith('@')) throw new Error(`${origen}:${comp.linea || '?'}: selector sin prefijo sp- en ${id}.`);
      for (const v of css.matchAll(/var\((--[\w-]+)/g)) if (!tokens.has(v[1]) && !CSS_VARS.has(v[1])) advertencias.push(`${origen}: ${id} usa token no definido ${v[1]}.`);
      for (const color of css.matchAll(/#[0-9a-fA-F]{3,8}\b/g)) if (!Object.values(pack.tokens).some(v => v.toLowerCase().includes(color[0].toLowerCase()))) advertencias.push(`${origen}: ${id} usa color literal ${color[0]}.`);
    }
  }
  return { ...fusion, advertencias };
}
