export interface TarifaApi {
  fecha: string;
  entrada: number;
  salida: number;
  cache_lectura: number | null;
  cache_escritura: number | null;
}

export interface ConfigCostosApi {
  tarifas: Record<string, TarifaApi>;
  topes: Record<string, number>;
}

export function editarTope(topes: ConfigCostosApi['topes'], proyecto: string, usd: string) {
  const salida = { ...topes };
  if (!usd.trim()) delete salida[proyecto];
  else {
    const n = Number(usd);
    if (!Number.isFinite(n) || n <= 0 || n > 1_000_000) throw new Error('El tope debe ser mayor que cero y de hasta USD 1 000 000.');
    salida[proyecto] = n;
  }
  return salida;
}
