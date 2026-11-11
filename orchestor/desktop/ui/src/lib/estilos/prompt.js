import { COMPONENTES_BASE_AST, resolverPack } from './sp/compilar.js';
import { fusionarComponentes } from './sp/pack.js';
/**
 * @fileoverview Generador puro del bloque de instrucciones visuales (prompt)
 * derivado de un Style Pack para agentes de frontend en Castor.
 */

/**
 * Estima la cantidad aproximada de tokens para un texto dado.
 * Heurística estándar para modelos modernos en texto técnico mixto (español/código):
 * aproximadamente 1 token cada 3.8 caracteres.
 * @param {string} texto
 * @returns {number}
 */
export function estimarTokens(texto) {
  if (typeof texto !== 'string' || texto.length === 0) return 0;
  return Math.ceil(texto.length / 3.8);
}

/**
 * Genera un bloque de instrucciones compacto (máximo ~1.500 caracteres)
 * que se inyecta en el prompt del agente encargado de implementar el frontend.
 * @param {import('./packs.js').StylePack} pack
 * @returns {string} Bloque de directivas formateado.
 */
export function generarPromptEstilo(pack) {
  if (!pack || !pack.tokens || !pack.reglas) {
    throw new Error('El pack proporcionado no contiene los tokens o reglas requeridos.');
  }

  const { tokens, reglas } = pack;
  const colores = tokens.colores?.permitidos?.join(', ') || '';
  const fuentes = tokens.fuentes?.permitidas?.join(', ') || '';
  const espaciado = (tokens.espaciado || []).map((v) => `${v}px`).join(', ');
  const radios = (tokens.radios || []).map((v) => `${v}px`).join(', ');
  const anchoMax = `${tokens.ancho_maximo}px`;

  const lineasReglas = (reglas.verificables || [])
    .map((r, i) => `${i + 1}. ${r}`)
    .join('\n');

  const lineasEvitar = (reglas.evitar || [])
    .map((e) => `- ${e}`)
    .join('\n');

  const sp = resolverPack(pack.id);
  const componentes = fusionarComponentes(sp, { componentes: COMPONENTES_BASE_AST }).componentes;
  const componentesIds = Object.values(componentes).map(c => `${c.id}#${c.alias}(${c.huecos.map(h => `${h}:${c.props?.[h] || (h === 'href' ? 'url' : 'texto')}`).join(',')})${Object.keys(c.variantes).length ? ` variantes:${Object.keys(c.variantes).join('|')}` : ''}`).join('; ');
  const ejemploSpec = `pack ${pack.id} | nav enlaces="A,B" | hero titulo="Demo" | footer`;

  const bloque = [
    `[DIRECCIÓN VISUAL OBLIGATORIA: ${pack.nombre.toUpperCase()}]`,
    `Autor: ${pack.autor} | Licencia: ${pack.licencia}`,
    `TOKENS PERMITIDOS:`,
    `- Colores: ${colores}`,
    `- Tipografías: ${fuentes}`,
    `- Espaciado: ${espaciado} | Radios: ${radios} | Ancho máx: ${anchoMax}`,
    `COMPONENTES: ${componentesIds}`,
    `EJEMPLO .sp: ${ejemploSpec}`,
    `REGLAS VERIFICABLES:`,
    lineasReglas,
    `QUÉ EVITAR:`,
    lineasEvitar,
    `CRITERIO: Validador automático sobre el CSS generado.`,
  ].join('\n');

  return bloque;
}
