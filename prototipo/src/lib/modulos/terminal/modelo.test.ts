import { expect, test } from 'bun:test';
import { gestoHumano, entradaPermitida } from './modelo';
import { abrirTerminalHumana } from './servicio';
test('rechaza eventos sintéticos de modelos y del puente', () => {
  expect(gestoHumano(new Event('click'))).toBe(false);
  expect(gestoHumano(new Event('keydown'))).toBe(false);
  expect(gestoHumano({ isTrusted: true })).toBe(true);
});
test('admite el texto confirmado de IME sin autorizar respuestas automáticas del PTY', () => {
  expect(entradaPermitida(false, 'á', 'á')).toBe(true);
  expect(entradaPermitida(false, 'otra', 'á')).toBe(false);
  expect(entradaPermitida(false, '\x1b[1;2R', '')).toBe(false);
  expect(entradaPermitida(false, '\x1b[1;2R', '\x1b[1;2R')).toBe(false);
  expect(entradaPermitida(true, '\r', '')).toBe(true);
});
test('la apertura sintética no llega a cargar estado ni a invocar Tauri', async () => {
  await expect(abrirTerminalHumana(new Event('click'), { proveedor: 'codex', cuenta: 'predeterminada' })).resolves.toBeUndefined();
});
