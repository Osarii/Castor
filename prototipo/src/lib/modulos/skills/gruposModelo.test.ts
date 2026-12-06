import { expect, test } from 'bun:test';
import { esClaveGrupo, GRUPOS_CATALOGO, infoGrupo } from './gruposModelo';

test('las pastillas muestran las claves de grupo que devuelve el catálogo', () => {
  expect(new Set(GRUPOS_CATALOGO.map(grupo => grupo.id)).size).toBe(10);
  expect(esClaveGrupo('web-diseno')).toBe(true);
  expect(infoGrupo('web-diseno').nombre).toBe('Web y diseño');
  expect(esClaveGrupo('todas')).toBe(false);
});
