import { expect, test } from 'bun:test';
import { describirEscenario } from './escenario';
import { FONDO_INICIAL } from '$lib/shell/fondos';

test('el escenario distingue GIF, imagen mostrada, Retina y tamaño de ventana', () => {
  const texto = describirEscenario({ ...FONDO_INICIAL, tipo: 'imagen' }, 'image/gif', { ancho: 1920, alto: 1080 }, { ancho: 1440, alto: 900 }, 2, 'dark');
  for (const dato of ['imagen · image/gif', '1920 × 1080 px', '1440 × 900 CSS px', '2880 × 1800 físicos', 'DPR 2', 'atenuación 20%', 'cubrir', 'dark']) expect(texto).toContain(dato);
  expect(describirEscenario(FONDO_INICIAL, '', null, { ancho: 800, alto: 600 }, 1, 'light')).toContain('imagen no corresponde');
});
