/**
 * Lugar de un tramo en la línea:
 * - número: segundos desde el principio
 * - `<` y `<0.1`: respecto al inicio del tramo anterior
 * - `>` y `>0.1`: respecto al final del tramo anterior
 * - `+=0.1` y `-=0.1`: respecto al final de toda la línea
 * - `@intro` y `@intro+=0.2`: respecto a una etiqueta
 */
export type Posicion = number | '<' | `<${number}` | '>' | `>${number}` | `+=${number}` | `-=${number}` | `@${string}`;

type Contexto = { etiquetas?: ReadonlyMap<string, number>; finAnterior?: number };

export function posicion(valor: Posicion | undefined, anterior: number, fin: number, { etiquetas, finAnterior = fin }: Contexto = {}) {
  if (valor === undefined) return fin;
  if (typeof valor === 'number') return Math.max(0, valor);
  if (valor.startsWith('<')) return Math.max(0, anterior + Number(valor.slice(1)));
  if (valor.startsWith('>')) return Math.max(0, finAnterior + Number(valor.slice(1)));
  if (valor.startsWith('@')) {
    const [, nombre, signo, ajuste] = /^@(.+?)(?:([+-])=(.+))?$/.exec(valor) ?? [];
    const base = etiquetas?.get(nombre);
    if (base === undefined) throw new Error(`La línea no tiene la etiqueta «${nombre ?? valor}»`);
    return Math.max(0, base + (signo ? Number(`${signo}${ajuste}`) : 0));
  }
  return Math.max(0, fin + Number(valor.slice(2)) * (valor.startsWith('-=') ? -1 : 1));
}

/** Indica si el cabezal pasó por un instante, en cualquiera de los dos sentidos. */
export function cruza(antes: number, ahora: number, instante: number) {
  return ahora > antes ? instante > antes && instante <= ahora : instante < antes && instante >= ahora;
}
