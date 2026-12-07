import { expect, test } from 'bun:test';
import { fuenteMarcaUnicorn, usarRespaldoFigura } from './figuraAsciiModelo';

test('la escena requiere WebGL y se reemplaza ante movimiento reducido o un fallo', () => {
  expect(usarRespaldoFigura({ reducido: false, webgl: true })).toBe(false);
  expect(usarRespaldoFigura({ reducido: true, webgl: true })).toBe(true);
  expect(usarRespaldoFigura({ reducido: false, webgl: false })).toBe(true);
  expect(usarRespaldoFigura({ reducido: false, webgl: true, fallo: true })).toBe(true);
});

test('la marca HTML usa el arte local y conserva las otras fuentes de imagen', () => {
  expect(fuenteMarcaUnicorn('https://assets.unicorn.studio/media/made_in_us_small_web.svg'))
    .toBe('/vendor/unicornstudio/recursos/free_user_logo.png');
  expect(fuenteMarcaUnicorn('/vendor/unicornstudio/recursos/1aa.png'))
    .toBe('/vendor/unicornstudio/recursos/1aa.png');
});
