import { expect, test } from 'bun:test';
import { gestoHumano, entradaPermitida, siguienteTerminal, tituloTerminal } from './modelo';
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

test('conserva el ID antiguo, distingue ventanas y cuenta también las minimizadas', () => {
  expect(siguienteTerminal([])).toBe('terminal');
  const ids = ['terminal'];
  while (ids.length < 4) ids.push(siguienteTerminal(ids));
  expect(new Set(ids).size).toBe(4);
  expect(() => siguienteTerminal(ids)).toThrow('Máximo de cuatro');
  expect(siguienteTerminal(ids.slice(1))).toBe('terminal');
  expect(siguienteTerminal(['notas', 'inspector'])).toBe('terminal');
});

test('títulos de ventana con proveedor y perfil, sin confundir Gravity con Claude', () => {
  expect(tituloTerminal()).toBe('Nueva terminal');
  expect(tituloTerminal({ clave: 'terminal', repo: '/proyecto' })).toBe('Terminal del proyecto');
  for (const [proveedor, nombre] of [['codex', 'Codex'], ['claude', 'Claude'], ['agy', 'Gravity']] as const) {
    expect(tituloTerminal({ clave: 'terminal', proveedor, nombreCuenta: 'Prueba' })).toBe(`${nombre} · Prueba`);
  }
});
