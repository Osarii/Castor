import { describe, expect, test } from 'bun:test';
import { validarCssVisual } from './validador.js';

test('resuelve variables del pack y rechaza tokens y literales ajenos', () => {
  const css = 'color: var(--color-texto); border-radius: var(--radio-m); max-width: var(--ancho-maximo); font-family: var(--fuente-principal);';
  expect(validarCssVisual(css, CASTOR_MINIMAL).cumple).toBe(true);
  for (const valor of ['color: var(--inexistente)', 'border-radius: var(--inexistente)', 'max-width: var(--inexistente)', 'font-family: var(--inexistente)']) {
    expect(validarCssVisual(valor, CASTOR_MINIMAL).incumplimientos).toContain('Token CSS inexistente: --inexistente.');
  }
  for (const valor of ['color: #123456', 'border-radius: 25px', 'max-width: 2000px', 'font-family: Fantasia']) {
    expect(validarCssVisual(valor, CASTOR_MINIMAL).cumple).toBe(false);
  }
});
import { CASTOR_MINIMAL } from './packs.js';

describe('Correcciones y extensiones del validador visual', () => {
  test('detecta colores con nombre no permitidos (ej. red, blue)', () => {
    const cssConRed = `
      .alerta {
        color: red;
        background: #ffffff;
      }
    `;
    const resRed = validarCssVisual(cssConRed, CASTOR_MINIMAL);
    expect(resRed.cumple).toBe(false);
    expect(resRed.incumplimientos.some((i) => i.includes('red'))).toBe(true);

    const cssConBlue = `
      .enlace {
        background-color: blue;
      }
    `;
    const resBlue = validarCssVisual(cssConBlue, CASTOR_MINIMAL);
    expect(resBlue.cumple).toBe(false);
    expect(resBlue.incumplimientos.some((i) => i.includes('blue'))).toBe(true);
  });

  test('trata transparent, inherit, currentColor y none como palabras clave válidas sin error', () => {
    const cssValido = `
      .boton {
        background: transparent;
        color: inherit;
        border-color: currentColor;
        outline: none;
      }
    `;
    const res = validarCssVisual(cssValido, CASTOR_MINIMAL);
    expect(res.cumple).toBe(true);
    expect(res.incumplimientos).toEqual([]);
  });

  test('permite colores con nombre si su equivalente hexadecimal está en la paleta (ej. white o #ffffff)', () => {
    const cssWhite = `
      .panel {
        background-color: white;
      }
    `;
    // CASTOR_MINIMAL tiene #ffffff en permitidos
    const res = validarCssVisual(cssWhite, CASTOR_MINIMAL);
    expect(res.cumple).toBe(true);
    expect(res.incumplimientos).toEqual([]);
  });

  test('detecta colores hsl() y hsla() fuera de la paleta permitida', () => {
    // hsl(0, 100%, 50%) es rojo (#ff0000), no permitido en Castor Minimal
    const cssHsl = `
      .banner {
        color: hsl(0, 100%, 50%);
      }
    `;
    const resHsl = validarCssVisual(cssHsl, CASTOR_MINIMAL);
    expect(resHsl.cumple).toBe(false);
    expect(resHsl.incumplimientos.some((i) => i.includes('HSL'))).toBe(true);

    const cssHsla = `
      .fondo {
        background: hsla(280, 80%, 40%, 0.5);
      }
    `;
    const resHsla = validarCssVisual(cssHsla, CASTOR_MINIMAL);
    expect(resHsla.cumple).toBe(false);
    expect(resHsla.incumplimientos.some((i) => i.includes('HSL'))).toBe(true);
  });

  test('detecta tipografía no autorizada en la abreviatura font:', () => {
    const cssFontShorthand = `
      h1 {
        font: 14px Comic Sans;
      }
    `;
    const res = validarCssVisual(cssFontShorthand, CASTOR_MINIMAL);
    expect(res.cumple).toBe(false);
    expect(res.incumplimientos.some((i) => i.includes('comic sans'))).toBe(true);
  });

  test('detecta tipografía en abreviatura font: con modificadores de peso y estilo', () => {
    const cssFontCompleto = `
      p {
        font: italic bold 16px/1.5 "Papyrus", cursive;
      }
    `;
    const res = validarCssVisual(cssFontCompleto, CASTOR_MINIMAL);
    expect(res.cumple).toBe(false);
    expect(res.incumplimientos.some((i) => i.includes('papyrus') || i.includes('cursive'))).toBe(true);
  });

  test('acepta fuentes autorizadas en la abreviatura font:', () => {
    const cssFontValido = `
      h2 {
        font: 600 18px/1.2 Inter, sans-serif;
      }
    `;
    const res = validarCssVisual(cssFontValido, CASTOR_MINIMAL);
    expect(res.cumple).toBe(true);
    expect(res.incumplimientos).toEqual([]);
  });
});
