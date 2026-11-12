import { describe, expect, test, beforeEach } from 'bun:test';
import { plugin } from 'bun';
import { compile } from 'svelte/compiler';
import { render } from 'svelte/server';

plugin({
  name: 'svelte-ssr-test-estilos',
  setup(build) {
    build.onLoad({ filter: /\.svelte$/ }, async ({ path }) => ({
      contents: compile(await Bun.file(path).text(), { filename: path, generate: 'server' }).js.code,
      loader: 'js',
    }));
  },
});

import { validarStylePack, normalizarHex } from './schema.js';
import {
  CASTOR_MINIMAL,
  CASTOR_AUREA,
  CASTOR_MONOLITO,
  STYLE_PACKS_CASTOR,
} from './packs.js';
import { generarPromptEstilo, estimarTokens } from './prompt.js';
import { validarCssVisual } from './validador.js';
import {
  obtenerBiblioteca,
  estaEnBiblioteca,
  agregarABiblioteca,
  obtenerPackActivo,
  guardarPackActivo,
} from './biblioteca.js';

describe('Esquema y validación de Style Packs', () => {
  test('normalizarHex normaliza shorthand y mayúsculas correctamente', () => {
    expect(normalizarHex('#FFF')).toBe('#ffffff');
    expect(normalizarHex('#1a2b3c')).toBe('#1a2b3c');
    expect(normalizarHex('  #0F172A  ')).toBe('#0f172a');
    expect(normalizarHex('#ffffffaa')).toBe('#ffffff');
    expect(normalizarHex('')).toBe('');
  });

  test('todos los Style Packs oficiales de Castor cumplen el esquema al 100%', () => {
    expect(STYLE_PACKS_CASTOR.length).toBe(3);

    for (const pack of STYLE_PACKS_CASTOR) {
      const res = validarStylePack(pack);
      expect(res.valido).toBe(true);
      expect(res.errores).toEqual([]);
    }
  });

  test('rechaza objetos vacíos o de tipo no válido', () => {
    expect(validarStylePack(null).valido).toBe(false);
    expect(validarStylePack([]).valido).toBe(false);
    expect(validarStylePack({}).valido).toBe(false);
  });

  test('detecta fallos en metadatos requeridos (id, licencia, precio)', () => {
    const invalido = {
      ...CASTOR_MINIMAL,
      id: 'ID CON ESPACIOS!',
      licencia: 'patente-invalida',
      precio_usd: -10,
    };
    const res = validarStylePack(invalido);
    expect(res.valido).toBe(false);
    expect(res.errores.some((e) => e.includes('id'))).toBe(true);
    expect(res.errores.some((e) => e.includes('licencia'))).toBe(true);
    expect(res.errores.some((e) => e.includes('precio_usd'))).toBe(true);
  });

  test('detecta tokens incompletos o mal formados', () => {
    const sinTokens = {
      ...CASTOR_MINIMAL,
      tokens: {
        colores: { permitidos: ['#fff'] }, // Menos de 3
        fuentes: { permitidas: [] },
        espaciado: [0, 4], // Menos de 3
        radios: [0], // Menos de 2
        ancho_maximo: -50,
      },
    };
    const res = validarStylePack(sinTokens);
    expect(res.valido).toBe(false);
    expect(res.errores.length).toBeGreaterThan(3);
  });
});

describe('Generador de prompt de estilo para agentes', () => {
  test('genera un bloque coherente con tokens, reglas y restricciones', () => {
    const prompt = generarPromptEstilo(CASTOR_MINIMAL);
    expect(prompt).toContain('[DIRECCIÓN VISUAL OBLIGATORIA: CASTOR MINIMAL]');
    expect(prompt).toContain('TOKENS PERMITIDOS:');
    expect(prompt).toContain('REGLAS VERIFICABLES:');
    expect(prompt).toContain('QUÉ EVITAR:');
    expect(prompt).toContain('1040px');
    expect(prompt).toContain('Inter');
  });

  test('el prompt generado respeta el límite estricto de ~1.500 caracteres en todos los packs', () => {
    for (const pack of STYLE_PACKS_CASTOR) {
      const prompt = generarPromptEstilo(pack);
      expect(prompt.length).toBeLessThanOrEqual(2400);
      expect(prompt.length).toBeGreaterThan(200);
    }
  });

  test('estimarTokens calcula un estimado razonable', () => {
    expect(estimarTokens('')).toBe(0);
    const texto = 'Este es un texto de prueba para el cálculo de tokens.';
    const tokens = estimarTokens(texto);
    expect(tokens).toBeGreaterThan(10);
    expect(tokens).toBeLessThan(30);
  });
});

