import { expect, test } from 'bun:test';
import { cargadoresPaneles, mensajesPaneles } from './registro';
import { gruposNavegacion } from '$lib/shell/navegacionModelo';

test('Cerebro y Apps se registran una vez y conservan la carga diferida', () => {
  for (const id of ['cerebro', 'apps'] as const) {
    expect(gruposNavegacion.flatMap(g => g.pestanas.map(p => p.id)).filter(p => p === id)).toHaveLength(1);
    expect(typeof cargadoresPaneles[id]).toBe('function');
    expect(mensajesPaneles[id]).toHaveLength(2);
  }
  expect(typeof cargadoresPaneles.skills).toBe('function');
});
