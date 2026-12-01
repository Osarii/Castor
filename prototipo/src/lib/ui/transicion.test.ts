import { expect, test } from 'bun:test';
import { cubicOut } from 'svelte/easing';

const fuente = await Bun.file(new URL('./transicion.ts', import.meta.url)).text();
const codigo = new Bun.Transpiler({ loader:'ts' }).transformSync(
  fuente.replace(/^import .*$/gm, '').replaceAll('export function', 'function'),
);
const crear = new Function('getComputedStyle', 'movimientoReducido', 'cubicOut', 'fondo = false', `${codigo}; return suave({ matches: () => fondo });`);
const crearDespliegue = new Function('getComputedStyle', 'movimientoReducido', 'cubicOut', 'elemento', `${codigo}; return desplegar(elemento);`);

test('el plegado solo transforma y desvanece, mide una vez y admite inversión', () => {
  const cabecera = { style: { transform: '', transition: '' } }, superficie = { style: { transform: '' } };
  let lecturas = 0;
  const grupo = { get offsetHeight() { lecturas++; return 180; }, querySelector: (s: string) => s === '.plegar-barra' ? cabecera : superficie };
  const elemento = { get offsetHeight() { lecturas++; return 120; }, parentElement: { parentElement: grupo } };
  const estilo = () => ({ getPropertyValue: () => '240ms' });
  const transicion = crearDespliegue(estilo, () => false, cubicOut, elemento);
  expect(cabecera.style.transition).toBe('none');
  expect(transicion.duration).toBe(240);
  expect(transicion.easing(.5)).toBe(.875);
  for (const t of [0, .5, 1, .5, 0]) {
    expect(transicion.css(t)).toBe(`opacity:${t};transform:scaleY(${t});transform-origin:bottom`);
    transicion.tick(t);
    expect(cabecera.style.transform).toBe(t === 1 ? '' : `translateY(${120 * (1 - t)}px)`);
    expect(superficie.style.transform).toBe(t === 1 ? '' : `scaleY(${(180 - 120 * (1 - t)) / 180})`);
  }
  expect(lecturas).toBe(2);
  const terminar = new Function(`${codigo}; return terminarDespliegue;`)();
  terminar(elemento);
  expect(cabecera.style.transition).toBe('');
  expect(cabecera.style.transform).toBe('');
  expect(superficie.style.transform).toBe('');
  expect(crearDespliegue(estilo, () => true, cubicOut, elemento).duration).toBe(0);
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
