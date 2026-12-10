import { tarifaModelo } from '$lib/servicios/consumo';

export type UsoModelo = { modelo: string; entrada: number; salida: number; cacheLectura: number; cacheEscritura: number };
export type UsoLocal = {
  ultimasCincoHoras: number;
  ultimosSieteDias: number;
  modelosCincoHoras?: UsoModelo[];
  modelosSieteDias?: UsoModelo[];
};

export function tokensLocales(uso: UsoLocal | null | undefined, minutos: number): number | null {
  const valor = minutos === 300 ? uso?.ultimasCincoHoras : minutos === 10080 ? uso?.ultimosSieteDias : undefined;
  return typeof valor === 'number' && Number.isSafeInteger(valor) && valor >= 0 ? valor : null;
}

export type CostoApiAproximado = { usd: number; modelosSinTarifa: string[] };

const cantidad = (n: unknown) => typeof n === 'number' && Number.isFinite(n) && n >= 0 ? n : 0;

/**
 * Cuánto habría costado por API el uso local de la ventana, con las tarifas
 * públicas por millón de tokens. Los modelos sin tarifa conocida se informan aparte.
 */
export function costoApiAproximado(uso: UsoLocal | null | undefined, minutos: number, ahora = Date.now()): CostoApiAproximado | null {
  const modelos = minutos === 300 ? uso?.modelosCincoHoras : minutos === 10080 ? uso?.modelosSieteDias : undefined;
  if (!Array.isArray(modelos)) return null;
  let usd = 0;
  const modelosSinTarifa: string[] = [];
  for (const m of modelos) {
    const tokens = { entrada: cantidad(m.entrada), salida: cantidad(m.salida), cache_lectura: cantidad(m.cacheLectura), cache_escritura: cantidad(m.cacheEscritura) };
    if (tokens.entrada + tokens.salida + tokens.cache_lectura + tokens.cache_escritura === 0) continue;
    const tarifa = tarifaModelo(m.modelo, ahora, tokens);
    if (!tarifa) { modelosSinTarifa.push(m.modelo); continue; }
    usd += (tokens.entrada * (tarifa.entrada ?? 0)
      + tokens.salida * (tarifa.salida ?? 0)
      + tokens.cache_lectura * (tarifa.cache_lectura ?? tarifa.entrada ?? 0)
      + tokens.cache_escritura * (tarifa.cache_escritura ?? tarifa.entrada ?? 0)) / 1_000_000;
  }
  return { usd, modelosSinTarifa };
}

export function formatoUsd(usd: number): string {
  const decimales = Math.abs(usd) < 10 ? 2 : 0;
  return new Intl.NumberFormat('es-CR', { style: 'currency', currency: 'USD', minimumFractionDigits: decimales, maximumFractionDigits: decimales }).format(Number.isFinite(usd) ? usd : 0);
}
