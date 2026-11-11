import { describe, expect, test } from 'bun:test';
import { readFileSync } from 'node:fs';
import { resolve, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';

import { compilarPagina } from './compilar.js';
import { validarCssVisual } from '../validador.js';
import { STYLE_PACKS_POR_ID } from '../packs.js';

const __dirname = dirname(fileURLToPath(import.meta.url));

describe('Compilador determinista de páginas .sp', () => {
  const packs = ['castor-minimal', 'castor-aurea', 'castor-monolito'];

  test('los ejemplos cumplen con cada pack', () => {
    for (const ejemplo of ['ejemplo-1.sp', 'ejemplo-2.sp']) {
      const spec = readFileSync(resolve(__dirname, 'ejemplos', ejemplo), 'utf-8');
      for (const packId of packs) {
        const { css } = compilarPagina(spec, { packPredeterminado: packId, permitirRaw: true });
        expect(validarCssVisual(css, STYLE_PACKS_POR_ID[packId]).incumplimientos).toEqual([]);
      }
    }
  });

  test('el pack desconocido se informa antes de validar huecos', () => {
    expect(() => compilarPagina('pack nada\nhero')).toThrow(/Pack desconocido: "nada"/);
  });

  test('compilación es 100% determinista (misma entrada -> misma salida byte a byte)', () => {
    const spec = `pack castor-minimal
nav enlaces="Inicio,Contacto"
hero titulo="Bienvenido" subtitulo="Texto descriptivo" cta=button.primary("Entrar")
footer texto="2026"
`;
    const res1 = compilarPagina(spec);
    const res2 = compilarPagina(spec);

    expect(res1.html).toBe(res2.html);
    expect(res1.css).toBe(res2.css);
    expect(res1.tokensCss).toBe(res2.tokensCss);
    expect(res1.documentoCompleto).toBe(res2.documentoCompleto);
  });

  test('compila ejemplo-1.sp con los 3 packs sin errores', () => {
    const rutaEj1 = resolve(__dirname, 'ejemplos/ejemplo-1.sp');
    const spec = readFileSync(rutaEj1, 'utf-8');

    for (const packId of packs) {
      const res = compilarPagina(spec, { packPredeterminado: packId, permitirRaw: true });
      expect(res.html).toContain('Castor Estudio');
      expect(res.html).toContain('Diseño y Construcción');
      expect(res.html).toContain('Proyecto 1');
      expect(res.html).toContain('Proyecto 2');
      expect(res.html).toContain('Proyecto 3');
      expect(res.html).toContain('Ana García');
      expect(res.css.length).toBeGreaterThan(100);
      expect(res.tokensCss.length).toBeGreaterThan(100);
      expect(res.documentoCompleto).toContain('<!DOCTYPE html>');
    }
  });

  test('compila ejemplo-2.sp con los 3 packs incluyendo bloque raw', () => {
    const rutaEj2 = resolve(__dirname, 'ejemplos/ejemplo-2.sp');
    const spec = readFileSync(rutaEj2, 'utf-8');

    for (const packId of packs) {
      const res = compilarPagina(spec, { packPredeterminado: packId, permitirRaw: true });
      expect(res.html).toContain('Observabilidad Continua');
      expect(res.html).toContain('<strong>NODO 01:</strong>');
      expect(res.documentoCompleto).toContain('<!DOCTYPE html>');
    }
  });

  test('rechaza componente inexistente con número de línea y sugerencia cercana', () => {
    const spec = `pack castor-minimal
heroo titulo="Hola"
`;
    expect(() => compilarPagina(spec)).toThrow(/Línea 2: Componente no reconocido: "heroo"\. ¿Quizá quisiste decir: hero\?/);
  });

  test('rechaza alias numérico desconocido con número de línea', () => {
    const spec = `pack castor-minimal
9999 titulo="Hola"
`;
    expect(() => compilarPagina(spec)).toThrow(/Línea 2: Alias numérico desconocido: "9999"/);
  });

  test('rechaza variante inexistente con mensaje claro y lista de variantes disponibles', () => {
    const spec = `pack castor-minimal
button.primary texto="Enviar" variante="gigante"
`;
    expect(() => compilarPagina(spec)).toThrow(/Línea 2: Variante "gigante" inexistente para el componente "button\.primary"\. Variantes disponibles: grande\./);
  });

  test('rechaza pack desconocido con sugerencia', () => {
    const spec = `pack castor-minimall
footer texto="Fin"
`;
    expect(() => compilarPagina(spec)).toThrow(/Pack desconocido: "castor-minimall"\. ¿Quizá quisiste decir: castor-minimal\?/);
  });

  test('escapa caracteres peligrosos en los huecos de texto', () => {
    const spec = `pack castor-minimal
hero titulo="<script>alert('xss')</script>" subtitulo="Tom & Jerry > Sylvester"
`;
    const res = compilarPagina(spec);
    expect(res.html).not.toContain('<script>');
    expect(res.html).toContain('&lt;script&gt;');
    expect(res.html).toContain('Tom &amp; Jerry &gt; Sylvester');
  });

  test('acepta indistintamente alias numérico e identificador legible', () => {
    // 103 es button.primary
    const specLegible = `pack castor-minimal\nbutton.primary texto="Aceptar"`;
    const specAlias = `pack castor-minimal\n103 texto="Aceptar"`;

    const resLegible = compilarPagina(specLegible);
    const resAlias = compilarPagina(specAlias);

    expect(resLegible.html).toBe(resAlias.html);
  });
});
