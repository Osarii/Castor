import type { ObjetivoPersistente } from '$lib/servicios/objetivos';

export function conciliarObjetivos(actuales: ObjetivoPersistente[], nuevos: ObjetivoPersistente[]) {
  const porId = new Map(actuales.map(objetivo => [objetivo.id, objetivo]));
  const filas = nuevos.map(nuevo => {
    const previo = porId.get(nuevo.id);
    return previo && JSON.stringify(previo) === JSON.stringify(nuevo) ? previo : nuevo;
  });
  return filas.length === actuales.length && filas.every((fila, i) => fila === actuales[i]) ? actuales : filas;
}
