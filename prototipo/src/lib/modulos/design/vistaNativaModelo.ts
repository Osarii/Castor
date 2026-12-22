import type { AreaWeb } from '../internet/geometria';

/** Lugar de la página dentro de la hoja. Un tamaño fijo que no cabe se ve completo, más pequeño. */
export function lugarPagina(hoja: AreaWeb, tamano: string): AreaWeb & { zoom: number } {
  const [ancho, alto] = tamano.split('x').map(Number);
  if (!ancho || !alto) return { ...hoja, zoom: 1 };
  const zoom = Math.min(1, hoja.width / ancho, hoja.height / alto);
  const width = Math.round(ancho * zoom), height = Math.round(alto * zoom);
  return { x: Math.round(hoja.x + (hoja.width - width) / 2), y: hoja.y, width, height, zoom };
}

/** La página siempre queda encima: si un aviso flota sobre su borde de abajo, termina antes. */
export function libreDeAviso(hoja: AreaWeb, aviso: AreaWeb | null): AreaWeb {
  if (!aviso || aviso.x >= hoja.x + hoja.width || aviso.x + aviso.width <= hoja.x || aviso.y >= hoja.y + hoja.height) return hoja;
  const height = Math.floor(aviso.y - hoja.y - 8);
  // Un aviso alto o en otro sitio no puede dejarla sin espacio.
  return height < hoja.height / 2 ? hoja : { ...hoja, height };
}

export type Toque = { x: number; y: number } | { escape: true } | null;
export const esEscape = (toque: Toque): toque is { escape: true } => !!toque && 'escape' in toque;
