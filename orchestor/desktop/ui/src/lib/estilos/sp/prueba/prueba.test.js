import { test, expect } from 'bun:test';
import { ejecutar, montar, usoEventos } from './ejecutar.js';
import { PAGINAS } from './paginas.js';

test('montaje seco prepara todas las combinaciones sin agente', async () => {
  for (const pagina of Object.keys(PAGINAS)) for (const condicion of ['A', 'B', 'C']) {
    const m = montar(condicion, pagina);
    expect(m.prompt).toContain(PAGINAS[pagina]);
    expect(m.archivo).toBe(condicion === 'A' ? 'pagina.sp' : 'index.html');
  }
  const res = await ejecutar({ dryRun: true, solo: 'producto' });
  expect(res.corridas).toBe(0);
});

test('suma el uso de todos los turnos de JSONL', () => {
  expect(usoEventos('{"type":"turn.completed","usage":{"input_tokens":10,"cached_input_tokens":4,"output_tokens":3}}\n{"type":"turn.completed","usage":{"input_tokens":7,"cached_input_tokens":2,"output_tokens":5}}').entrada).toBe(17);
});
