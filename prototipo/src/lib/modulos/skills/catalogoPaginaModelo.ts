import type { RespuestaCatalogo } from './catalogoModelo';

export function rangoCatalogo(respuesta: Pick<RespuestaCatalogo, 'pagina' | 'limite' | 'items'> | null) {
  if (!respuesta?.items.length) return { desde: 0, hasta: 0 };
  const desde = (respuesta.pagina - 1) * respuesta.limite + 1;
  return { desde, hasta: desde + respuesta.items.length - 1 };
}
