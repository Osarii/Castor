import { expect, test } from 'bun:test';
import { cubicOut } from 'svelte/easing';

const fuente = await Bun.file(new URL('./transicion.ts', import.meta.url)).text();
const codigo = new Bun.Transpiler({ loader:'ts' }).transformSync(
  fuente.replace(/^import .*$/gm, '').replaceAll('export function', 'function'),
);
const crear = new Function('getComputedStyle', 'movimientoReducido', 'cubicOut', 'fondo = false', `${codigo}; return suave({ matches: () => fondo })();`);

test('el portal se mide después de abrir y una inversión reutiliza la matriz inicial', () => {
  let conectado = false, lecturas = 0;
  const diferir = new Function('getComputedStyle', 'movimientoReducido', 'cubicOut', `${codigo}; return suave({ matches: () => false });`);
  const iniciar = diferir(() => {
    lecturas++;
    return { transform:conectado ? 'matrix(1, 0, 0, 1, -300, 0)' : 'none', getPropertyValue:() => conectado ? '200ms' : '' };
  }, () => false, cubicOut);
  expect(lecturas).toBe(0);
  conectado = true;
  const entrada = iniciar();
  expect(entrada.duration).toBe(200);
  expect(entrada.css(1)).toContain('matrix(1, 0, 0, 1, -300, 0)');
  expect(iniciar()).toBe(entrada);
  expect(lecturas).toBe(2);
});

