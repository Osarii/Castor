import { expect, test } from 'bun:test';
import { cargadoresPaneles, mensajesPaneles, panelesHerramientas } from './registro';

test('Cerebro y Apps se registran una vez y conservan la carga diferida', () => {
  for (const id of ['cerebro', 'apps'] as const) {
    expect(panelesHerramientas.filter(p => p.id === id)).toHaveLength(1);
    expect(typeof cargadoresPaneles[id]).toBe('function');
    expect(mensajesPaneles[id]).toHaveLength(2);
  }
  expect(typeof cargadoresPaneles.skills).toBe('function');
});
