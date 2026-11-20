import { describe, expect, test } from 'bun:test';
import { crearTraza, formatMs, marcasTiempo } from './trazaModelo';

const recibo = (start_ms?: number, end_ms?: number, exit_code = 0) => ({ agent: 'codex', role: 'implementer', executable: 'codex', termination: 'exit', exit_code, start_ms, end_ms });

describe('traza real', () => {
  test('ordena por inicio y agrega el activo hasta elapsed_ms', () => {
    const t = crearTraza({ receipts: [recibo(500, 700), recibo(100, 300)], active: { agent: 'claude', role: 'supervisor', start_ms: 800 }, elapsed_ms: 950 });
    expect(t.spans.map((s) => s.inicio)).toEqual([100, 500, 800]);
    expect(t.spans[2]).toMatchObject({ fin: 950, estado: 'corriendo' });
    expect(t.duracion).toBe(950);
  });
  test('marca errores y omite recibos sin tiempos', () => {
    expect(crearTraza({ receipts: [recibo(), recibo(0, 740, 1)] }).spans).toMatchObject([{ estado: 'error', fin: 740 }]);
    expect(crearTraza({ receipts: [recibo()] }).spans).toEqual([]);
  });
  test('marcas legibles y formatos', () => {
    expect(marcasTiempo(1200)).toEqual([0, 250, 500, 750, 1000]);
    expect(marcasTiempo(600000).length).toBeLessThanOrEqual(8);
    expect(formatMs(740)).toBe('740ms');
    expect(formatMs(1180)).toBe('1.18s');
    expect(formatMs(12400)).toBe('12.4s');
  });
});
