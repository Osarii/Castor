// Cálculo puro de nodos, aristas y encuadre del lienzo (sin estado ni DOM: fácil de probar).
import type { Edge, Node } from '@xyflow/svelte';
import type { Proyecto } from '$lib/tipos';

export const ANCHO_PROYECTO = 300;
export const ANCHO_ETAPA = 260;
const SEPARACION = 64;
const HUECO = 72;
/** Margen del encuadre: a la izquierda deja sitio a la barra flotante. */
export const MARGEN = { left: '290px', right: '70px', top: '80px', bottom: '96px' } as const;

export const idTarjeta = (proyecto: string) => 'pc-' + proyecto;
export const proyectoDeTarjeta = (id: string) => id.slice(3);

/** Las etapas van en fila a la derecha de su tarjeta, con un leve zigzag. */
export function posEtapa(p: Pick<Proyecto, 'x' | 'y'>, i: number) {
  return { x: p.x + ANCHO_PROYECTO + HUECO + i * (ANCHO_ETAPA + SEPARACION), y: p.y + (i % 2 ? -18 : 14) };
}

/** Una tarjeta por proyecto; solo el abierto despliega sus etapas conectadas. */
export function construir(lista: Proyecto[], abierto: string | null, nuevos: Set<string>): [Node[], Edge[]] {
  const ns: Node[] = [], es: Edge[] = [];
  for (const p of lista) {
    ns.push({
      id: idTarjeta(p.id), type: 'proyecto', position: { x: p.x, y: p.y },
      data: { p, abierto: abierto === p.id },
      class: [abierto && abierto !== p.id ? 'atenuado' : '', nuevos.has(p.id) ? 'entra' : ''].join(' '),
    });
    if (abierto !== p.id) continue;
    p.etapas.forEach((e, i) => {
      ns.push({ id: e.id, type: 'etapa', position: posEtapa(p, i), data: { e, i, ultima: i === p.etapas.length - 1 }, class: 'etapa-nodo' });
      const desde = i ? p.etapas[i - 1].id : idTarjeta(p.id);
      es.push({ id: `${desde}>${e.id}`, source: desde, target: e.id, class: `arista d${i} ${e.arista ?? ''}`, selectable: false });
    });
  }
  return [ns, es];
}

/** Rectángulo a encuadrar: el proyecto abierto con sus etapas, o todas las tarjetas. */
export function limites(lista: Proyecto[], abierto: string | null) {
  const p = abierto ? lista.find((x) => x.id === abierto) : undefined;
  if (p) {
    const fin = posEtapa(p, p.etapas.length - 1).x + ANCHO_ETAPA;
    return { x: p.x, y: p.y - 130, width: fin - p.x, height: 260 };
  }
  const xs = lista.map((x) => x.x), ys = lista.map((x) => x.y);
  const x0 = Math.min(...xs), y0 = Math.min(...ys) - 50;
  return { x: x0, y: y0, width: Math.max(...xs) + ANCHO_PROYECTO - x0, height: Math.max(...ys) + 50 - y0 };
}
