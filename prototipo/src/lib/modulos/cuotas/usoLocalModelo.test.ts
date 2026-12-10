import { expect, test } from 'bun:test';
import { ventanas, type Lectura } from './modelo';
import { costoApiAproximado, formatoUsd } from './usoLocalModelo';

test('el historial local muestra tokens en cada ventana sin porcentajes ni reinicios', () => {
  const lectura: Lectura = { proveedor: 'claude', cuenta: 'predeterminada', recibidoEn: 0, motivo: null, datos: null,
    usoLocal: { ultimasCincoHoras: 0, ultimosSieteDias: 12 } };
  const filas = ventanas(lectura);
  expect(filas.map(f => f.tokensLocales)).toEqual([0, 12]);
  expect(filas.map(f => [f.usado, f.restante, f.reinicio])).toEqual([[null, null, 'Sin dato'], [null, null, 'Sin dato']]);
  expect(ventanas({ ...lectura, usoLocal: { ultimasCincoHoras: -1, ultimosSieteDias: NaN } }).map(f => f.tokensLocales)).toEqual([null, null]);
});

test('el costo aproximado por API usa las tarifas públicas y marca los modelos sin tarifa', () => {
  const uso = {
    ultimasCincoHoras: 0, ultimosSieteDias: 0,
    modelosCincoHoras: [
      { modelo: 'claude-sonnet-5-5', entrada: 1_000_000, salida: 100_000, cacheLectura: 2_000_000, cacheEscritura: 0 },
      { modelo: 'modelo-raro', entrada: 10, salida: 0, cacheLectura: 0, cacheEscritura: 0 },
      { modelo: 'gpt-6.2-sol', entrada: 0, salida: 0, cacheLectura: 0, cacheEscritura: 0 },
    ],
  };
  const costo = costoApiAproximado(uso, 300)!;
  // Sonnet 5.5: 2 USD entrada, 10 salida, 0,10 lectura de caché por millón.
  expect(costo.usd).toBeCloseTo(2 + 1 + 0.2, 6);
  expect(costo.modelosSinTarifa).toEqual(['modelo-raro']);
  expect(costoApiAproximado(uso, 10080)).toBeNull();
  expect(costoApiAproximado(null, 300)).toBeNull();
  expect(formatoUsd(3.2)).toContain('3,20');
  // Con 10 USD o más no hay decimales; antes lanzaba un RangeError y tumbaba Ajustes → Cuentas.
  for (const usd of [10, 12.6, 1234.5, NaN]) expect(() => formatoUsd(usd)).not.toThrow();
  expect(formatoUsd(12.6)).toContain('13');
});

test('cada ventana de la lectura trae su costo aproximado', () => {
  const lectura: Lectura = { proveedor: 'codex', cuenta: 'trabajo', recibidoEn: 0, motivo: null, datos: null,
    usoLocal: { ultimasCincoHoras: 1, ultimosSieteDias: 1, modelosCincoHoras: [], modelosSieteDias: [{ modelo: 'gpt-6.2-sol', entrada: 1_000_000, salida: 0, cacheLectura: 0, cacheEscritura: 0 }] } };
  const [cinco, semana] = ventanas(lectura);
  expect(cinco.costoApi?.usd).toBe(0);
  expect(semana.costoApi?.usd).toBeCloseTo(2, 6);
});
