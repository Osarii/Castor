import { expect, test } from 'bun:test';
import { rangoCatalogo } from './catalogoPaginaModelo';
import type { ResumenElemento } from './catalogoModelo';

test('calcula el rango a partir de la página real, incluso si es parcial', () => {
  const items = Array<ResumenElemento>(3).fill({} as ResumenElemento);
  expect(rangoCatalogo({ pagina: 3, limite: 48, items })).toEqual({ desde: 97, hasta: 99 });
  expect(rangoCatalogo({ pagina: 1, limite: 48, items: [] })).toEqual({ desde: 0, hasta: 0 });
  expect(rangoCatalogo(null)).toEqual({ desde: 0, hasta: 0 });
});
