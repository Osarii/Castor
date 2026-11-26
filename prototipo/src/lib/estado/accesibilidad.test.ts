import { describe, expect, test } from 'bun:test';
import { ACCESIBILIDAD_PREDETERMINADA, leerAccesibilidad, normalizarAccesibilidad, TAMANIOS_TEXTO, MODOS_COLOR } from './accesibilidad';

describe('preferencias de accesibilidad guardadas', () => {
  test('acepta las opciones admitidas sin perder combinaciones', () => {
    for (const texto of TAMANIOS_TEXTO) for (const colores of MODOS_COLOR) {
      const preferencia = { texto, colores, reducirMovimiento: true };
      expect(leerAccesibilidad(JSON.stringify(preferencia))).toEqual(preferencia);
    }
  });
  test('recupera una configuración usable ante almacenamiento antiguo o corrupto', () => {
    for (const texto of [null, '', '{', 'null', '[]', 'false', '"texto"']) {
      expect(leerAccesibilidad(texto)).toEqual(ACCESIBILIDAD_PREDETERMINADA);
    }
    expect(leerAccesibilidad('{"texto":125}')).toEqual({ ...ACCESIBILIDAD_PREDETERMINADA, texto: 125 });
  });
  test('rechaza tamaños extremos, colores desconocidos y booleanos falsos', () => {
    for (const texto of [-100, 0, 10, 151, 10000, NaN, Infinity, '150']) {
      expect(normalizarAccesibilidad({ texto, colores: 'filtro-desconocido', reducirMovimiento: 'false' })).toEqual(ACCESIBILIDAD_PREDETERMINADA);
    }
    expect(normalizarAccesibilidad({ texto: 150, colores: 'rojo-verde', reducirMovimiento: false, otra: 'no se guarda' })).toEqual({ texto: 150, colores: 'rojo-verde', reducirMovimiento: false });
  });
});
