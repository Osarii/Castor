import { recibosParaConteo } from './atribucionConsumoModelo';

export type Metrica = 'entrada' | 'salida' | 'cache_lectura' | 'cache_escritura';
export const METRICAS: Metrica[] = ['entrada', 'salida', 'cache_lectura', 'cache_escritura'];
export type Uso = Partial<Record<Metrica, number>> | null;
export interface Recibo { agent: string; role: string; uso?: Uso; modelo?: string | null; fecha_ms?: number | null; costo_api?: { usd: number | null; fecha_tarifa: string | null }; exit_code?: number }
export interface FilaConsumo {
  run_id: string; objetivo_id: string | null; objetivo_titulo: string | null;
  fase: string | null; fecha: number | null; en_curso: boolean; recibos: Recibo[]; invocaciones?: number;
  proveedores_sin_recibo?: Record<string, number>;
}
export interface ListadoConsumo { filas: FilaConsumo[]; ilegibles: number }
export type Precios = Record<string, Partial<Record<Metrica, number>>>;
export interface Total { valores: Partial<Record<Metrica, number>>; faltantes: Record<Metrica, number>; invocaciones: number }

export function abreviarTokens(valor: number): string {
  if (valor < 1_000) return valor.toLocaleString('es');
  const escala = valor < 1_000_000 ? 1_000 : 1_000_000;
  const cifra = valor / escala;
  return `${new Intl.NumberFormat('es', { maximumFractionDigits: cifra < 10 ? 1 : 0 }).format(cifra)} ${escala === 1_000 ? 'mil' : 'M'}`;
}

export const TARIFAS_CONSULTADAS_EN = '2026-11-27';
// USD por millón, consultado en las fuentes oficiales:
// https://platform.claude.com/docs/en/about-claude/pricing
// https://developers.openai.com/api/docs/pricing
// https://ai.google.dev/gemini-api/docs/pricing
const TARIFAS: Record<string, [number, number, number, number?]> = {
  'fable-5-2': [8, 40, .20, 10], 'fable-5-1': [10, 50, .25, 12.50], 'fable-5': [10, 50, 1, 12.50],
  'opus-5-5': [4, 20, .20, 5], 'opus-5': [5, 25, .50, 6.25], 'opus-4-8': [5, 25, .50, 6.25],
  'opus-4-7': [5, 25, .50, 6.25], 'opus-4-6': [5, 25, .50, 6.25], 'opus-4-5': [5, 25, .50, 6.25],
  'sonnet-5-5': [2, 10, .10, 2.50], 'sonnet-5': [2, 10, .20, 2.50],
  'sonnet-4-6': [3, 15, .30, 3.75], 'sonnet-4-5': [3, 15, .30, 3.75],
  'haiku-5-5': [.10, .50, .01, .125], 'haiku-4-5': [1, 5, .10, 1.25],
  'gpt-6-sol': [2, 10, .20, 2.50], 'gpt-6.2-sol': [2, 10, .10, 2.50], 'gpt-6.1-sol': [2, 10, .10, 2.50],
  'gpt-6-astra': [10, 50, 1, 12.50], 'gpt-6.2-astra': [8, 40, .40, 10],
  'gpt-6.1-terra': [1, 5, .05, 1.25], 'gpt-6-luna': [.10, .50, .01, .125],
  'gpt-5.6-sol': [4, 20, .40], 'gpt-5.6-terra': [2, 12, .20], 'gpt-5.6-luna': [.20, 1.20, .02],
  'gpt-5.5': [5, 30, .50], 'gpt-5.4': [2.50, 15, .25], 'gpt-5.4-mini': [.75, 4.50, .075],
  'gpt-5.3-codex': [1.75, 14, .175],
  'gemini-4-argon': [2, 10, .10], 'gemini-4-carbon': [2, 10, .10],
  'gemini-4-neon': [3, 15, .15], 'gemini-4-hydrogen': [1.50, 7.50, .075],
  'gemini-3.8-flash': [.75, 3.75, .075], 'gemini-3.6-flash': [.75, 3.75, .075],
  'gemini-3.5-flash-lite': [.30, 2.50, .03], 'gemini-3.1-pro-preview': [2, 12, .20]
};

