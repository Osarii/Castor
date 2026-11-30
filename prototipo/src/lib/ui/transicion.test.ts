import { expect, test } from 'bun:test';
import { cubicOut } from 'svelte/easing';
import { slide } from 'svelte/transition';

const fuente = await Bun.file(new URL('./transicion.ts', import.meta.url)).text();
const codigo = new Bun.Transpiler({ loader:'ts' }).transformSync(
  fuente.replace(/^import .*$/gm, '').replaceAll('export function', 'function'),
);
const crear = new Function('getComputedStyle', 'movimientoReducido', 'cubicOut', 'fondo = false', `${codigo}; return suave({ matches: () => fondo });`);
const crearDespliegue = new Function('getComputedStyle', 'movimientoReducido', 'cubicOut', 'slide', `${codigo}; return desplegar({});`);

test('el acordeón recorre su altura y espaciado en ambos sentidos y respeta movimiento reducido', () => {
  const anterior = Object.getOwnPropertyDescriptor(globalThis, 'getComputedStyle');
  const estilo = () => ({
    display:'grid', opacity:'1', height:'120px', paddingTop:'6px', paddingBottom:'0px',
    marginTop:'0px', marginBottom:'0px', borderTopWidth:'0px', borderBottomWidth:'0px',
    getPropertyValue: (nombre: string) => nombre === '--t-acordeon' ? '240ms' : '',
  });
  Object.defineProperty(globalThis, 'getComputedStyle', { configurable:true, value:estilo });
  try {
    const transicion = crearDespliegue(estilo, () => false, cubicOut, slide);
    expect(transicion.duration).toBe(240);
    expect(transicion.easing(.5)).toBe(.875);
    for (const t of [0, .5, 1, .5, 0]) {
      expect(transicion.css(t)).toContain(`height: ${120 * t}px`);
      expect(transicion.css(t)).toContain(`padding-top: ${6 * t}px`);
      expect(transicion.css(t)).toContain('overflow: hidden');
    }
    expect(crearDespliegue(estilo, () => true, cubicOut, slide).duration).toBe(0);
  } finally {
    if (anterior) Object.defineProperty(globalThis, 'getComputedStyle', anterior);
    else Reflect.deleteProperty(globalThis, 'getComputedStyle');
  }
});

test('la transición conserva el centrado del diálogo y usa solo opacidad y transformación', () => {
  let lecturas = 0;
  const matriz = 'matrix(1, 0, 0, 1, -320, -200)';
  const transicion = crear(() => { lecturas++; return { transform:matriz, getPropertyValue: () => '200ms' }; }, () => false, cubicOut);
  expect(transicion.duration).toBe(200);
  expect(transicion.easing(.5)).toBe(.875);
  for (const t of [0, .5, 1]) {
    expect(transicion.css(t)).toContain(`transform:${matriz} `);
    expect(transicion.css(t).split(';').map((s: string) => s.split(':')[0])).toEqual(['opacity', 'transform']);
  }
  expect(lecturas).toBe(1);
});

test('el movimiento reducido suprime la transición y un elemento sin transformación no agrega una matriz', () => {
  const transicion = crear(() => ({ transform:'none', getPropertyValue: () => '200ms' }), () => true, cubicOut);
  expect(transicion.duration).toBe(0);
  expect(transicion.css(1)).toBe('opacity:1;transform: translateY(0px) scale(1)');
});

test('el fondo de un diálogo se desvanece sin mover sus bordes', () => {
  const transicion = crear(() => ({ transform:'none', getPropertyValue: () => '200ms' }), () => false, cubicOut, true);
  expect(transicion.css(.5)).toBe('opacity:0.5');
});
