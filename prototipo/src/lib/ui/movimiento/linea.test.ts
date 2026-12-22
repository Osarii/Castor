import { expect, mock, test } from 'bun:test';

let reducido = false;
mock.module('$lib/estado/accesibilidad.svelte', () => ({ movimientoReducido: () => reducido }));
const { linea } = await import('./linea');
const { a, pasos, repeticiones, duracion, demoras } = await import('./motor');

/** Animación con tiempo manual: basta para comprobar pausa, salto, ritmo y repetición. */
function elemento() {
  const animaciones: any[] = [];
  const nodo = { style: { transform: '', opacity: '', willChange: '' }, animate(cuadros: Keyframe[], opciones: KeyframeAnimationOptions) {
    let fin = Promise.withResolvers<void>();
    const animacion = {
      cuadros, opciones, currentTime: 0 as number, playbackRate: 1, playState: 'running', cancelada: false, vueltas: 0,
      get finished() { return fin.promise; },
      pause() { this.playState = 'paused'; },
      play() { if (this.playState === 'finished') { fin = Promise.withResolvers(); this.vueltas++; this.currentTime = 0; } this.playState = 'running'; },
      reverse() { this.playbackRate *= -1; if (this.playState === 'finished') { fin = Promise.withResolvers(); this.vueltas++; } this.playState = 'running'; },
      updatePlaybackRate(valor: number) { this.playbackRate = valor; },
      cancel() { this.cancelada = true; this.playState = 'idle'; },
      terminar() { this.playState = 'finished'; fin.resolve(); },
    };
    animaciones.push(animacion);
    return animacion;
  } };
  return { nodo: nodo as unknown as HTMLElement, animaciones, estilo: nodo.style };
}

async function conEntorno(fn: () => void | Promise<void>) {
  const g = globalThis as any;
  const previos = [g.getComputedStyle, g.requestAnimationFrame, g.cancelAnimationFrame];
  g.getComputedStyle = (el: any) => ({ transform: el.style.transform || 'none', opacity: el.style.opacity || '1', transformOrigin: '0 0' });
  g.requestAnimationFrame = () => 1;
  g.cancelAnimationFrame = () => {};
  try { await fn(); } finally { [g.getComputedStyle, g.requestAnimationFrame, g.cancelAnimationFrame] = previos; }
}
const respirar = () => new Promise(r => setTimeout(r));

test('la línea se pausa, salta, cambia de ritmo y continúa', () => conEntorno(() => {
  const el = elemento();
  const l = linea({ libre: true, dur: 2 }).a(el.nodo, { x: 100 }).preparar();
  const [animacion] = el.animaciones;
  expect(l.duracion).toBe(2);
  expect(l.enPausa).toBe(true);
  l.progreso = .5;
  expect(animacion.currentTime).toBe(1000);
  expect(l.progreso).toBe(.5);
  l.velocidad = 2;
  expect(animacion.playbackRate).toBe(2);
  l.continuar();
  expect(animacion.playState).toBe('running');
  expect(l.enPausa).toBe(false);
  l.matar();
  expect(animacion.cancelada).toBe(true);
}));

test('las etiquetas colocan tramos y sirven para saltar', () => conEntorno(() => {
  const uno = elemento(), dos = elemento();
  const l = linea({ libre: true, dur: 1 }).a(uno.nodo, { x: 1 }).etiqueta('fin').a(dos.nodo, { x: 1 }, {}, '@fin+=0.5').preparar();
  expect(dos.animaciones[0].opciones.delay).toBe(1500);
  l.irA('@fin');
  expect(uno.animaciones[0].currentTime).toBe(1000);
  l.matar();
}));

test('repetir con ida y vuelta impar termina en el inicio y no deja el estilo final', () => conEntorno(async () => {
  const el = elemento();
  const l = linea({ repetir: 1, idaYVuelta: true }).a(el.nodo, { x: 10 });
  let terminada = false;
  void l.reproducir().terminado.then(() => { terminada = true; });
  el.animaciones[0].terminar();
  await respirar();
  expect(terminada).toBe(false);
  expect(el.animaciones[0].vueltas).toBe(1);
  el.animaciones[0].terminar();
  await respirar();
  expect(terminada).toBe(true);
  expect(el.estilo.transform).toBe('');
}));

test('los avisos suenan una sola vez y también con movimiento reducido', () => conEntorno(async () => {
  const el = elemento(), oidos: string[] = [];
  const crear = () => linea({ dur: .4 }).llamar(() => oidos.push('inicio'), 0).a(el.nodo, { x: 10 }, {}, 0).llamar(() => oidos.push('fin'));
  crear().reproducir();
  el.animaciones[0].terminar();
  await respirar();
  expect(oidos).toEqual(['inicio', 'fin']);
  expect(el.estilo.transform).toContain('10px');
  reducido = true;
  try { crear().reproducir(); } finally { reducido = false; }
  expect(oidos).toEqual(['inicio', 'fin', 'inicio', 'fin']);
}));

test('los pasos van en una animación, heredan valores y llevan su curva al tramo correcto', () => conEntorno(async () => {
  const el = elemento();
  pasos(el.nodo, [{ x: 10, en: .3, curva: 'steps(2)' }, { opacidad: .5, en: .8 }], { dur: .4, curva: 'lineal' });
  const { cuadros } = el.animaciones[0];
  expect(cuadros.map((c: any) => c.offset)).toEqual([0, .3, .8, 1]);
  expect(cuadros[0].easing).toBe('steps(2, end)');
  expect(cuadros[1].easing).toBe('linear');
  expect(cuadros[1].opacity).toBe(1);
  expect(cuadros[2].transform).toContain('10px');
  el.animaciones[0].terminar();
  await respirar();
  expect(el.estilo.opacity).toBe('0.5');
}));

test('la repetición de un tramo suelto usa el compositor', () => conEntorno(() => {
  const el = elemento();
  a(el.nodo, { x: 5 }, { repetir: Infinity, idaYVuelta: true }).matar();
  expect(el.animaciones[0].opciones).toMatchObject({ iterations: Infinity, direction: 'alternate' });
  expect(repeticiones({}).ajustes).toEqual({});
  expect(duracion({ dur: 3, libre: true })).toBe(3);
  expect(demoras({ retraso: 1, escalonar: { cada: .1, desde: 'final' } }, 2)).toEqual([1.1, 1]);
}));
