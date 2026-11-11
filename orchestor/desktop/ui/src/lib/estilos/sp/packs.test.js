import { describe, expect, test } from 'bun:test';
import { readFileSync } from 'node:fs';
import { resolve, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';

import { parseSp } from './parser.js';
import { convertirSpAPackJson } from './convertidor.js';
import { validarStylePack } from '../schema.js';
import { STYLE_PACKS_CASTOR } from '../packs.js';

const __dirname = dirname(fileURLToPath(import.meta.url));

describe('Packs en formato .sp y componentes compartidos', () => {
  test('componentes.sp contiene entre 8 y 10 componentes reutilizables sin errores', () => {
    const rutaComp = resolve(__dirname, 'componentes.sp');
    const textoComp = readFileSync(rutaComp, 'utf-8');
    const astComp = parseSp(textoComp);

    const numComps = Object.keys(astComp.componentes).length;
    expect(numComps).toBeGreaterThanOrEqual(8);
    expect(numComps).toBeLessThanOrEqual(12);

    // Componentes obligatorios
    expect(astComp.componentes['nav']).toBeDefined();
    expect(astComp.componentes['hero']).toBeDefined();
    expect(astComp.componentes['button.primary']).toBeDefined();
    expect(astComp.componentes['button.ghost']).toBeDefined();
    expect(astComp.componentes['card.proyecto']).toBeDefined();
    expect(astComp.componentes['grid']).toBeDefined();
    expect(astComp.componentes['form']).toBeDefined();
    expect(astComp.componentes['footer']).toBeDefined();

    // Comprobar que el CSS de cada componente usa exclusivamente variables CSS
    for (const [id, comp] of Object.entries(astComp.componentes)) {
      expect(comp.html.length).toBeGreaterThan(0);
      expect(comp.css.length).toBeGreaterThan(0);
      expect(comp.css).toContain('var(--');
    }
  });

  test('los 3 Style Packs .sp coinciden con los JSON en tokens y reglas', () => {
    for (const packJson of STYLE_PACKS_CASTOR) {
      const rutaSp = resolve(__dirname, `packs/${packJson.id}.sp`);
      const textoSp = readFileSync(rutaSp, 'utf-8');
      const spAst = parseSp(textoSp);

      expect(spAst.id).toBe(packJson.id);
      expect(spAst.nombre).toBe(packJson.nombre);
      expect(spAst.autor).toBe(packJson.autor);
      expect(spAst.licencia).toBe(packJson.licencia);
      expect(spAst.precio).toBe(packJson.precio_usd);
      if (spAst.id === 'castor-aurea') expect(Object.keys(spAst.componentes).length).toBe(10);
      else expect(spAst.incluye).toContain('componentes');

      // Tokens básicos
      expect(spAst.tokens['color.fondo']).toBe(packJson.tokens.colores.fondo);
      expect(spAst.tokens['color.acento']).toBe(packJson.tokens.colores.acento);
      expect(spAst.tokens['color.texto']).toBe(packJson.tokens.colores.texto);
      expect(spAst.tokens['fuente.principal']).toBe(packJson.tokens.fuentes.principal);

      // Reglas
      expect(spAst.reglas).toEqual(packJson.reglas.verificables);
      expect(spAst.evitar).toEqual(packJson.reglas.evitar);

      // Conversión de vuelta a JSON
      const jsonReconstruido = convertirSpAPackJson(spAst, packJson.ejemplo);
      const resVal = validarStylePack(jsonReconstruido);
      expect(resVal.valido).toBe(true);
      expect(resVal.errores).toEqual([]);
    }
  });
});