test('el modal abre en la capa nativa y se cierra al destruirse tras la salida', () => {
  let abierto = false;
  const montar = new Function(`${codigo}; return modalNativo;`)();
  const accion = montar({ showModal:() => abierto = true, close:() => abierto = false });
  expect(abierto).toBe(true);
  accion.destroy();
  expect(abierto).toBe(false);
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

test('acepta tokens en segundos y limita las filas animadas sin cambiar las propiedades', () => {
  const crearConOpciones = new Function('getComputedStyle', 'movimientoReducido', 'cubicOut', 'opciones', `${codigo}; return suave({ matches: () => false }, opciones)();`);
  const estilo = () => ({ transform:'none', getPropertyValue: () => '.2s' });
  expect(crearConOpciones(estilo, () => false, cubicOut, { lista:8 }).duration).toBe(200);
  expect(crearConOpciones(estilo, () => false, cubicOut, { lista:9 }).duration).toBe(0);
  expect(crearConOpciones(estilo, () => false, cubicOut, { soloOpacidad:true }).css(.5)).toBe('opacity:0.5');
});

test('cerrar el marco no encadena otra salida en sus paneles hijos', () => {
  const crearAnidada = new Function('getComputedStyle', 'movimientoReducido', 'cubicOut', `${codigo}; return suave({ matches: () => false, closest: () => ({}) })();`);
  expect(crearAnidada(() => ({ transform:'none', getPropertyValue:() => '200ms' }), () => false, cubicOut).duration).toBe(0);
});

class Elemento {
  inert = false;
  opacity = '1';
  base = '1';
  fallarAnimacion = false;
  pendientes: { finished:Promise<void>; cancelada:boolean; cancel:() => void; terminar:() => void; fotogramas:Keyframe[]; opciones?:KeyframeAnimationOptions }[] = [];
  animate(fotogramas:Keyframe[], opciones?:KeyframeAnimationOptions) {
    if (this.fallarAnimacion) throw new TypeError('easing inválido');
    let resolver!:() => void;
    const finished = new Promise<void>(r => resolver = r);
    let cancelada = false;
    const animacion = { finished, get cancelada() { return cancelada; }, cancel:() => { cancelada = true; resolver(); }, terminar:() => resolver(), fotogramas, opciones };
    this.pendientes.push(animacion);
    return animacion;
  }
  closest(selector:string): Elemento | null { return selector === 'summary' ? this : null; }
  focus() {}
}

function detalles(reducido = false, cantidad = 2, curva = 'linear') {
  const resumen = new Elemento();
  const hijos = Array.from({ length:cantidad }, () => new Elemento());
  const escuchas = new Map<string, (evento:unknown) => unknown>();
  const nodo = Object.assign(new Elemento(), {
    open:false, children:[resumen,...hijos], querySelector:() => resumen,
    contains:() => false,
    addEventListener:(tipo:string, f:(evento:unknown) => unknown) => escuchas.set(tipo, f),
    removeEventListener:(tipo:string, f:(evento:unknown) => unknown) => { if (escuchas.get(tipo) === f) escuchas.delete(tipo); },
  });
  const crearPlegable = new Function('getComputedStyle', 'movimientoReducido', 'cubicOut', 'HTMLElement', 'Element', 'document', `${codigo}; return plegable;`);
  const accion = crearPlegable((h:Elemento) => ({ opacity:h.pendientes.at(-1)?.cancelada === false ? h.opacity : h.base, getPropertyValue:(t:string) => t === '--e-out' ? curva : '150ms' }), () => reducido, cubicOut, Elemento, Elemento, { activeElement:null })(nodo);
  const pulsar = () => (escuchas.get('click') as (evento:unknown) => Promise<void>)({ target:resumen, defaultPrevented:false, preventDefault() {} });
  const alternarNativo = () => escuchas.get('toggle')?.({});
  return { nodo, hijos, accion, pulsar, alternarNativo };
}

test('details abre enseguida, conserva inert previo y cierra tras la salida', async () => {
  const { nodo, hijos, accion, pulsar } = detalles();
  hijos[1].inert = true;
  const entrada = pulsar();
  expect(nodo.open).toBe(true);
  expect(hijos.map(h => h.inert)).toEqual([false,true]);
  hijos.forEach(h => h.pendientes.at(-1)!.terminar()); await entrada;
  const salida = pulsar();
  expect(nodo.open).toBe(true);
  expect(hijos.every(h => h.inert)).toBe(true);
  expect(hijos[0].pendientes.at(-1)!.fotogramas).toEqual([{opacity:'1'},{opacity:'0'}]);
  hijos.forEach(h => h.pendientes.at(-1)!.terminar()); await salida;
  expect(nodo.open).toBe(false);
  expect(hijos.map(h => h.inert)).toEqual([false,true]); accion.destroy();
});

test('details invierte la salida desde su opacidad actual y descarta finalizadores viejos', async () => {
  const { nodo, hijos, accion, pulsar } = detalles();
  nodo.open = true;
  const salida = pulsar(); hijos.forEach(h => h.opacity = '.4');
  const entrada = pulsar();
  expect(hijos[0].pendientes.at(-1)!.fotogramas).toEqual([{opacity:'.4'},{opacity:'1'}]);
  await salida;
  expect(nodo.open).toBe(true); expect(hijos[0].inert).toBe(false);
  hijos.forEach(h => h.pendientes.at(-1)!.terminar()); await entrada; accion.destroy();
});

test('details no crea animaciones con movimiento reducido o más de ocho hijos', async () => {
  for (const [reducido,cantidad] of [[true,2],[false,9]] as const) {
    const { nodo, hijos, accion, pulsar } = detalles(reducido,cantidad);
    await pulsar(); expect(nodo.open).toBe(true);
    await pulsar(); expect(nodo.open).toBe(false);
    expect(hijos.every(h => h.pendientes.length === 0)).toBe(true); accion.destroy();
  }
});

test('destruir details durante la salida libera las animaciones e inert sin cerrar después', async () => {
  const { nodo, hijos, accion, pulsar } = detalles(); nodo.open = true;
  const salida = pulsar(); accion.destroy(); await salida;
  expect(nodo.open).toBe(true); expect(hijos.every(h => !h.inert)).toBe(true);
});

test('details usa ease-out si falta --e-out, revierte inert si animate falla y sincroniza toggle', async () => {
  const { nodo, hijos, accion, pulsar, alternarNativo } = detalles(false, 2, '');
  const entrada = pulsar();
  expect(hijos[0].pendientes.at(-1)!.opciones?.easing).toBe('ease-out');
  hijos.forEach(h => h.pendientes.at(-1)!.terminar()); await entrada;

  hijos[1].fallarAnimacion = true;
  await pulsar();
  expect(nodo.open).toBe(false);
  expect(hijos[0].inert).toBe(false);
  expect(hijos[1].inert).toBe(false);
  expect(hijos[0].pendientes.at(-1)!.cancelada).toBe(true);

  hijos[1].fallarAnimacion = false;
  nodo.open = true;
  alternarNativo();
  const cierre = pulsar();
  expect(hijos[0].inert).toBe(true);
  hijos.forEach(h => h.pendientes.at(-1)!.terminar()); await cierre;
  expect(nodo.open).toBe(false);
  accion.destroy();
});

test('details sin hijos alterna open sin animar', async () => {
  const { nodo, accion, pulsar } = detalles(false, 0);
  await pulsar(); expect(nodo.open).toBe(true);
  await pulsar(); expect(nodo.open).toBe(false);
  accion.destroy();
});

test('cada fase reevalúa cierre, minimización y movimiento reducido conservando la matriz inicial', () => {
  for (const causa of ['salida', 'minimizada', 'reducido']) {
    let salida = false;
    const diferir = new Function('getComputedStyle', 'movimientoReducido', 'cubicOut', 'elemento', `${codigo}; return suave(elemento);`);
    const iniciar = diferir(() => ({ transform: salida ? 'matrix(.98, 0, 0, .98, 0, 4)' : 'none', getPropertyValue: () => '180ms' }),
      () => salida && causa === 'reducido', cubicOut,
      { matches: () => false, closest: (selector: string) => salida && selector.includes(`.${causa}`) ? {} : null });
    expect(iniciar().duration).toBe(180);
    salida = true;
    const final = iniciar();
    expect(final.duration).toBe(0);
    expect(final.css(1)).not.toContain('matrix');
  }
});
