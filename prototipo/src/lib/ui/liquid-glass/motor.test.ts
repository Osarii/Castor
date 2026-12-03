import { describe, expect, test } from 'bun:test';
import {
  Cache, contour, detectEngine, filterMarkup, paintField, paintRim, parseTint, rasterScale,
  resolveMode, rubberBand, sampleContour, spring, stepSpring, toneTable,
  type FilterOptions,
} from './motor';

describe('motor de vidrio líquido', () => {
  test('detecta el motor y escoge el modo automático', () => {
    expect(detectEngine({ userAgent: 'Firefox/147', userAgentData: { brands: [{ brand: 'Chromium' }] } })).toBe('gecko');
    expect(detectEngine({ userAgent: 'Mozilla', userAgentData: { brands: [{ brand: 'Microsoft Edge' }] } })).toBe('chromium');
    for (const token of ['Chrome', 'Chromium', 'Edg', 'SamsungBrowser']) {
      expect(detectEngine({ userAgent: `${token}/150` })).toBe('chromium');
    }
    expect(detectEngine({ userAgent: 'Mozilla/5.0 (Macintosh) AppleWebKit/605.1.15' })).toBe('webkit');
    expect(resolveMode('auto', 'webkit')).toBe('frost');
    expect(resolveMode('auto', 'gecko')).toBe('frost');
    expect(resolveMode('auto', 'chromium')).toBe('refract');
    expect(resolveMode('frost', 'chromium')).toBe('frost');
    expect(resolveMode('refract', 'webkit')).toBe('refract');
  });

  test('resuelve los tres regímenes del resorte conservando posición y velocidad al interrumpir', () => {
    for (const bounce of [.42, 0, -.35]) {
      const spec = spring(.5, bounce);
      const initial = { value: 0, velocity: 2 };
      expect(stepSpring(initial, 1, 0, spec).value).toBeCloseTo(initial.value);
      expect(stepSpring(initial, 1, 0, spec).velocity).toBeCloseTo(initial.velocity);
      const halfway = stepSpring(initial, 1, .06, spec);
      const split = stepSpring(halfway, 1, .11, spec);
      const direct = stepSpring(initial, 1, .17, spec);
      expect(split.value).toBeCloseTo(direct.value, 10);
      expect(split.velocity).toBeCloseTo(direct.velocity, 10);
      expect(stepSpring(halfway, -1, 0, spec).velocity).toBeCloseTo(halfway.velocity);
      expect(stepSpring(initial, 1, 4, spec).value).toBeCloseTo(1);
    }
    expect(stepSpring({ value: 0, velocity: 0 }, 1, .32, spring(.5, .42)).value).toBeGreaterThan(1);
    expect(rubberBand(-10, 20)).toBeCloseTo(-rubberBand(10, 20));
    expect(rubberBand(1_000, 20)).toBeLessThan(20);
    expect(rubberBand(0, 0)).toBe(0);
  });

  test('tesela y refleja las esquinas del contorno, ajustando el presupuesto de radio', () => {
    const shape = contour(100, 84, 23);
    expect(shape.reach).toBeCloseTo(41.6875);
    expect(shape.polygon.split(',')).toHaveLength(4 * (24 + 8 + 24 + 1));
    expect(shape.corner).toHaveLength(56);
    expect(shape.polygon).toStartWith('polygon(58.313px 0.000px');
    expect(sampleContour(shape, 50, 2)).toEqual({ d: -2, nx: -0, ny: -1 });
    expect(sampleContour(shape, 97, 42)).toEqual({ d: -3, nx: 1, ny: -0 });
    expect(sampleContour(shape, 99, 1).d).toBeGreaterThan(0);
    expect(sampleContour(shape, 1, 1).d).toBeCloseTo(sampleContour(shape, 99, 83).d);
    expect(sampleContour(shape, 1, 1).nx).toBeCloseTo(-sampleContour(shape, 99, 83).nx);
    expect(contour(58, 58, 23).reach).toBe(29);
    expect(contour(120, 40, 9999).radius).toBe(20);
    expect(contour(120, 40, 9999).capsule).toBe(true);
    expect(contour(79, 40, 9999).capsule).toBe(false);
    expect(sampleContour(contour(40, 40, 0), 2, 10).d).toBe(-2);
  });

  test('reutiliza contornos y acota las entradas de caché por uso reciente', () => {
    const cache = new Cache<number>(2);
    expect(cache.get('a', () => 1)).toBe(1);
    expect(cache.get('b', () => 2)).toBe(2);
    expect(cache.get('a', () => 3)).toBe(1);
    cache.get('c', () => 4);
    expect(cache.get('a', () => 3)).toBe(1);
    expect(cache.get('b', () => 5)).toBe(5);
    const first = contour(68, 68, 23);
    expect(contour(68, 68, 23)).toBe(first);
    for (let size = 100; size < 356; size++) contour(size, 50, 23);
    expect(contour(68, 68, 23)).not.toBe(first);
  });

  test('codifica canales de refracción, cobertura, reflejos y sombra', () => {
    const shape = contour(40, 40, 10);
    const field = new Uint8ClampedArray(40 * 40 * 4);
    const pixel = (data: Uint8ClampedArray, width: number, x: number, y: number) =>
      Array.from(data.slice((y * width + x) * 4, (y * width + x) * 4 + 4));
    paintField(field, 40, 40, shape, 8);
    expect(pixel(field, 40, 20, 20)).toEqual([128, 128, 128, 255]);
    expect(pixel(field, 40, 20, 0)[1]).toBeGreaterThan(128);
    expect(pixel(field, 40, 39, 20)[0]).toBeLessThan(128);
    expect(pixel(field, 40, 0, 0)[3]).toBe(0);

    const highlight = new Uint8ClampedArray(44 * 44 * 4);
    const shadow = new Uint8ClampedArray(highlight.length);
    paintRim(highlight, shadow, 44, 44, shape, 2, 'light');
    const light = pixel(highlight, 44, 22, 2)[3];
    const shade = pixel(shadow, 44, 41, 22)[3];
    paintRim(highlight, shadow, 44, 44, shape, 2, 'dark');
    expect(light).toBeGreaterThan(0);
    expect(pixel(highlight, 44, 22, 2)[3]).toBeLessThan(light);
    expect(shade).toBeGreaterThan(0);
    expect(pixel(shadow, 44, 41, 22)[3]).toBeGreaterThan(shade);
    expect(pixel(shadow, 44, 0, 0)[3]).toBe(0);
    expect(rasterScale(68, 68, 3)).toBe(2);
    expect(rasterScale(68, 68, .8)).toBe(1);
    expect(rasterScale(600, 480, 2)).toBe(.5);
  });

  test('genera tablas de 33 muestras para cada material y apariencia', () => {
    const clear = toneTable('clear', 'light');
    expect(clear).toHaveLength(33);
    expect(clear[0]).toBeCloseTo(.18);
    expect(clear[16]).toBeCloseTo(.4975);
    expect(clear[32]).toBeCloseTo(.8);
    expect(toneTable('clear', 'dark')[0]).toBeCloseTo(.15);
    expect(toneTable('clear', 'light', 0)[32]).toBeCloseTo(.68);
    expect(toneTable('regular', 'light')[0]).toBeCloseTo(.36 * 1.1031);
    expect(toneTable('regular', 'dark')[16]).toBeCloseTo((.105 + .83 * .5 - .2091 * .25) * 1.0648);
    expect(parseTint('#ff0080')).toEqual([1, 0, 128 / 255]);
    expect(parseTint('#f08')).toBeUndefined();
  });

  test('compone el filtro y genera tres desplazamientos si hay dispersión', () => {
    const options: FilterOptions = {
      width: 68, height: 68, material: 'clear', appearance: 'light',
      field: [{ url: 'data:image/png;base64,AAA=', x: 0, width: 68 }],
      refraction: 18, dispersion: 0, saturation: 1.2,
    };
    const clear = filterMarkup(options);
    expect(clear.match(/<feDisplacementMap/g)).toHaveLength(1);
    expect(clear).toContain('scale="36"');
    expect(clear).not.toContain('feGaussianBlur');
    expect(clear).toContain('<feComposite in2="field" operator="in" />');
    const regular = filterMarkup({ ...options, material: 'regular', appearance: 'dark', dispersion: .5, tint: [1, 0, .5] });
    expect(regular.match(/<feDisplacementMap/g)).toHaveLength(3);
    expect(regular).toContain('scale="54"');
    expect(regular).toContain('scale="18"');
    expect(regular).toContain('stdDeviation="14"');
    expect(regular).toContain('mode="darken"');
    expect(regular).toContain('mode="screen"');
    expect(regular).toContain('type="saturate" values="1.2"');
    expect(filterMarkup({ ...options, field: [...options.field, { ...options.field[0], x: 68 }] })).toContain('<feMerge result="field">');
  });
});
