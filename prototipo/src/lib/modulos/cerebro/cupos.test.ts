import { expect, test } from 'bun:test';
import { configurarCupos, estadoBloqueo } from './cupos';
const modelos = { codex: 'economico, caro', claude: '', agy: '' };
test('apagado conserva modelos y presupuesto habituales; valida los controles activos', () => {
  expect(configurarCupos(false, false, undefined, false, modelos)).toEqual({ recordar: false, diario: null, escalera: {} });
  expect(configurarCupos(true, true, 20, true, modelos)).toEqual({ recordar: true, diario: 20, escalera: { codex: ['economico', 'caro'] } });
  for (const n of [0, -1, 1.5, NaN, Infinity, undefined, 1000001]) expect(() => configurarCupos(false, true, n, false, modelos)).toThrow();
  for (const m of ['uno', 'uno,uno', 'uno,--peligro', 'uno,$(comando)', '']) expect(() => configurarCupos(false, false, undefined, true, { ...modelos, codex: m })).toThrow();
});
test('distingue sin dato, espera sin fecha, reinicio futuro y reinicio alcanzado', () => {
  expect(estadoBloqueo(null)).toContain('No garantiza');
  expect(estadoBloqueo({ hasta: null, desde_ms: 0 })).toContain('confirmar disponibilidad');
  expect(estadoBloqueo({ hasta: 10, desde_ms: 0 }, 1000)).toContain('Sin cuota hasta');
  expect(estadoBloqueo({ hasta: 10, desde_ms: 0 }, 10000)).toContain('próximo turno autorizado');
});