export function modeloClave(modelo?: string | null): string | null {
  if (!modelo) return null;
  const nombre = modelo.toLowerCase().replace(/^claude-/, '').replace(/-\d{8}$/, '').replace(/\./g, '-');
  if (nombre in TARIFAS) return nombre;
  return modelo.toLowerCase() in TARIFAS ? modelo.toLowerCase() : null;
}

export function tarifaModelo(modelo?: string | null, fechaMs?: number | null, uso?: Uso, ajustes: Precios = {}): Partial<Record<Metrica, number>> | null {
  if (!modelo) return null;
  if (ajustes[modelo]) return ajustes[modelo];
  const clave = modeloClave(modelo);
  if (!clave) return null;
  let [entrada, salida, lectura, escritura] = TARIFAS[clave];
  const fecha = fechaMs == null ? null : new Date(fechaMs).toISOString().slice(0, 10);
  if (!fecha && ['gemini-4-argon', 'gemini-4-carbon', 'gemini-3.8-flash', 'gemini-3.6-flash'].includes(clave)) return null;
  if (clave === 'haiku-5-5' && (uso?.entrada == null || uso.cache_lectura == null || uso.cache_escritura == null)) return null;
  if (clave === 'gemini-3.1-pro-preview' && (uso?.entrada == null || uso.cache_lectura == null)) return null;
  if (clave === 'haiku-5-5' && uso && (uso.entrada ?? 0) + (uso.cache_lectura ?? 0) + (uso.cache_escritura ?? 0) > 100_000) {
    [entrada, salida, lectura, escritura] = [.50, 2.50, .05, .625];
  }
  if (clave === 'gemini-3.1-pro-preview' && uso && (uso.entrada ?? 0) + (uso.cache_lectura ?? 0) > 200_000) {
    [entrada, salida, lectura] = [4, 18, .40];
  }
  if ((clave === 'gemini-4-argon' || clave === 'gemini-4-carbon') && fecha && fecha >= '2026-12-01') [entrada, salida, lectura] = [4, 20, .20];
  if ((clave === 'gemini-3.8-flash' || clave === 'gemini-3.6-flash') && fecha && fecha >= '2027-01-01') [entrada, salida, lectura] = [1.50, 7.50, .15];
  return { entrada, salida, cache_lectura: lectura, ...(escritura == null ? {} : { cache_escritura: escritura }) };
}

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

export function agrupar(filas: FilaConsumo[], tipo: 'proveedor' | 'modelo' | 'dia' | 'objetivo' | 'corrida'): Array<{ clave: string; nombre: string; recibos: Recibo[] }> {
  const grupos = new Map<string, { clave: string; nombre: string; recibos: Recibo[] }>();
  for (const fila of filas) {
    for (const recibo of recibosParaConteo(fila)) {
      const clave = tipo === 'proveedor' ? proveedor(recibo.agent || 'sin proveedor')
        : tipo === 'modelo' ? recibo.modelo || 'Modelo sin dato'
        : tipo === 'dia' ? recibo.fecha_ms ? new Date(recibo.fecha_ms).toLocaleDateString('es') : 'Fecha sin dato'
        : tipo === 'objetivo' ? fila.objetivo_id ?? 'directas' : fila.run_id;
      const nombre = tipo === 'objetivo' ? fila.objetivo_titulo ?? 'Corridas directas' : clave;
      const grupo = grupos.get(clave) ?? { clave, nombre, recibos: [] };
      grupo.recibos.push(recibo);
      grupos.set(clave, grupo);
    }
  }
  return [...grupos.values()];
}

export function costoEstimado(recibos: Recibo[], precios: Precios = {}): { valor: number; parcial: boolean; disponible: boolean } {
  let valor = 0, parcial = false, disponible = false;
  for (const recibo of recibos) {
    if (recibo.costo_api?.usd != null) {
      valor += recibo.costo_api.usd;
      disponible = true;
      continue;
    }
    const tarifa = tarifaModelo(recibo.modelo, recibo.fecha_ms, recibo.uso, precios);
    if (!recibo.uso || !tarifa) { parcial = true; continue; }
    for (const metrica of METRICAS) {
      const tokens = recibo.uso[metrica];
      if (tokens == null) { parcial = true; continue; }
      const precio = tarifa[metrica];
      if (tokens === 0 && precio == null) continue;
      if (precio == null) { parcial = true; continue; }
      valor += tokens * precio / 1_000_000;
      disponible = true;
    }
  }
  return { valor, parcial, disponible };
}
