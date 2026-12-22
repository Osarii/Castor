import type { AreaWeb } from '../internet/geometria';

/** Lugar de la página dentro de la hoja. Un tamaño fijo que no cabe se ve completo, más pequeño. */
export function lugarPagina(hoja: AreaWeb, tamano: string): AreaWeb & { zoom: number } {
  const [ancho, alto] = tamano.split('x').map(Number);
  if (!ancho || !alto) return { ...hoja, zoom: 1 };
  const zoom = Math.min(1, hoja.width / ancho, hoja.height / alto);
  const width = Math.round(ancho * zoom), height = Math.round(alto * zoom);
  return { x: Math.round(hoja.x + (hoja.width - width) / 2), y: hoja.y, width, height, zoom };
}

export type Toque = { x: number; y: number } | { escape: true } | null;
export const esEscape = (toque: Toque): toque is { escape: true } => !!toque && 'escape' in toque;
