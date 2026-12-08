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

test('cambiar movimiento reducido del sistema cancela las animaciones en curso sin reiniciar la app', async () => {
  const fuente = await Bun.file(new URL('./accesibilidad.svelte.ts', import.meta.url)).text();
  const codigo = new Bun.Transpiler({ loader:'ts' }).transformSync(fuente.replace(/\r\n?/g, '\n')
    .replace(/^import[\s\S]*?;\n/, '').replaceAll('export ', ''));
  let cambiar!: () => void, canceladas = 0, escuchas = 0;
  const consulta = { matches:false, addEventListener:(_evento:string, f:() => void) => { cambiar = f; escuchas++; } };
  const documento = { documentElement:{ style:{ setProperty() {} }, dataset:{}, toggleAttribute() {} }, getAnimations:() => [{ cancel:() => canceladas++ }] };
  const crear = new Function('$state','matchMedia','document','window','localStorage','ACCESIBILIDAD_PREDETERMINADA','CLAVE_ACCESIBILIDAD','leerAccesibilidad', `${codigo}; return { iniciarAccesibilidad, movimientoReducido };`);
  const estado = crear((v:unknown) => v, (media: string) => media.includes('motion') ? consulta : { matches: false, addEventListener() {} }, documento, { addEventListener() {} }, { getItem:() => null }, ACCESIBILIDAD_PREDETERMINADA, 'accesibilidad', leerAccesibilidad);
  estado.iniciarAccesibilidad(); estado.iniciarAccesibilidad(); expect(escuchas).toBe(1);
  expect(estado.movimientoReducido()).toBe(false); expect(canceladas).toBe(0);
  consulta.matches = true; cambiar();
  expect(estado.movimientoReducido()).toBe(true); expect(canceladas).toBe(1);
});
