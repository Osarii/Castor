export type Metrica = 'entrada' | 'salida' | 'cache_lectura' | 'cache_escritura';
export const METRICAS: Metrica[] = ['entrada', 'salida', 'cache_lectura', 'cache_escritura'];
export type Uso = Partial<Record<Metrica, number>> | null;
export interface Recibo { agent: string; role: string; uso?: Uso }
export interface FilaConsumo {
  run_id: string; objetivo_id: string | null; objetivo_titulo: string | null;
  fase: string | null; fecha: number | null; en_curso: boolean; recibos: Recibo[];
  invocaciones?: number;
}
export interface ListadoConsumo { filas: FilaConsumo[]; ilegibles: number }
export type Precios = Record<string, Partial<Record<Metrica, number>>>;
export interface Total { valores: Partial<Record<Metrica, number>>; faltantes: Record<Metrica, number>; invocaciones: number }

export function sumar(recibos: Recibo[]): Total {
  const total: Total = { valores: {}, faltantes: { entrada: 0, salida: 0, cache_lectura: 0, cache_escritura: 0 }, invocaciones: recibos.length };
  for (const recibo of recibos) for (const metrica of METRICAS) {
    const valor = recibo.uso?.[metrica];
    if (typeof valor === 'number' && Number.isFinite(valor) && valor >= 0) total.valores[metrica] = (total.valores[metrica] ?? 0) + valor;
    else total.faltantes[metrica]++;
  }
  return total;
}

export function proveedor(nombre: string): string { return nombre === 'antigravity' ? 'agy' : nombre; }

export function agrupar(filas: FilaConsumo[], tipo: 'proveedor' | 'objetivo' | 'corrida'): Array<{ clave: string; nombre: string; recibos: Recibo[] }> {
  const grupos = new Map<string, { clave: string; nombre: string; recibos: Recibo[] }>();
  for (const fila of filas) {
    const faltantes = fila.en_curso ? 0 : Math.max(fila.recibos.length ? 0 : 1, (fila.invocaciones ?? 0) - fila.recibos.length);
    const recibos = [...fila.recibos, ...Array.from({ length: faltantes }, () => ({ agent: '', role: '', uso: null }))];
    for (const recibo of recibos) {
      const clave = tipo === 'proveedor' ? proveedor(recibo.agent || 'sin proveedor')
        : tipo === 'objetivo' ? fila.objetivo_id ?? 'directas' : fila.run_id;
      const nombre = tipo === 'objetivo' ? fila.objetivo_titulo ?? 'Corridas directas' : clave;
      const grupo = grupos.get(clave) ?? { clave, nombre, recibos: [] };
      grupo.recibos.push(recibo);
      grupos.set(clave, grupo);
    }
  }
  return [...grupos.values()];
}

export function costoEstimado(recibos: Recibo[], precios: Precios): { valor: number; parcial: boolean; disponible: boolean } {
  let valor = 0;
  let parcial = false;
  let disponible = false;
  for (const recibo of recibos) {
    const tarifa = precios[proveedor(recibo.agent)] ?? {};
    if (!recibo.uso) { parcial = true; continue }
    for (const metrica of METRICAS) {
      const tokens = recibo.uso[metrica];
      if (tokens == null) { parcial = true; continue }
      const precio = tarifa[metrica];
      if (tokens === 0 && precio == null) continue;
      if (precio == null || !Number.isFinite(precio) || precio < 0) { parcial = true; continue }
      valor += tokens * precio / 1_000_000;
      disponible = true;
    }
  }
  return { valor, parcial, disponible };
}