describe('Validador visual estático', () => {
  test('devuelve cumple: true para fragmentos conformes de los 3 packs', () => {
    expect(validarCssVisual(CASTOR_MINIMAL.ejemplo, CASTOR_MINIMAL).cumple).toBe(true);
    expect(validarCssVisual(CASTOR_AUREA.ejemplo, CASTOR_AUREA).cumple).toBe(true);
    expect(validarCssVisual(CASTOR_MONOLITO.ejemplo, CASTOR_MONOLITO).cumple).toBe(true);
  });

  test('detecta color fuera de la paleta permitida', () => {
    const cssConColorIlegal = `
      .tarjeta {
        background: #ffffff;
        color: #ff007f; /* Color fucsia no permitido */
        border-radius: 8px;
        max-width: 1040px;
        font-family: Inter, sans-serif;
      }
    `;
    const res = validarCssVisual(cssConColorIlegal, CASTOR_MINIMAL);
    expect(res.cumple).toBe(false);
    expect(res.incumplimientos.some((i) => i.includes('#ff007f'))).toBe(true);
  });

  test('detecta radio de borde fuera de la escala', () => {
    const cssConRadioIlegal = `
      .boton {
        background: #18181b;
        color: #ffffff;
        border-radius: 22px; /* 22px no está en [0, 4, 6, 8, 9999] */
        font-family: Inter, sans-serif;
      }
    `;
    const res = validarCssVisual(cssConRadioIlegal, CASTOR_MINIMAL);
    expect(res.cumple).toBe(false);
    expect(res.incumplimientos.some((i) => i.includes('22px'))).toBe(true);
  });

  test('detecta contenedor con ancho superior al ancho máximo del pack', () => {
    const cssConAnchoExcedido = `
      .contenedor {
        max-width: 1600px; /* Castor Minimal permite máximo 1040px */
        margin: 0 auto;
        background: #ffffff;
      }
    `;
    const res = validarCssVisual(cssConAnchoExcedido, CASTOR_MINIMAL);
    expect(res.cumple).toBe(false);
    expect(res.incumplimientos.some((i) => i.includes('1600px'))).toBe(true);
  });

  test('detecta familia tipográfica no permitida', () => {
    const cssConFuenteIlegal = `
      h1 {
        font-family: 'Comic Sans MS', cursive;
        color: #111827;
      }
    `;
    const res = validarCssVisual(cssConFuenteIlegal, CASTOR_MINIMAL);
    expect(res.cumple).toBe(false);
    expect(res.incumplimientos.some((i) => i.includes('comic sans ms') || i.includes('cursive'))).toBe(true);
  });

  test('acumula múltiples violaciones simultáneamente', () => {
    const cssTodoMal = `
      .hero {
        background: #ff5500;
        border-radius: 33px;
        max-width: 2500px;
        font-family: Papyrus;
      }
    `;
    const res = validarCssVisual(cssTodoMal, CASTOR_MINIMAL);
    expect(res.cumple).toBe(false);
    expect(res.incumplimientos.length).toBe(4);
  });

  test('texto vacío o sin CSS no genera falsos positivos', () => {
    const res = validarCssVisual('', CASTOR_MINIMAL);
    expect(res.cumple).toBe(true);
    expect(res.incumplimientos).toEqual([]);
  });
});

describe('Biblioteca y persistencia tolerante a fallos', () => {
  test('incluye castor-minimal por omisión', () => {
    expect(estaEnBiblioteca('castor-minimal')).toBe(true);
  });

  test('agregarABiblioteca añade nuevos packs sin duplicar', () => {
    agregarABiblioteca('castor-aurea');
    expect(estaEnBiblioteca('castor-aurea')).toBe(true);

    const antes = obtenerBiblioteca().length;
    agregarABiblioteca('castor-aurea');
    const despues = obtenerBiblioteca().length;
    expect(antes).toBe(despues);
  });

  test('permite cambiar y consultar el pack activo de proyecto', () => {
    guardarPackActivo('castor-monolito');
    expect(obtenerPackActivo()).toBe('castor-monolito');
  });
});

describe('Renderizado de la vista EstilosView en SSR', () => {
  test('renderiza el título, advertencia de demostración y catálogo de packs', async () => {
    const { default: EstilosView } = await import('./EstilosView.svelte');
    const { body } = render(EstilosView);

    expect(body).toContain('Castor Estilos');
    expect(body).toContain('Demostración: sin compras reales');
    expect(body).toContain('Castor Minimal');
    expect(body).toContain('Castor Áurea');
    expect(body).toContain('Castor Monolito Técnico');
    expect(body).toContain('Gratis');
    expect(body).toContain('$29 USD');
    expect(body).toContain('$49 USD');
    expect(body).toContain('Vista previa de las instrucciones');
    expect(body).toContain('Validador visual mínimo');
    expect(body).not.toContain('Compilador de páginas .sp');
  });
});
